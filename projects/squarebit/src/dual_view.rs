//! Row-only, plane-only, and eagerly coherent dual-view state traces.

use crate::{DimBit, StateMatrix};
use std::array;
use std::error::Error;
use std::fmt;

/// Storage policy for a mixed row/plane access program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DualViewPolicy {
    RowOnly,
    PlaneOnly,
    EagerDual,
}

impl DualViewPolicy {
    /// Every policy in the first dual-view comparison.
    pub const ALL: [Self; 3] = [Self::RowOnly, Self::PlaneOnly, Self::EagerDual];
}

/// One validated-program operation over item rows or dimension planes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateViewOperation<const DIMENSIONS: usize> {
    ReadRow {
        item: usize,
    },
    ReadPlane {
        dimension: usize,
    },
    ReplaceRow {
        item: usize,
        value: DimBit<DIMENSIONS>,
    },
    ReplacePlane {
        dimension: usize,
        item_mask: u128,
    },
}

/// One typed value observed by a read operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateViewObservation<const DIMENSIONS: usize> {
    Row {
        item: usize,
        value: DimBit<DIMENSIONS>,
    },
    Plane {
        dimension: usize,
        item_mask: u128,
    },
}

/// Unweighted representation events from one mixed-view program.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DualViewCost {
    pub stored_representation_bits: u64,
    pub row_reads: u64,
    pub row_writes: u64,
    pub plane_word_reads: u64,
    pub plane_word_writes: u64,
    pub cell_bit_extractions: u64,
    pub cell_bit_insertions: u64,
    pub changed_counterparts: u64,
    pub read_observations: u64,
    pub validated_operations: u64,
}

/// Canonical result, observations, and cost for one policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DualViewTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub policy: DualViewPolicy,
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub observations: Vec<StateViewObservation<DIMENSIONS>>,
    pub cost: DualViewCost,
    pub eager_coherence_checks: usize,
    pub setup_conversion_excluded: bool,
    pub result_conversion_excluded: bool,
    pub verification_checks_excluded: bool,
}

/// Invalid mixed-view program or unsupported packed plane shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DualViewError {
    ItemLimit {
        items: usize,
        maximum: usize,
    },
    ItemOutOfRange {
        operation: usize,
        item: usize,
        items: usize,
    },
    DimensionOutOfRange {
        operation: usize,
        dimension: usize,
        dimensions: usize,
    },
    ItemMaskOutOfRange {
        operation: usize,
        item_mask: u128,
        items: usize,
    },
    CoherenceViolation {
        operation: usize,
    },
}

impl fmt::Display for DualViewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ItemLimit { items, maximum } => write!(
                formatter,
                "dual-view packed planes support at most {maximum} items; received {items}"
            ),
            Self::ItemOutOfRange {
                operation,
                item,
                items,
            } => write!(
                formatter,
                "operation {operation} addresses item {item} outside 0..{items}"
            ),
            Self::DimensionOutOfRange {
                operation,
                dimension,
                dimensions,
            } => write!(
                formatter,
                "operation {operation} addresses dimension {dimension} outside 0..{dimensions}"
            ),
            Self::ItemMaskOutOfRange {
                operation,
                item_mask,
                items,
            } => write!(
                formatter,
                "operation {operation} item mask {item_mask:#x} exceeds {items} items"
            ),
            Self::CoherenceViolation { operation } => write!(
                formatter,
                "eager dual views diverged after operation {operation}"
            ),
        }
    }
}

impl Error for DualViewError {}

/// Executes a fully prevalidated row/plane access program.
///
/// Setup and canonical result conversion are outside the event vector but are
/// marked as exclusions. Eager-dual verification checks are also instrumentation
/// rather than charged representation events.
///
/// # Errors
///
/// Returns an error before execution for an unsupported item count or any
/// invalid operation address/mask. An internal eager coherence failure is
/// returned with the operation index that exposed it.
pub fn trace_dual_view_program<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
    policy: DualViewPolicy,
) -> Result<DualViewTrace<ITEMS, DIMENSIONS>, DualViewError> {
    validate_view_program::<ITEMS, DIMENSIONS>(operations)?;
    let validated_operations = u64::try_from(operations.len()).unwrap_or(u64::MAX);
    let mut cost = DualViewCost {
        stored_representation_bits: stored_bits::<ITEMS, DIMENSIONS>(policy),
        validated_operations,
        ..DualViewCost::default()
    };

    let (state, observations, eager_coherence_checks) = match policy {
        DualViewPolicy::RowOnly => {
            let mut store = RowStore::from_state(input);
            let observations = store.execute(operations, &mut cost);
            (store.into_state(), observations, 0)
        }
        DualViewPolicy::PlaneOnly => {
            let mut store = PlaneStore::from_state(input);
            let observations = store.execute(operations, &mut cost);
            (store.into_state(), observations, 0)
        }
        DualViewPolicy::EagerDual => {
            let mut store = EagerDualStore::from_state(input);
            let mut observations = Vec::new();
            for (operation_index, operation) in operations.iter().copied().enumerate() {
                if let Some(observation) = store.execute_one(operation, &mut cost) {
                    observations.push(observation);
                }
                if !store.is_coherent() {
                    return Err(DualViewError::CoherenceViolation {
                        operation: operation_index,
                    });
                }
            }
            (store.into_state(), observations, operations.len())
        }
    };

    Ok(DualViewTrace {
        policy,
        state,
        observations,
        cost,
        eager_coherence_checks,
        setup_conversion_excluded: true,
        result_conversion_excluded: true,
        verification_checks_excluded: true,
    })
}

#[derive(Clone, Copy)]
struct RowStore<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [u128; ITEMS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> RowStore<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            rows: array::from_fn(|item| state.rows()[item].value()),
        }
    }

    fn execute(
        &mut self,
        operations: &[StateViewOperation<DIMENSIONS>],
        cost: &mut DualViewCost,
    ) -> Vec<StateViewObservation<DIMENSIONS>> {
        let mut observations = Vec::new();
        for operation in operations.iter().copied() {
            match operation {
                StateViewOperation::ReadRow { item } => {
                    cost.row_reads += 1;
                    cost.read_observations += 1;
                    observations.push(StateViewObservation::Row {
                        item,
                        value: DimBit::from_validated_value(self.rows[item]),
                    });
                }
                StateViewOperation::ReadPlane { dimension } => {
                    let mut item_mask = 0_u128;
                    for item in 0..ITEMS {
                        cost.row_reads += 1;
                        cost.cell_bit_extractions += 1;
                        item_mask |= ((self.rows[item] >> dimension) & 1) << item;
                    }
                    cost.read_observations += 1;
                    observations.push(StateViewObservation::Plane {
                        dimension,
                        item_mask,
                    });
                }
                StateViewOperation::ReplaceRow { item, value } => {
                    self.rows[item] = value.value();
                    cost.row_writes += 1;
                }
                StateViewOperation::ReplacePlane {
                    dimension,
                    item_mask,
                } => {
                    for item in 0..ITEMS {
                        cost.row_reads += 1;
                        cost.cell_bit_insertions += 1;
                        self.rows[item] = set_bit(
                            self.rows[item],
                            dimension,
                            item_mask & (1_u128 << item) != 0,
                        );
                        cost.row_writes += 1;
                    }
                }
            }
        }
        observations
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        rows_to_state(self.rows)
    }
}

#[derive(Clone, Copy)]
struct PlaneStore<const ITEMS: usize, const DIMENSIONS: usize> {
    planes: [u128; DIMENSIONS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> PlaneStore<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            planes: state_to_planes(state),
        }
    }

    fn execute(
        &mut self,
        operations: &[StateViewOperation<DIMENSIONS>],
        cost: &mut DualViewCost,
    ) -> Vec<StateViewObservation<DIMENSIONS>> {
        let mut observations = Vec::new();
        for operation in operations.iter().copied() {
            match operation {
                StateViewOperation::ReadRow { item } => {
                    let mut packed = 0_u128;
                    for dimension in 0..DIMENSIONS {
                        cost.plane_word_reads += 1;
                        cost.cell_bit_extractions += 1;
                        packed |= ((self.planes[dimension] >> item) & 1) << dimension;
                    }
                    cost.read_observations += 1;
                    observations.push(StateViewObservation::Row {
                        item,
                        value: DimBit::from_validated_value(packed),
                    });
                }
                StateViewOperation::ReadPlane { dimension } => {
                    cost.plane_word_reads += 1;
                    cost.read_observations += 1;
                    observations.push(StateViewObservation::Plane {
                        dimension,
                        item_mask: self.planes[dimension],
                    });
                }
                StateViewOperation::ReplaceRow { item, value } => {
                    for dimension in 0..DIMENSIONS {
                        cost.plane_word_reads += 1;
                        cost.cell_bit_insertions += 1;
                        self.planes[dimension] = set_bit(
                            self.planes[dimension],
                            item,
                            value.value() & (1_u128 << dimension) != 0,
                        );
                        cost.plane_word_writes += 1;
                    }
                }
                StateViewOperation::ReplacePlane {
                    dimension,
                    item_mask,
                } => {
                    self.planes[dimension] = item_mask;
                    cost.plane_word_writes += 1;
                }
            }
        }
        observations
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        planes_to_state(self.planes)
    }
}

#[derive(Clone, Copy)]
struct EagerDualStore<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [u128; ITEMS],
    planes: [u128; DIMENSIONS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> EagerDualStore<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            rows: array::from_fn(|item| state.rows()[item].value()),
            planes: state_to_planes(state),
        }
    }

    fn execute_one(
        &mut self,
        operation: StateViewOperation<DIMENSIONS>,
        cost: &mut DualViewCost,
    ) -> Option<StateViewObservation<DIMENSIONS>> {
        match operation {
            StateViewOperation::ReadRow { item } => {
                cost.row_reads += 1;
                cost.read_observations += 1;
                Some(StateViewObservation::Row {
                    item,
                    value: DimBit::from_validated_value(self.rows[item]),
                })
            }
            StateViewOperation::ReadPlane { dimension } => {
                cost.plane_word_reads += 1;
                cost.read_observations += 1;
                Some(StateViewObservation::Plane {
                    dimension,
                    item_mask: self.planes[dimension],
                })
            }
            StateViewOperation::ReplaceRow { item, value } => {
                cost.row_reads += 1;
                let changed = self.rows[item] ^ value.value();
                self.rows[item] = value.value();
                cost.row_writes += 1;
                for dimension in 0..DIMENSIONS {
                    if changed & (1_u128 << dimension) != 0 {
                        cost.plane_word_reads += 1;
                        self.planes[dimension] = set_bit(
                            self.planes[dimension],
                            item,
                            value.value() & (1_u128 << dimension) != 0,
                        );
                        cost.plane_word_writes += 1;
                        cost.cell_bit_insertions += 1;
                        cost.changed_counterparts += 1;
                    }
                }
                None
            }
            StateViewOperation::ReplacePlane {
                dimension,
                item_mask,
            } => {
                cost.plane_word_reads += 1;
                let changed = self.planes[dimension] ^ item_mask;
                self.planes[dimension] = item_mask;
                cost.plane_word_writes += 1;
                for item in 0..ITEMS {
                    if changed & (1_u128 << item) != 0 {
                        cost.row_reads += 1;
                        self.rows[item] = set_bit(
                            self.rows[item],
                            dimension,
                            item_mask & (1_u128 << item) != 0,
                        );
                        cost.row_writes += 1;
                        cost.cell_bit_insertions += 1;
                        cost.changed_counterparts += 1;
                    }
                }
                None
            }
        }
    }

    fn is_coherent(&self) -> bool {
        for item in 0..ITEMS {
            for dimension in 0..DIMENSIONS {
                let row_bit = self.rows[item] & (1_u128 << dimension) != 0;
                let plane_bit = self.planes[dimension] & (1_u128 << item) != 0;
                if row_bit != plane_bit {
                    return false;
                }
            }
        }
        true
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        rows_to_state(self.rows)
    }
}

pub(crate) fn validate_view_program<const ITEMS: usize, const DIMENSIONS: usize>(
    operations: &[StateViewOperation<DIMENSIONS>],
) -> Result<(), DualViewError> {
    if ITEMS > u128::BITS as usize {
        return Err(DualViewError::ItemLimit {
            items: ITEMS,
            maximum: u128::BITS as usize,
        });
    }
    for (operation_index, operation) in operations.iter().enumerate() {
        match *operation {
            StateViewOperation::ReadRow { item } | StateViewOperation::ReplaceRow { item, .. } => {
                if item >= ITEMS {
                    return Err(DualViewError::ItemOutOfRange {
                        operation: operation_index,
                        item,
                        items: ITEMS,
                    });
                }
            }
            StateViewOperation::ReadPlane { dimension } => {
                validate_operation_dimension::<DIMENSIONS>(operation_index, dimension)?;
            }
            StateViewOperation::ReplacePlane {
                dimension,
                item_mask,
            } => {
                validate_operation_dimension::<DIMENSIONS>(operation_index, dimension)?;
                if item_mask & !item_mask_for::<ITEMS>() != 0 {
                    return Err(DualViewError::ItemMaskOutOfRange {
                        operation: operation_index,
                        item_mask,
                        items: ITEMS,
                    });
                }
            }
        }
    }
    Ok(())
}

fn validate_operation_dimension<const DIMENSIONS: usize>(
    operation: usize,
    dimension: usize,
) -> Result<(), DualViewError> {
    if dimension >= DIMENSIONS {
        Err(DualViewError::DimensionOutOfRange {
            operation,
            dimension,
            dimensions: DIMENSIONS,
        })
    } else {
        Ok(())
    }
}

fn state_to_planes<const ITEMS: usize, const DIMENSIONS: usize>(
    state: StateMatrix<ITEMS, DIMENSIONS>,
) -> [u128; DIMENSIONS] {
    array::from_fn(|dimension| {
        (0..ITEMS).fold(0_u128, |plane, item| {
            plane | (u128::from(state.rows()[item].value() & (1_u128 << dimension) != 0) << item)
        })
    })
}

fn rows_to_state<const ITEMS: usize, const DIMENSIONS: usize>(
    rows: [u128; ITEMS],
) -> StateMatrix<ITEMS, DIMENSIONS> {
    StateMatrix::new(array::from_fn(|item| {
        DimBit::from_validated_value(rows[item])
    }))
    .expect("trace input supplied a valid StateMatrix shape")
}

fn planes_to_state<const ITEMS: usize, const DIMENSIONS: usize>(
    planes: [u128; DIMENSIONS],
) -> StateMatrix<ITEMS, DIMENSIONS> {
    rows_to_state(array::from_fn(|item| {
        (0..DIMENSIONS).fold(0_u128, |row, dimension| {
            row | (((planes[dimension] >> item) & 1) << dimension)
        })
    }))
}

fn set_bit(word: u128, bit: usize, value: bool) -> u128 {
    let mask = 1_u128 << bit;
    if value {
        word | mask
    } else {
        word & !mask
    }
}

const fn item_mask_for<const ITEMS: usize>() -> u128 {
    if ITEMS == u128::BITS as usize {
        u128::MAX
    } else {
        (1_u128 << ITEMS) - 1
    }
}

fn stored_bits<const ITEMS: usize, const DIMENSIONS: usize>(policy: DualViewPolicy) -> u64 {
    let canonical = u64::try_from(ITEMS.saturating_mul(DIMENSIONS)).unwrap_or(u64::MAX);
    match policy {
        DualViewPolicy::RowOnly | DualViewPolicy::PlaneOnly => canonical,
        DualViewPolicy::EagerDual => canonical.saturating_mul(2),
    }
}
