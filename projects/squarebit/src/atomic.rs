//! Linearizable Squarebit operations emulated with an ordinary packed atomic.

use crate::DimBit;
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

/// A logical atomic Squarebit implemented as a packed ordinary `AtomicU8`.
///
/// This is the binary CAS-loop baseline for future architecture comparisons,
/// not evidence of native Squarebit hardware.
#[derive(Debug)]
pub struct AtomicSquarebit {
    value: AtomicU8,
}

/// Counts observable work performed by a guarded CAS loop.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TransitionStats {
    /// Standalone atomic loads, excluding values returned by CAS attempts.
    pub atomic_loads: u64,
    /// Coherent states observed, including the initial load.
    pub observations: u64,
    /// Compare-exchange operations attempted.
    pub cas_attempts: u64,
    /// Unsuccessful compare-exchange attempts, including mismatch, interference,
    /// or permitted spurious failure.
    pub cas_failures: u64,
    /// Successful CAS operations that entered the atomic modification order.
    pub state_writes: u64,
}

/// One successful atomic state transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AtomicTransition {
    /// Coherent state immediately before the transition.
    pub previous: DimBit<2>,
    /// Coherent state immediately after the transition.
    pub current: DimBit<2>,
    /// Work performed by the operation.
    pub stats: TransitionStats,
}

/// Result of full-state compare-and-exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompareExchangeOutcome {
    /// Expected state matched and the desired state was installed.
    Exchanged(AtomicTransition),
    /// Expected state did not match; the coherent observed state is returned.
    Mismatch {
        /// Coherent state that failed the comparison.
        observed: DimBit<2>,
        /// Work performed by the failed operation.
        stats: TransitionStats,
    },
}

/// Result of an exchange or flip guarded by the other axis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardedExchangeOutcome {
    /// The guard matched and the target-axis transition linearized.
    Exchanged(AtomicTransition),
    /// The guard did not match and no write was attempted.
    GuardMismatch {
        /// Coherent full state observed at the operation's linearization point.
        observed: DimBit<2>,
        /// Work performed before rejecting the guard.
        stats: TransitionStats,
    },
}

impl AtomicSquarebit {
    pub(crate) fn load_seqcst(&self) -> DimBit<2> {
        unpack(self.value.load(Ordering::SeqCst))
    }

    /// Constructs a packed atomic from one validated Squarebit.
    #[must_use]
    pub fn new(value: DimBit<2>) -> Self {
        Self {
            value: AtomicU8::new(packed(value)),
        }
    }

    /// Loads one coherent full state.
    ///
    /// # Errors
    ///
    /// Returns an error when `order` is invalid for an atomic load.
    pub fn load(&self, order: Ordering) -> Result<DimBit<2>, AtomicSquarebitError> {
        validate_load_order(order)?;
        Ok(unpack(self.value.load(order)))
    }

    /// Stores one coherent full state.
    ///
    /// # Errors
    ///
    /// Returns an error when `order` is invalid for an atomic store.
    pub fn store(&self, desired: DimBit<2>, order: Ordering) -> Result<(), AtomicSquarebitError> {
        validate_store_order(order)?;
        self.value.store(packed(desired), order);
        Ok(())
    }

    /// Atomically replaces the full state exactly when it equals `expected`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid success/failure ordering pair.
    pub fn compare_exchange(
        &self,
        expected: DimBit<2>,
        desired: DimBit<2>,
        success: Ordering,
        failure: Ordering,
    ) -> Result<CompareExchangeOutcome, AtomicSquarebitError> {
        validate_compare_exchange_orders(success, failure)?;
        match self
            .value
            .compare_exchange(packed(expected), packed(desired), success, failure)
        {
            Ok(previous) => Ok(CompareExchangeOutcome::Exchanged(AtomicTransition {
                previous: unpack(previous),
                current: desired,
                stats: TransitionStats {
                    observations: 1,
                    atomic_loads: 0,
                    cas_attempts: 1,
                    cas_failures: 0,
                    state_writes: 1,
                },
            })),
            Err(observed) => Ok(CompareExchangeOutcome::Mismatch {
                observed: unpack(observed),
                stats: TransitionStats {
                    observations: 1,
                    atomic_loads: 0,
                    cas_attempts: 1,
                    cas_failures: 1,
                    state_writes: 0,
                },
            }),
        }
    }

    /// Atomically exchanges X when Y equals `expected_y`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid success/failure ordering pair.
    pub fn xchg_x_if_y(
        &self,
        expected_y: bool,
        desired_x: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        self.exchange_if(1, expected_y, 0, desired_x, success, failure)
    }

    /// Atomically exchanges Y when X equals `expected_x`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid success/failure ordering pair.
    pub fn xchg_y_if_x(
        &self,
        expected_x: bool,
        desired_y: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        self.exchange_if(0, expected_x, 1, desired_y, success, failure)
    }

    /// Atomically flips X when Y equals `expected_y`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid success/failure ordering pair.
    pub fn flip_x_if_y(
        &self,
        expected_y: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        self.flip_if(1, expected_y, 0, success, failure)
    }

    /// Atomically flips Y when X equals `expected_x`.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid success/failure ordering pair.
    pub fn flip_y_if_x(
        &self,
        expected_x: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        self.flip_if(0, expected_x, 1, success, failure)
    }

    fn exchange_if(
        &self,
        guard_axis: u8,
        expected_guard: bool,
        target_axis: u8,
        desired_target: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        validate_compare_exchange_orders(success, failure)?;
        let expected = replace_bit(
            replace_bit(0, guard_axis, expected_guard),
            target_axis,
            !desired_target,
        );
        let desired = replace_bit(expected, target_axis, desired_target);
        match self
            .value
            .compare_exchange(expected, desired, success, failure)
        {
            Ok(previous) => Ok(GuardedExchangeOutcome::Exchanged(AtomicTransition {
                previous: unpack(previous),
                current: unpack(desired),
                stats: TransitionStats {
                    atomic_loads: 0,
                    observations: 1,
                    cas_attempts: 1,
                    cas_failures: 0,
                    state_writes: 1,
                },
            })),
            Err(observed) if bit(observed, guard_axis) == expected_guard => {
                Ok(GuardedExchangeOutcome::Exchanged(AtomicTransition {
                    previous: unpack(observed),
                    current: unpack(observed),
                    stats: TransitionStats {
                        atomic_loads: 0,
                        observations: 1,
                        cas_attempts: 1,
                        cas_failures: 1,
                        state_writes: 0,
                    },
                }))
            }
            Err(observed) => Ok(GuardedExchangeOutcome::GuardMismatch {
                observed: unpack(observed),
                stats: TransitionStats {
                    atomic_loads: 0,
                    observations: 1,
                    cas_attempts: 1,
                    cas_failures: 1,
                    state_writes: 0,
                },
            }),
        }
    }

    fn flip_if(
        &self,
        guard_axis: u8,
        expected_guard: bool,
        target_axis: u8,
        success: Ordering,
        failure: Ordering,
    ) -> Result<GuardedExchangeOutcome, AtomicSquarebitError> {
        validate_compare_exchange_orders(success, failure)?;
        let mut stats = TransitionStats {
            atomic_loads: 1,
            observations: 1,
            ..TransitionStats::default()
        };
        let mut observed = self.value.load(failure);

        loop {
            if bit(observed, guard_axis) != expected_guard {
                return Ok(GuardedExchangeOutcome::GuardMismatch {
                    observed: unpack(observed),
                    stats,
                });
            }

            let current_target = bit(observed, target_axis);
            let next_target = !current_target;
            let desired = replace_bit(observed, target_axis, next_target);
            stats.cas_attempts += 1;

            match self
                .value
                .compare_exchange_weak(observed, desired, success, failure)
            {
                Ok(previous) => {
                    stats.state_writes += 1;
                    return Ok(GuardedExchangeOutcome::Exchanged(AtomicTransition {
                        previous: unpack(previous),
                        current: unpack(desired),
                        stats,
                    }));
                }
                Err(interference) => {
                    observed = interference;
                    stats.observations += 1;
                    stats.cas_failures += 1;
                }
            }
        }
    }
}

/// Ordering validation failures for atomic Squarebit operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AtomicSquarebitError {
    /// Ordering cannot be used for a load.
    InvalidLoadOrdering { order: Ordering },
    /// Ordering cannot be used for a store.
    InvalidStoreOrdering { order: Ordering },
    /// Success and failure orderings are not a valid compare-exchange pair.
    InvalidCompareExchangeOrdering {
        success: Ordering,
        failure: Ordering,
    },
}

impl fmt::Display for AtomicSquarebitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidLoadOrdering { order } => {
                write!(formatter, "{order:?} is invalid for an atomic load")
            }
            Self::InvalidStoreOrdering { order } => {
                write!(formatter, "{order:?} is invalid for an atomic store")
            }
            Self::InvalidCompareExchangeOrdering { success, failure } => write!(
                formatter,
                "failure ordering {failure:?} is invalid with success ordering {success:?}"
            ),
        }
    }
}

impl Error for AtomicSquarebitError {}

fn packed(value: DimBit<2>) -> u8 {
    u8::try_from(value.value()).expect("a Squarebit always fits in u8")
}

fn unpack(value: u8) -> DimBit<2> {
    DimBit::from_validated_value(u128::from(value))
}

const fn bit(value: u8, axis: u8) -> bool {
    value & (1 << axis) != 0
}

const fn replace_bit(value: u8, axis: u8, replacement: bool) -> u8 {
    let mask = 1 << axis;
    if replacement {
        value | mask
    } else {
        value & !mask
    }
}

fn validate_load_order(order: Ordering) -> Result<(), AtomicSquarebitError> {
    match order {
        Ordering::Relaxed | Ordering::Acquire | Ordering::SeqCst => Ok(()),
        _ => Err(AtomicSquarebitError::InvalidLoadOrdering { order }),
    }
}

fn validate_store_order(order: Ordering) -> Result<(), AtomicSquarebitError> {
    match order {
        Ordering::Relaxed | Ordering::Release | Ordering::SeqCst => Ok(()),
        _ => Err(AtomicSquarebitError::InvalidStoreOrdering { order }),
    }
}

fn validate_compare_exchange_orders(
    success: Ordering,
    failure: Ordering,
) -> Result<(), AtomicSquarebitError> {
    let valid = match success {
        Ordering::Relaxed | Ordering::Release => matches!(failure, Ordering::Relaxed),
        Ordering::Acquire | Ordering::AcqRel => {
            matches!(failure, Ordering::Relaxed | Ordering::Acquire)
        }
        Ordering::SeqCst => {
            matches!(
                failure,
                Ordering::Relaxed | Ordering::Acquire | Ordering::SeqCst
            )
        }
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(AtomicSquarebitError::InvalidCompareExchangeOrdering { success, failure })
    }
}
