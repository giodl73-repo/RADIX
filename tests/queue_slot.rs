use squarebit::{
    PopOutcome, PushOutcome, QueueSlot, QueueSlotModel, SlotState, SlotTransitionOutcome,
};
use std::sync::Arc;
use std::thread;

const MODELS: [QueueSlotModel; 2] = [QueueSlotModel::PackedCas, QueueSlotModel::GuardedAxes];

#[test]
fn both_models_follow_the_complete_lifecycle() {
    for model in MODELS {
        let slot = QueueSlot::new(model);
        for (expected, current) in [
            (SlotState::Empty, SlotState::Writing),
            (SlotState::Writing, SlotState::Ready),
            (SlotState::Ready, SlotState::Reading),
            (SlotState::Reading, SlotState::Empty),
        ] {
            assert!(matches!(
                slot.try_transition(expected, current).unwrap(),
                SlotTransitionOutcome::Advanced {
                    previous,
                    current: actual,
                    ..
                } if previous == expected && actual == current
            ));
        }
        assert_eq!(slot.state(), SlotState::Empty);
    }
}

#[test]
fn optimized_guarded_claim_rejection_matches_exact_cas_cost() {
    let guarded = QueueSlot::new(QueueSlotModel::GuardedAxes);
    guarded
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    let rejected = guarded
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    assert!(matches!(
        rejected,
        SlotTransitionOutcome::Rejected { observed: SlotState::Writing, cost }
            if cost.cas_attempts == 1
                && cost.cas_failures == 1
                && cost.no_op_rmws == 0
    ));

    let packed = QueueSlot::new(QueueSlotModel::PackedCas);
    packed
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    let rejected = packed
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    assert!(matches!(
        rejected,
        SlotTransitionOutcome::Rejected { observed: SlotState::Writing, cost }
            if cost.cas_attempts == 1
                && cost.cas_failures == 1
                && cost.no_op_rmws == 0
    ));
}

#[test]
fn optimized_guarded_guard_mismatch_matches_exact_cas_cost() {
    let guarded = QueueSlot::new(QueueSlotModel::GuardedAxes);
    guarded
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    guarded
        .try_transition(SlotState::Writing, SlotState::Ready)
        .unwrap();
    let rejected = guarded
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    assert!(matches!(
        rejected,
        SlotTransitionOutcome::Rejected { observed: SlotState::Ready, cost }
            if cost.cas_attempts == 1
                && cost.cas_failures == 1
                && cost.no_op_rmws == 0
    ));

    let packed = QueueSlot::new(QueueSlotModel::PackedCas);
    packed
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    packed
        .try_transition(SlotState::Writing, SlotState::Ready)
        .unwrap();
    let rejected = packed
        .try_transition(SlotState::Empty, SlotState::Writing)
        .unwrap();
    assert!(matches!(
        rejected,
        SlotTransitionOutcome::Rejected { observed: SlotState::Ready, cost }
            if cost.cas_attempts == 1 && cost.cas_failures == 1
    ));
}

#[test]
fn both_models_publish_and_consume_the_same_payload() {
    for model in MODELS {
        let slot = QueueSlot::new(model);
        assert!(matches!(
            slot.try_push(42).unwrap(),
            PushOutcome::Published { .. }
        ));
        assert!(matches!(
            slot.try_push(99).unwrap(),
            PushOutcome::Busy {
                observed: SlotState::Ready,
                ..
            }
        ));
        assert!(matches!(
            slot.try_pop().unwrap(),
            PopOutcome::Value { value: 42, .. }
        ));
        assert!(matches!(
            slot.try_pop().unwrap(),
            PopOutcome::NotReady {
                observed: SlotState::Empty,
                ..
            }
        ));
    }
}

#[test]
fn uncontended_lifecycle_has_equal_atomic_and_payload_work() {
    let mut costs = Vec::new();
    for model in MODELS {
        let slot = QueueSlot::new(model);
        let PushOutcome::Published { cost: push } = slot.try_push(42).unwrap() else {
            panic!("empty slot must accept a push");
        };
        let PopOutcome::Value { cost: pop, .. } = slot.try_pop().unwrap() else {
            panic!("ready slot must return its payload");
        };
        costs.push((push, pop));
    }
    assert_eq!(costs[0], costs[1]);
    assert_eq!(costs[0].0.cas_attempts + costs[0].1.cas_attempts, 4);
    assert_eq!(costs[0].0.payload_writes, 1);
    assert_eq!(costs[0].1.payload_reads, 1);
}

#[test]
fn producer_consumer_handoff_preserves_sequence() {
    const ITEMS: usize = 2_000;
    for model in MODELS {
        let slot = Arc::new(QueueSlot::new(model));
        let producer_slot = Arc::clone(&slot);
        let producer = thread::spawn(move || {
            for value in 0..ITEMS {
                loop {
                    if matches!(
                        producer_slot.try_push(value).unwrap(),
                        PushOutcome::Published { .. }
                    ) {
                        break;
                    }
                    thread::yield_now();
                }
            }
        });

        let consumer_slot = Arc::clone(&slot);
        let consumer = thread::spawn(move || {
            let mut values = Vec::with_capacity(ITEMS);
            while values.len() < ITEMS {
                match consumer_slot.try_pop().unwrap() {
                    PopOutcome::Value { value, .. } => values.push(value),
                    PopOutcome::NotReady { .. } => thread::yield_now(),
                }
            }
            values
        });

        producer.join().unwrap();
        let values = consumer.join().unwrap();
        assert_eq!(values, (0..ITEMS).collect::<Vec<_>>());
        assert_eq!(slot.state(), SlotState::Empty);
    }
}
