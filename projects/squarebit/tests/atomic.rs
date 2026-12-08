use squarebit::{
    AtomicSquarebit, AtomicSquarebitError, CompareExchangeOutcome, DimBit, GuardedExchangeOutcome,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn squarebit(value: u128) -> DimBit<2> {
    DimBit::new(value).expect("test Squarebit is valid")
}

#[test]
fn full_compare_exchange_returns_coherent_states() {
    let atomic = AtomicSquarebit::new(squarebit(1));
    let exchanged = atomic
        .compare_exchange(
            squarebit(1),
            squarebit(3),
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .unwrap();
    assert!(matches!(
        exchanged,
        CompareExchangeOutcome::Exchanged(transition)
            if transition.previous == squarebit(1)
                && transition.current == squarebit(3)
    ));

    let mismatch = atomic
        .compare_exchange(
            squarebit(1),
            squarebit(0),
            Ordering::SeqCst,
            Ordering::SeqCst,
        )
        .unwrap();
    assert_eq!(
        mismatch,
        CompareExchangeOutcome::Mismatch {
            observed: squarebit(3),
            stats: squarebit::TransitionStats {
                atomic_loads: 0,
                observations: 1,
                cas_attempts: 1,
                cas_failures: 1,
                state_writes: 0,
            }
        }
    );
}

#[test]
fn xchg_x_if_y_matches_the_complete_transition_table() {
    for value in 0..4 {
        for expected_y in [false, true] {
            for desired_x in [false, true] {
                let atomic = AtomicSquarebit::new(squarebit(value));
                let outcome = atomic
                    .xchg_x_if_y(expected_y, desired_x, Ordering::SeqCst, Ordering::SeqCst)
                    .unwrap();
                let y = value & 2 != 0;
                if y == expected_y {
                    let expected = (value & 2) | u128::from(desired_x);
                    assert!(matches!(
                        outcome,
                        GuardedExchangeOutcome::Exchanged(transition)
                            if transition.previous == squarebit(value)
                                && transition.current == squarebit(expected)
                                && transition.stats.cas_attempts == 1
                    ));
                    assert_eq!(atomic.load(Ordering::SeqCst), Ok(squarebit(expected)));
                } else {
                    assert!(matches!(
                        outcome,
                        GuardedExchangeOutcome::GuardMismatch { observed, stats }
                            if observed == squarebit(value)
                                && stats.cas_attempts == 1
                                && stats.cas_failures == 1
                    ));
                    assert_eq!(atomic.load(Ordering::SeqCst), Ok(squarebit(value)));
                }
            }
        }
    }
}

#[test]
fn symmetric_guarded_exchange_and_flip_preserve_the_guard() {
    let atomic = AtomicSquarebit::new(squarebit(1));
    let exchanged = atomic
        .xchg_y_if_x(true, true, Ordering::AcqRel, Ordering::Acquire)
        .unwrap();
    assert!(matches!(
        exchanged,
        GuardedExchangeOutcome::Exchanged(transition)
            if transition.current == squarebit(3)
    ));

    let flipped = atomic
        .flip_y_if_x(true, Ordering::AcqRel, Ordering::Acquire)
        .unwrap();
    assert!(matches!(
        flipped,
        GuardedExchangeOutcome::Exchanged(transition)
            if transition.current == squarebit(1)
    ));

    let flipped = atomic
        .flip_x_if_y(false, Ordering::AcqRel, Ordering::Acquire)
        .unwrap();
    assert!(matches!(
        flipped,
        GuardedExchangeOutcome::Exchanged(transition)
            if transition.current == squarebit(0)
    ));
}

#[test]
fn invalid_memory_orders_are_rejected_without_panicking() {
    let atomic = AtomicSquarebit::new(squarebit(0));
    assert!(matches!(
        atomic.load(Ordering::Release),
        Err(AtomicSquarebitError::InvalidLoadOrdering { .. })
    ));
    assert!(matches!(
        atomic.store(squarebit(0), Ordering::Acquire),
        Err(AtomicSquarebitError::InvalidStoreOrdering { .. })
    ));
    assert!(matches!(
        atomic.compare_exchange(
            squarebit(0),
            squarebit(1),
            Ordering::Relaxed,
            Ordering::Acquire
        ),
        Err(AtomicSquarebitError::InvalidCompareExchangeOrdering { .. })
    ));
    assert!(matches!(
        atomic.flip_x_if_y(false, Ordering::AcqRel, Ordering::Release),
        Err(AtomicSquarebitError::InvalidCompareExchangeOrdering { .. })
    ));
}

#[test]
fn release_acquire_publishes_related_atomic_data() {
    let state = Arc::new(AtomicSquarebit::new(squarebit(0)));
    let payload = Arc::new(AtomicUsize::new(0));

    let writer_state = Arc::clone(&state);
    let writer_payload = Arc::clone(&payload);
    let writer = thread::spawn(move || {
        writer_payload.store(42, Ordering::Relaxed);
        writer_state.store(squarebit(2), Ordering::Release).unwrap();
    });

    while state.load(Ordering::Acquire).unwrap() != squarebit(2) {
        thread::yield_now();
    }
    assert_eq!(payload.load(Ordering::Relaxed), 42);
    writer.join().unwrap();
}

#[test]
fn concurrent_guarded_flips_are_not_lost() {
    const THREADS: usize = 4;
    const FLIPS_PER_THREAD: usize = 1_001;
    let state = Arc::new(AtomicSquarebit::new(squarebit(2)));
    let mut workers = Vec::new();

    for _ in 0..THREADS {
        let worker_state = Arc::clone(&state);
        workers.push(thread::spawn(move || {
            let mut attempts = 0_u64;
            for _ in 0..FLIPS_PER_THREAD {
                let outcome = worker_state
                    .flip_x_if_y(true, Ordering::AcqRel, Ordering::Acquire)
                    .unwrap();
                match outcome {
                    GuardedExchangeOutcome::Exchanged(transition) => {
                        attempts += transition.stats.cas_attempts;
                    }
                    GuardedExchangeOutcome::GuardMismatch { .. } => {
                        panic!("Y is never changed by guarded X flips");
                    }
                }
            }
            attempts
        }));
    }

    let attempts: u64 = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .sum();
    assert!(attempts >= u64::try_from(THREADS * FLIPS_PER_THREAD).unwrap());
    assert_eq!(state.load(Ordering::SeqCst), Ok(squarebit(2)));
}

#[test]
fn full_state_load_never_observes_a_torn_pair() {
    let state = Arc::new(AtomicSquarebit::new(squarebit(0)));
    let writer_state = Arc::clone(&state);
    let writer = thread::spawn(move || {
        for _ in 0..10_000 {
            writer_state.store(squarebit(3), Ordering::SeqCst).unwrap();
            writer_state.store(squarebit(0), Ordering::SeqCst).unwrap();
        }
    });

    for _ in 0..10_000 {
        let observed = state.load(Ordering::SeqCst).unwrap();
        assert!(observed == squarebit(0) || observed == squarebit(3));
    }
    writer.join().unwrap();
}
