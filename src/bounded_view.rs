//! Capacity-bounded LRU secondary views for multidimensional state.

use crate::dual_view::validate_view_program;
use crate::{
    DimBit, DualViewError, LazyViewPolicy, StateMatrix, StateViewObservation, StateViewOperation,
};
use std::array;
use std::error::Error;
use std::fmt;

/// Invalid bounded-cache configuration or underlying view program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundedViewError {
    Program(DualViewError),
    CapacityOutOfRange {
        policy: LazyViewPolicy,
        capacity: usize,
        maximum: usize,
    },
}

/// Deterministic replacement order for retained secondary slices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewReplacementPolicy {
    /// Refresh replacement order on reads and cached opposite writes.
    Lru,
    /// Preserve insertion/allocation order across reads and cached writes.
    Fifo,
}

impl ViewReplacementPolicy {
    /// Every replacement policy admitted by the controlled bakeoff.
    pub const ALL: [Self; 2] = [Self::Lru, Self::Fifo];

    const fn refresh_on_access(self) -> bool {
        matches!(self, Self::Lru)
    }
}

impl fmt::Display for BoundedViewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Program(error) => error.fmt(formatter),
            Self::CapacityOutOfRange {
                policy,
                capacity,
                maximum,
            } => write!(
                formatter,
                "{policy:?} cache capacity {capacity} exceeds maximum {maximum} slices"
            ),
        }
    }
}

impl Error for BoundedViewError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Program(error) => Some(error),
            Self::CapacityOutOfRange { .. } => None,
        }
    }
}

impl From<DualViewError> for BoundedViewError {
    fn from(error: DualViewError) -> Self {
        Self::Program(error)
    }
}

/// Unweighted events for one capacity-bounded LRU trace.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BoundedViewCost {
    pub cache_capacity_slices: usize,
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
    pub cached_write_updates: u64,
    pub cache_evictions: u64,
    pub cache_invalidations: u64,
    pub cache_bypasses: u64,
    pub read_observations: u64,
    pub validated_operations: u64,
}

/// Canonical result and LRU accounting from one bounded lazy policy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedViewTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub policy: LazyViewPolicy,
    pub replacement_policy: ViewReplacementPolicy,
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub observations: Vec<StateViewObservation<DIMENSIONS>>,
    pub cost: BoundedViewCost,
    pub cache_consistency_checks: usize,
    pub occupancy_checks: usize,
    pub setup_conversion_excluded: bool,
    pub result_conversion_excluded: bool,
    pub verification_checks_excluded: bool,
}

/// Executes a prevalidated program with a capacity-bounded LRU secondary view.
///
/// # Errors
///
/// Returns an error before execution when capacity exceeds the number of
/// secondary slices or when the underlying view program is invalid. Internal
/// cache inconsistency is returned as a wrapped coherence error.
pub fn trace_bounded_view_program<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
    policy: LazyViewPolicy,
    cache_capacity_slices: usize,
) -> Result<BoundedViewTrace<ITEMS, DIMENSIONS>, BoundedViewError> {
    trace_bounded_view_program_with_replacement(
        input,
        operations,
        policy,
        cache_capacity_slices,
        ViewReplacementPolicy::Lru,
    )
}

/// Executes a prevalidated program with an explicit deterministic replacement policy.
///
/// # Errors
///
/// Returns an error before execution under the same conditions as
/// [`trace_bounded_view_program`].
pub fn trace_bounded_view_program_with_replacement<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
    policy: LazyViewPolicy,
    cache_capacity_slices: usize,
    replacement_policy: ViewReplacementPolicy,
) -> Result<BoundedViewTrace<ITEMS, DIMENSIONS>, BoundedViewError> {
    let maximum = match policy {
        LazyViewPolicy::RowPrimary => DIMENSIONS,
        LazyViewPolicy::PlanePrimary => ITEMS,
    };
    if cache_capacity_slices > maximum {
        return Err(BoundedViewError::CapacityOutOfRange {
            policy,
            capacity: cache_capacity_slices,
            maximum,
        });
    }
    validate_view_program::<ITEMS, DIMENSIONS>(operations)?;

    let canonical_bits = representation_bits::<ITEMS, DIMENSIONS>();
    let mut cost = BoundedViewCost {
        cache_capacity_slices,
        initial_representation_bits: canonical_bits,
        peak_representation_bits: canonical_bits,
        validated_operations: u64::try_from(operations.len()).unwrap_or(u64::MAX),
        ..BoundedViewCost::default()
    };

    let (state, observations) = match policy {
        LazyViewPolicy::RowPrimary => {
            let mut store =
                BoundedRowPrimary::from_state(input, cache_capacity_slices, replacement_policy);
            let mut observations = Vec::new();
            for (operation_index, operation) in operations.iter().copied().enumerate() {
                if let Some(observation) = store.execute_one(operation, operation_index, &mut cost)
                {
                    observations.push(observation);
                }
                update_peak(row_primary_bits::<ITEMS, DIMENSIONS>(&store), &mut cost);
                if !store.is_consistent() || store.occupancy() > cache_capacity_slices {
                    return Err(BoundedViewError::Program(
                        DualViewError::CoherenceViolation {
                            operation: operation_index,
                        },
                    ));
                }
            }
            cost.final_representation_bits = row_primary_bits(&store);
            (store.into_state(), observations)
        }
        LazyViewPolicy::PlanePrimary => {
            let mut store =
                BoundedPlanePrimary::from_state(input, cache_capacity_slices, replacement_policy);
            let mut observations = Vec::new();
            for (operation_index, operation) in operations.iter().copied().enumerate() {
                if let Some(observation) = store.execute_one(operation, operation_index, &mut cost)
                {
                    observations.push(observation);
                }
                update_peak(plane_primary_bits::<ITEMS, DIMENSIONS>(&store), &mut cost);
                if !store.is_consistent() || store.occupancy() > cache_capacity_slices {
                    return Err(BoundedViewError::Program(
                        DualViewError::CoherenceViolation {
                            operation: operation_index,
                        },
                    ));
                }
            }
            cost.final_representation_bits = plane_primary_bits(&store);
            (store.into_state(), observations)
        }
    };

    Ok(BoundedViewTrace {
        policy,
        replacement_policy,
        state,
        observations,
        cost,
        cache_consistency_checks: operations.len(),
        occupancy_checks: operations.len(),
        setup_conversion_excluded: true,
        result_conversion_excluded: true,
        verification_checks_excluded: true,
    })
}

#[derive(Clone, Copy)]
struct CacheSlice {
    value: u128,
    touched_at: usize,
}

struct BoundedRowPrimary<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [u128; ITEMS],
    cached_planes: [Option<CacheSlice>; DIMENSIONS],
    capacity: usize,
    replacement_policy: ViewReplacementPolicy,
}

impl<const ITEMS: usize, const DIMENSIONS: usize> BoundedRowPrimary<ITEMS, DIMENSIONS> {
    fn from_state(
        state: StateMatrix<ITEMS, DIMENSIONS>,
        capacity: usize,
        replacement_policy: ViewReplacementPolicy,
    ) -> Self {
        Self {
            rows: array::from_fn(|item| state.rows()[item].value()),
            cached_planes: [None; DIMENSIONS],
            capacity,
            replacement_policy,
        }
    }

    fn execute_one(
        &mut self,
        operation: StateViewOperation<DIMENSIONS>,
        operation_index: usize,
        cost: &mut BoundedViewCost,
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
                let item_mask = if let Some(mut cached) = self.cached_planes[dimension] {
                    cost.cache_hits += 1;
                    cost.plane_word_reads += 1;
                    if self.replacement_policy.refresh_on_access() {
                        cached.touched_at = operation_index;
                    }
                    self.cached_planes[dimension] = Some(cached);
                    cached.value
                } else {
                    cost.cache_misses += 1;
                    let plane = self.reconstruct_plane(dimension, cost);
                    if self.capacity == 0 {
                        cost.cache_bypasses += 1;
                    } else {
                        self.make_room(cost);
                        self.cached_planes[dimension] = Some(CacheSlice {
                            value: plane,
                            touched_at: operation_index,
                        });
                        cost.plane_word_writes += 1;
                        cost.cache_read_fills += 1;
                    }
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
                self.store_supplied_plane(dimension, item_mask, operation_index, cost);
                None
            }
        }
    }

    fn reconstruct_plane(&self, dimension: usize, cost: &mut BoundedViewCost) -> u128 {
        let mut plane = 0_u128;
        for item in 0..ITEMS {
            cost.row_reads += 1;
            cost.cell_bit_extractions += 1;
            plane |= ((self.rows[item] >> dimension) & 1) << item;
        }
        plane
    }

    fn store_supplied_plane(
        &mut self,
        dimension: usize,
        item_mask: u128,
        operation_index: usize,
        cost: &mut BoundedViewCost,
    ) {
        if self.capacity == 0 {
            cost.cache_bypasses += 1;
            return;
        }
        if self.cached_planes[dimension].is_some() {
            let touched_at = if self.replacement_policy.refresh_on_access() {
                operation_index
            } else {
                self.cached_planes[dimension]
                    .expect("cached plane was checked")
                    .touched_at
            };
            self.cached_planes[dimension] = Some(CacheSlice {
                value: item_mask,
                touched_at,
            });
            cost.plane_word_writes += 1;
            cost.cached_write_updates += 1;
            return;
        }
        self.make_room(cost);
        self.cached_planes[dimension] = Some(CacheSlice {
            value: item_mask,
            touched_at: operation_index,
        });
        cost.plane_word_writes += 1;
        cost.cache_write_allocations += 1;
    }

    fn make_room(&mut self, cost: &mut BoundedViewCost) {
        if self.occupancy() < self.capacity {
            return;
        }
        if let Some(index) = lru_index(&self.cached_planes) {
            self.cached_planes[index] = None;
            cost.cache_evictions += 1;
        }
    }

    fn occupancy(&self) -> usize {
        self.cached_planes.iter().flatten().count()
    }

    fn is_consistent(&self) -> bool {
        for dimension in 0..DIMENSIONS {
            if let Some(cached) = self.cached_planes[dimension] {
                for item in 0..ITEMS {
                    let row_bit = self.rows[item] & (1_u128 << dimension) != 0;
                    let plane_bit = cached.value & (1_u128 << item) != 0;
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

struct BoundedPlanePrimary<const ITEMS: usize, const DIMENSIONS: usize> {
    planes: [u128; DIMENSIONS],
    cached_rows: [Option<CacheSlice>; ITEMS],
    capacity: usize,
    replacement_policy: ViewReplacementPolicy,
}

impl<const ITEMS: usize, const DIMENSIONS: usize> BoundedPlanePrimary<ITEMS, DIMENSIONS> {
    fn from_state(
        state: StateMatrix<ITEMS, DIMENSIONS>,
        capacity: usize,
        replacement_policy: ViewReplacementPolicy,
    ) -> Self {
        Self {
            planes: state_to_planes(state),
            cached_rows: [None; ITEMS],
            capacity,
            replacement_policy,
        }
    }

    fn execute_one(
        &mut self,
        operation: StateViewOperation<DIMENSIONS>,
        operation_index: usize,
        cost: &mut BoundedViewCost,
    ) -> Option<StateViewObservation<DIMENSIONS>> {
        match operation {
            StateViewOperation::ReadRow { item } => {
                let packed = if let Some(mut cached) = self.cached_rows[item] {
                    cost.cache_hits += 1;
                    cost.row_reads += 1;
                    if self.replacement_policy.refresh_on_access() {
                        cached.touched_at = operation_index;
                    }
                    self.cached_rows[item] = Some(cached);
                    cached.value
                } else {
                    cost.cache_misses += 1;
                    let row = self.reconstruct_row(item, cost);
                    if self.capacity == 0 {
                        cost.cache_bypasses += 1;
                    } else {
                        self.make_room(cost);
                        self.cached_rows[item] = Some(CacheSlice {
                            value: row,
                            touched_at: operation_index,
                        });
                        cost.row_writes += 1;
                        cost.cache_read_fills += 1;
                    }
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
                self.store_supplied_row(item, value.value(), operation_index, cost);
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

    fn reconstruct_row(&self, item: usize, cost: &mut BoundedViewCost) -> u128 {
        let mut row = 0_u128;
        for dimension in 0..DIMENSIONS {
            cost.plane_word_reads += 1;
            cost.cell_bit_extractions += 1;
            row |= ((self.planes[dimension] >> item) & 1) << dimension;
        }
        row
    }

    fn store_supplied_row(
        &mut self,
        item: usize,
        value: u128,
        operation_index: usize,
        cost: &mut BoundedViewCost,
    ) {
        if self.capacity == 0 {
            cost.cache_bypasses += 1;
            return;
        }
        if self.cached_rows[item].is_some() {
            let touched_at = if self.replacement_policy.refresh_on_access() {
                operation_index
            } else {
                self.cached_rows[item]
                    .expect("cached row was checked")
                    .touched_at
            };
            self.cached_rows[item] = Some(CacheSlice { value, touched_at });
            cost.row_writes += 1;
            cost.cached_write_updates += 1;
            return;
        }
        self.make_room(cost);
        self.cached_rows[item] = Some(CacheSlice {
            value,
            touched_at: operation_index,
        });
        cost.row_writes += 1;
        cost.cache_write_allocations += 1;
    }

    fn make_room(&mut self, cost: &mut BoundedViewCost) {
        if self.occupancy() < self.capacity {
            return;
        }
        if let Some(index) = lru_index(&self.cached_rows) {
            self.cached_rows[index] = None;
            cost.cache_evictions += 1;
        }
    }

    fn occupancy(&self) -> usize {
        self.cached_rows.iter().flatten().count()
    }

    fn is_consistent(&self) -> bool {
        for item in 0..ITEMS {
            if let Some(cached) = self.cached_rows[item] {
                for dimension in 0..DIMENSIONS {
                    let row_bit = cached.value & (1_u128 << dimension) != 0;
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

fn lru_index<const SLICES: usize>(cache: &[Option<CacheSlice>; SLICES]) -> Option<usize> {
    cache
        .iter()
        .enumerate()
        .filter_map(|(index, slice)| slice.map(|entry| (entry.touched_at, index)))
        .min()
        .map(|(_, index)| index)
}

fn update_peak(current: u64, cost: &mut BoundedViewCost) {
    cost.peak_representation_bits = cost.peak_representation_bits.max(current);
}

fn row_primary_bits<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &BoundedRowPrimary<ITEMS, DIMENSIONS>,
) -> u64 {
    representation_bits::<ITEMS, DIMENSIONS>()
        .saturating_add(usize_as_u64(store.occupancy().saturating_mul(ITEMS)))
}

fn plane_primary_bits<const ITEMS: usize, const DIMENSIONS: usize>(
    store: &BoundedPlanePrimary<ITEMS, DIMENSIONS>,
) -> u64 {
    representation_bits::<ITEMS, DIMENSIONS>()
        .saturating_add(usize_as_u64(store.occupancy().saturating_mul(DIMENSIONS)))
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
