//! Hallmark lifecycle workload for guarded and packed atomic state transitions.

use crate::{AtomicSquarebit, GuardedExchangeOutcome};
use crate::{AtomicTransition, DimBit};
use std::error::Error;
use std::fmt;
use std::ops::AddAssign;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

/// Four states in the queue-slot lifecycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SlotState {
    /// No producer owns the slot and no value is available: `(0,0)`.
    Empty = 0,
    /// A producer owns the slot and is writing its payload: `(1,0)`.
    Writing = 1,
    /// A complete payload is available to a consumer: `(1,1)`.
    Ready = 3,
    /// A consumer owns the slot and is reading its payload: `(0,1)`.
    Reading = 2,
}

impl SlotState {
    const fn squarebit(self) -> DimBit<2> {
        DimBit::from_validated_value(self as u128)
    }

    const fn from_raw(value: u8) -> Self {
        match value {
            0 => Self::Empty,
            1 => Self::Writing,
            2 => Self::Reading,
            3 => Self::Ready,
            _ => unreachable!(),
        }
    }
}

/// Atomic state implementation used by a queue-slot experiment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueSlotModel {
    /// Exact full-state compare-and-exchange on an ordinary packed word.
    PackedCas,
    /// Guarded one-axis operations, themselves emulated by packed CAS loops.
    GuardedAxes,
}

/// Symbolic atomic work performed by lifecycle transitions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LifecycleCost {
    /// Standalone atomic loads, excluding values returned by CAS attempts.
    pub atomic_loads: u64,
    /// Coherent state observations.
    pub observations: u64,
    /// Compare-and-exchange attempts.
    pub cas_attempts: u64,
    /// Unsuccessful compare-and-exchange attempts.
    pub cas_failures: u64,
    /// Successful read-modify-write operations that left the state unchanged.
    pub no_op_rmws: u64,
    /// Payload loads performed after acquiring the slot.
    pub payload_reads: u64,
    /// Payload stores performed before publishing the slot.
    pub payload_writes: u64,
}

impl AddAssign for LifecycleCost {
    fn add_assign(&mut self, rhs: Self) {
        self.atomic_loads += rhs.atomic_loads;
        self.observations += rhs.observations;
        self.cas_attempts += rhs.cas_attempts;
        self.cas_failures += rhs.cas_failures;
        self.no_op_rmws += rhs.no_op_rmws;
        self.payload_reads += rhs.payload_reads;
        self.payload_writes += rhs.payload_writes;
    }
}

/// Result of one strict lifecycle transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotTransitionOutcome {
    /// The exact expected state advanced to its successor.
    Advanced {
        /// State before the transition.
        previous: SlotState,
        /// State after the transition.
        current: SlotState,
        /// Symbolic atomic work.
        cost: LifecycleCost,
    },
    /// The exact expected state was not present.
    Rejected {
        /// Coherent state observed by the failed logical transition.
        observed: SlotState,
        /// Symbolic atomic work, including any guarded no-op RMW.
        cost: LifecycleCost,
    },
}

/// Result of one nonblocking push attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushOutcome {
    /// Payload was published and the slot is ready.
    Published { cost: LifecycleCost },
    /// Slot was not empty.
    Busy {
        observed: SlotState,
        cost: LifecycleCost,
    },
}

/// Result of one nonblocking pop attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PopOutcome {
    /// One payload was consumed and the slot returned to empty.
    Value { value: usize, cost: LifecycleCost },
    /// Slot was not ready.
    NotReady {
        observed: SlotState,
        cost: LifecycleCost,
    },
}

#[derive(Debug)]
enum StateCell {
    Packed(AtomicU8),
    Guarded(AtomicSquarebit),
}

/// A one-element nonblocking queue-slot lifecycle experiment.
#[derive(Debug)]
pub struct QueueSlot {
    model: QueueSlotModel,
    state: StateCell,
    payload: AtomicUsize,
}

impl QueueSlot {
    /// Constructs one empty slot under the selected state-transition model.
    #[must_use]
    pub fn new(model: QueueSlotModel) -> Self {
        let state = match model {
            QueueSlotModel::PackedCas => StateCell::Packed(AtomicU8::new(SlotState::Empty as u8)),
            QueueSlotModel::GuardedAxes => {
                StateCell::Guarded(AtomicSquarebit::new(SlotState::Empty.squarebit()))
            }
        };
        Self {
            model,
            state,
            payload: AtomicUsize::new(0),
        }
    }

    /// Returns the selected transition model.
    #[must_use]
    pub const fn model(&self) -> QueueSlotModel {
        self.model
    }

    /// Loads one coherent lifecycle state.
    #[must_use]
    pub fn state(&self) -> SlotState {
        match &self.state {
            StateCell::Packed(state) => SlotState::from_raw(state.load(Ordering::SeqCst)),
            StateCell::Guarded(state) => state_from_squarebit(state.load_seqcst()),
        }
    }

    /// Attempts one of the four admitted lifecycle edges.
    ///
    /// # Errors
    ///
    /// Returns an error when `(expected,current)` is not a lifecycle edge.
    pub fn try_transition(
        &self,
        expected: SlotState,
        current: SlotState,
    ) -> Result<SlotTransitionOutcome, QueueSlotError> {
        if successor(expected) != current {
            return Err(QueueSlotError::InvalidTransition { expected, current });
        }
        Ok(match &self.state {
            StateCell::Packed(state) => packed_transition(state, expected, current),
            StateCell::Guarded(state) => guarded_transition(state, expected, current),
        })
    }

    /// Attempts to claim an empty slot, write `value`, and publish it as ready.
    ///
    /// # Errors
    ///
    /// Returns an error only if the private lifecycle invariant is violated.
    pub fn try_push(&self, value: usize) -> Result<PushOutcome, QueueSlotError> {
        let claim = self.try_transition(SlotState::Empty, SlotState::Writing)?;
        let mut cost = outcome_cost(claim);
        if let SlotTransitionOutcome::Rejected { observed, .. } = claim {
            return Ok(PushOutcome::Busy { observed, cost });
        }

        self.payload.store(value, Ordering::Relaxed);
        cost.payload_writes += 1;
        let publish = self.try_transition(SlotState::Writing, SlotState::Ready)?;
        cost += outcome_cost(publish);
        match publish {
            SlotTransitionOutcome::Advanced { .. } => Ok(PushOutcome::Published { cost }),
            SlotTransitionOutcome::Rejected { observed, .. } => {
                Err(QueueSlotError::LifecycleInvariant {
                    expected: SlotState::Writing,
                    observed,
                })
            }
        }
    }

    /// Attempts to acquire a ready slot, read it, and release it as empty.
    ///
    /// # Errors
    ///
    /// Returns an error only if the private lifecycle invariant is violated.
    pub fn try_pop(&self) -> Result<PopOutcome, QueueSlotError> {
        let acquire = self.try_transition(SlotState::Ready, SlotState::Reading)?;
        let mut cost = outcome_cost(acquire);
        if let SlotTransitionOutcome::Rejected { observed, .. } = acquire {
            return Ok(PopOutcome::NotReady { observed, cost });
        }

        let value = self.payload.load(Ordering::Relaxed);
        cost.payload_reads += 1;
        let release = self.try_transition(SlotState::Reading, SlotState::Empty)?;
        cost += outcome_cost(release);
        match release {
            SlotTransitionOutcome::Advanced { .. } => Ok(PopOutcome::Value { value, cost }),
            SlotTransitionOutcome::Rejected { observed, .. } => {
                Err(QueueSlotError::LifecycleInvariant {
                    expected: SlotState::Reading,
                    observed,
                })
            }
        }
    }
}

/// Invalid request or an impossible private queue-slot state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueSlotError {
    /// Requested pair is not one edge of the lifecycle cycle.
    InvalidTransition {
        expected: SlotState,
        current: SlotState,
    },
    /// An owned intermediate state was unexpectedly lost.
    LifecycleInvariant {
        expected: SlotState,
        observed: SlotState,
    },
}

impl fmt::Display for QueueSlotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidTransition { expected, current } => {
                write!(
                    formatter,
                    "{expected:?} -> {current:?} is not a lifecycle edge"
                )
            }
            Self::LifecycleInvariant { expected, observed } => write!(
                formatter,
                "owned state {expected:?} was unexpectedly observed as {observed:?}"
            ),
        }
    }
}

impl Error for QueueSlotError {}

const fn successor(state: SlotState) -> SlotState {
    match state {
        SlotState::Empty => SlotState::Writing,
        SlotState::Writing => SlotState::Ready,
        SlotState::Ready => SlotState::Reading,
        SlotState::Reading => SlotState::Empty,
    }
}

fn packed_transition(
    state: &AtomicU8,
    expected: SlotState,
    current: SlotState,
) -> SlotTransitionOutcome {
    match state.compare_exchange(
        expected as u8,
        current as u8,
        success_order(expected),
        failure_order(expected),
    ) {
        Ok(previous) => SlotTransitionOutcome::Advanced {
            previous: SlotState::from_raw(previous),
            current,
            cost: LifecycleCost {
                atomic_loads: 0,
                observations: 1,
                cas_attempts: 1,
                ..LifecycleCost::default()
            },
        },
        Err(observed) => SlotTransitionOutcome::Rejected {
            observed: SlotState::from_raw(observed),
            cost: LifecycleCost {
                atomic_loads: 0,
                observations: 1,
                cas_attempts: 1,
                cas_failures: 1,
                ..LifecycleCost::default()
            },
        },
    }
}

fn guarded_transition(
    state: &AtomicSquarebit,
    expected: SlotState,
    current: SlotState,
) -> SlotTransitionOutcome {
    let outcome = match (expected, current) {
        (SlotState::Empty, SlotState::Writing) => state.xchg_x_if_y(
            false,
            true,
            success_order(expected),
            failure_order(expected),
        ),
        (SlotState::Writing, SlotState::Ready) => {
            state.xchg_y_if_x(true, true, success_order(expected), failure_order(expected))
        }
        (SlotState::Ready, SlotState::Reading) => state.xchg_x_if_y(
            true,
            false,
            success_order(expected),
            failure_order(expected),
        ),
        (SlotState::Reading, SlotState::Empty) => state.xchg_y_if_x(
            false,
            false,
            success_order(expected),
            failure_order(expected),
        ),
        _ => unreachable!("caller validates lifecycle edges"),
    }
    .expect("lifecycle edges use valid fixed memory orderings");

    match outcome {
        GuardedExchangeOutcome::Exchanged(transition) => {
            guarded_exchange_result(expected, current, transition)
        }
        GuardedExchangeOutcome::GuardMismatch { observed, stats } => {
            SlotTransitionOutcome::Rejected {
                observed: SlotState::from_raw(
                    u8::try_from(observed.value()).expect("a Squarebit fits in u8"),
                ),
                cost: LifecycleCost {
                    atomic_loads: stats.atomic_loads,
                    observations: stats.observations,
                    cas_attempts: stats.cas_attempts,
                    cas_failures: stats.cas_failures,
                    no_op_rmws: 0,
                    payload_reads: 0,
                    payload_writes: 0,
                },
            }
        }
    }
}

fn guarded_exchange_result(
    expected: SlotState,
    current: SlotState,
    transition: AtomicTransition,
) -> SlotTransitionOutcome {
    let previous = SlotState::from_raw(
        u8::try_from(transition.previous.value()).expect("a Squarebit fits in u8"),
    );
    let cost = LifecycleCost {
        atomic_loads: transition.stats.atomic_loads,
        observations: transition.stats.observations,
        cas_attempts: transition.stats.cas_attempts,
        cas_failures: transition.stats.cas_failures,
        no_op_rmws: u64::from(
            transition.stats.state_writes > 0 && transition.previous == transition.current,
        ),
        payload_reads: 0,
        payload_writes: 0,
    };
    if previous == expected {
        SlotTransitionOutcome::Advanced {
            previous,
            current,
            cost,
        }
    } else {
        SlotTransitionOutcome::Rejected {
            observed: previous,
            cost,
        }
    }
}

const fn state_from_squarebit(value: DimBit<2>) -> SlotState {
    match value.value() {
        0 => SlotState::Empty,
        1 => SlotState::Writing,
        2 => SlotState::Reading,
        3 => SlotState::Ready,
        _ => unreachable!(),
    }
}

const fn success_order(expected: SlotState) -> Ordering {
    match expected {
        SlotState::Empty => Ordering::AcqRel,
        SlotState::Writing | SlotState::Reading => Ordering::Release,
        SlotState::Ready => Ordering::Acquire,
    }
}

const fn failure_order(expected: SlotState) -> Ordering {
    match expected {
        SlotState::Empty | SlotState::Ready => Ordering::Acquire,
        SlotState::Writing | SlotState::Reading => Ordering::Relaxed,
    }
}

const fn outcome_cost(outcome: SlotTransitionOutcome) -> LifecycleCost {
    match outcome {
        SlotTransitionOutcome::Advanced { cost, .. }
        | SlotTransitionOutcome::Rejected { cost, .. } => cost,
    }
}
