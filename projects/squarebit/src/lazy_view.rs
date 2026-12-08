//! Demand-materialized opposite-orientation state views.

use crate::dual_view::validate_view_program;
use crate::{DimBit, DualViewError, StateMatrix, StateViewObservation, StateViewOperation};
use std::array;

/// Authoritative orientation for a granular lazy secondary-view cache.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LazyViewPolicy {
    RowPrimary,
    PlanePrimary,
}

impl LazyViewPolicy {
    /// Both lazy policies in the first comparison.
    pub const ALL: [Self; 2] = [Self::RowPrimary, Self::PlanePrimary];
}

/// Unweighted primary-store and secondary-cache events.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LazyViewCost {
    pub initial_representation_bits: u64,
    pub peak_representation_bits: u64,
    pub final_representation_bits: u64,
    pub row_reads: u64,
    pub row_writes: u64,
    pub plane_word_reads: u64,
    pub plane_word_writes: u64,
    pub cell_bit_extractions: u64,
    pub cell_bit_insertions: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub cache_read_fills: u64,
    pub cache_write_allocations: u64,
    pub cache_invalidations: u64,
    pub read_observations: u64,
    pub validated_operations: u64,
}

/// Canonical result, observations, occupancy, and events for one lazy policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LazyViewTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub policy: LazyViewPolicy,
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub observations: Vec<StateViewObservation<DIMENSIONS>>,
    pub cost: LazyViewCost,
    pub cache_consistency_checks: usize,
    pub setup_conversion_excluded: bool,
    pub result_conversion_excluded: bool,
    pub verification_checks_excluded: bool,
}

/// Executes a fully prevalidated program with a granular lazy secondary view.
///
/// # Errors
///
/// Returns the same pre-execution address, mask, and item-limit errors as the
/// dual-view trace. An internal cache-coherence failure reports the operation
/// that exposed it.
pub fn trace_lazy_view_program<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
    policy: LazyViewPolicy,
) -> Result<LazyViewTrace<ITEMS, DIMENSIONS>, DualViewError> {
    validate_view_program::<ITEMS, DIMENSIONS>(operations)?;
    let canonical_bits = representation_bits::<ITEMS, DIMENSIONS>();
    let mut cost = LazyViewCost {
        initial_representation_bits: canonical_bits,
        peak_representation_bits: canonical_bits,
        validated_operations: u64::try_from(operations.len()).unwrap_or(u64::MAX),
        ..LazyViewCost::default()
    };

    let (state, observations) = match policy {
        LazyViewPolicy::RowPrimary => {
            let mut store = LazyRowPrimary::from_state(input);
            let mut observations = Vec::new();
            for (operation_index, operation) in operations.iter().copied().enumerate() {
                if let Some(observation) = store.execute_one(operation, &mut cost) {
                    observations.push(observation);
                }
                update_row_primary_storage::<ITEMS, DIMENSIONS>(&store, &mut cost);
                if !store.is_consistent() {
                    return Err(DualViewError::CoherenceViolation {
                        operation: operation_index,
                    });
                }
            }
            cost.final_representation_bits = row_primary_bits::<ITEMS, DIMENSIONS>(&store);
            (store.into_state(), observations)
        }
        LazyViewPolicy::PlanePrimary => {
            let mut store = LazyPlanePrimary::from_state(input);
            let mut observations = Vec::new();
            for (operation_index, operation) in operations.iter().copied().enumerate() {
                if let Some(observation) = store.execute_one(operation, &mut cost) {
                    observations.push(observation);
                }
                update_plane_primary_storage::<ITEMS, DIMENSIONS>(&store, &mut cost);
                if !store.is_consistent() {
                    return Err(DualViewError::CoherenceViolation {
                        operation: operation_index,
                    });
                }
            }
            cost.final_representation_bits = plane_primary_bits::<ITEMS, DIMENSIONS>(&store);
            (store.into_state(), observations)
        }
    };

    Ok(LazyViewTrace {
        policy,
        state,
        observations,
        cost,
        cache_consistency_checks: operations.len(),
        setup_conversion_excluded: true,
        result_conversion_excluded: true,
        verification_checks_excluded: true,
    })
}

struct LazyRowPrimary<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [u128; ITEMS],
    cached_planes: [Option<u128>; DIMENSIONS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> LazyRowPrimary<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            rows: array::from_fn(|item| state.rows()[item].value()),
            cached_planes: [None; DIMENSIONS],
        }
    }

    fn execute_one(
        &mut self,
        operation: StateViewOperation<DIMENSIONS>,
        cost: &mut LazyViewCost,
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
                let item_mask = if let Some(plane) = self.cached_planes[dimension] {
                    cost.cache_hits += 1;
                    cost.plane_word_reads += 1;
                    plane
                } else {
                    cost.cache_misses += 1;
                    let mut plane = 0_u128;
                    for item in 0..ITEMS {
                        cost.row_reads += 1;
                        cost.cell_bit_extractions += 1;
                        plane |= ((self.rows[item] >> dimension) & 1) << item;
                    }
                    self.cached_planes[dimension] = Some(plane);
                    cost.plane_word_writes += 1;
                    cost.cache_read_fills += 1;
                    plane
                };
                cost.read_observations += 1;
                Some(StateViewObservation::Plane {
                    dimension,
                    item_mask,
                })
            }
            StateViewOperation::ReplaceRow { item, value } => {
                cost.row_reads += 1;
                let changed = self.rows[item] ^ value.value();
                self.rows[item] = value.value();
                cost.row_writes += 1;
                for dimension in 0..DIMENSIONS {
                    if changed & (1_u128 << dimension) != 0
                        && self.cached_planes[dimension].take().is_some()
                    {
                        cost.cache_invalidations += 1;
                    }
                }
                None
            }
            StateViewOperation::ReplacePlane {
                dimension,
                item_mask,
            } => {
                for item in 0..ITEMS {
                    cost.row_reads += 1;
                    self.rows[item] = set_bit(
                        self.rows[item],
                        dimension,
                        item_mask & (1_u128 << item) != 0,
                    );
                    cost.row_writes += 1;
                    cost.cell_bit_insertions += 1;
                }
                if self.cached_planes[dimension].is_none() {
                    cost.cache_write_allocations += 1;
                }
                self.cached_planes[dimension] = Some(item_mask);
                cost.plane_word_writes += 1;
                None
            }
        }
    }

    fn is_consistent(&self) -> bool {
        for dimension in 0..DIMENSIONS {
            if let Some(plane) = self.cached_planes[dimension] {
                for item in 0..ITEMS {
                    let row_bit = self.rows[item] & (1_u128 << dimension) != 0;
                    let plane_bit = plane & (1_u128 << item) != 0;
                    if row_bit != plane_bit {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        rows_to_state(self.rows)
    }
}

struct LazyPlanePrimary<const ITEMS: usize, const DIMENSIONS: usize> {
    planes: [u128; DIMENSIONS],
    cached_rows: [Option<u128>; ITEMS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> LazyPlanePrimary<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            planes: state_to_planes(state),
            cached_rows: [None; ITEMS],
        }
    }

    fn execute_one(
        &mut self,
        operation: StateViewOperation<DIMENSIONS>,
        cost: &mut LazyViewCost,
    ) -> Option<StateViewObservation<DIMENSIONS>> {
        match operation {
            StateViewOperation::ReadRow { item } => {
                let packed = if let Some(row) = self.cached_rows[item] {
                    cost.cache_hits += 1;
                    cost.row_reads += 1;
                    row
                } else {
                    cost.cache_misses += 1;
                    let mut row = 0_u128;
                    for dimension in 0..DIMENSIONS {
                        cost.plane_word_reads += 1;
                        cost.cell_bit_extractions += 1;
                        row |= ((self.planes[dimension] >> item) & 1) << dimension;
                    }
                    self.cached_rows[item] = Some(row);
                    cost.row_writes += 1;
                    cost.cache_read_fills += 1;
                    row
                };
                cost.read_observations += 1;
                Some(StateViewObservation::Row {
                    item,
                    value: DimBit::from_validated_value(packed),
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
                for dimension in 0..DIMENSIONS {
                    cost.plane_word_reads += 1;
                    self.planes[dimension] = set_bit(
                        self.planes[dimension],
                        item,
                        value.value() & (1_u128 << dimension) != 0,
                    );
                    cost.plane_word_writes += 1;
                    cost.cell_bit_insertions += 1;
                }
                if self.cached_rows[item].is_none() {
                    cost.cache_write_allocations += 1;
                }
                self.cached_rows[item] = Some(value.value());
                cost.row_writes += 1;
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
                    if changed & (1_u128 << item) != 0 && self.cached_rows[item].take().is_some() {
                        cost.cache_invalidations += 1;
                    }
                }
                None
            }
        }
    }

    fn is_consistent(&self) -> bool {
        for item in 0..ITEMS {
            if let Some(row) = self.cached_rows[item] {
                for dimension in 0..DIMENSIONS {
                    let row_bit = row & (1_u128 << dimension) != 0;
                    let plane_bit = self.planes[dimension] & (1_u128 << item) != 0;
                    if row_bit != plane_bit {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        planes_to_state(self.planes)
    }
}

fn update_row_primary_storage<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &LazyRowPrimary<ITEMS, DIMENSIONS>,
    cost: &mut LazyViewCost,
) {
    cost.peak_representation_bits = cost.peak_representation_bits.max(row_primary_bits(store));
}

fn update_plane_primary_storage<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &LazyPlanePrimary<ITEMS, DIMENSIONS>,
    cost: &mut LazyViewCost,
) {
    cost.peak_representation_bits = cost.peak_representation_bits.max(plane_primary_bits(store));
}

fn row_primary_bits<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &LazyRowPrimary<ITEMS, DIMENSIONS>,
) -> u64 {
    let cached = store
        .cached_planes
        .iter()
        .filter(|plane| plane.is_some())
        .count();
    representation_bits::<ITEMS, DIMENSIONS>()
        .saturating_add(usize_as_u64(cached.saturating_mul(ITEMS)))
}

fn plane_primary_bits<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &LazyPlanePrimary<ITEMS, DIMENSIONS>,
) -> u64 {
    let cached = store.cached_rows.iter().filter(|row| row.is_some()).count();
    representation_bits::<ITEMS, DIMENSIONS>()
        .saturating_add(usize_as_u64(cached.saturating_mul(DIMENSIONS)))
}

fn representation_bits<const ITEMS: usize, const DIMENSIONS: usize>() -> u64 {
    usize_as_u64(ITEMS.saturating_mul(DIMENSIONS))
}

fn usize_as_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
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
