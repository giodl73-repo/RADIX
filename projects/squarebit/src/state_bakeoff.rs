//! Independent storage-lowering kernels for multidimensional state.

use crate::{DimBit, ItemRelation, StateMatrix};
use std::array;
use std::error::Error;
use std::fmt;

/// State storage organization selected for one bakeoff trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateLowering {
    PackedRows,
    BitPlanes,
    ScalarCells,
    SparsePlanes,
}

impl StateLowering {
    /// Every lowering admitted by the first bakeoff.
    pub const ALL: [Self; 4] = [
        Self::PackedRows,
        Self::BitPlanes,
        Self::ScalarCells,
        Self::SparsePlanes,
    ];
}

/// Unweighted representation-level events inside one measured kernel.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StateLoweringCost {
    pub row_reads: u64,
    pub row_writes: u64,
    pub plane_word_reads: u64,
    pub plane_word_writes: u64,
    pub scalar_cell_reads: u64,
    pub scalar_cell_writes: u64,
    pub sparse_membership_checks: u64,
    pub sparse_insertions: u64,
    pub sparse_removals: u64,
    pub mask_operations: u64,
    pub scalar_predicates: u64,
    pub relation_edges_examined: u64,
    pub snapshot_bits: u64,
}

/// Canonical output and accounting from one independently lowered kernel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateBakeoffTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub lowering: StateLowering,
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub advanced_items: usize,
    pub cost: StateLoweringCost,
    pub setup_conversion_excluded: bool,
    pub result_conversion_excluded: bool,
}

/// Invalid state-bakeoff input or unsupported lowering bound.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateBakeoffError {
    BitPlaneItemLimit { items: usize, maximum: usize },
    FrontierNotVisited { item: usize },
}

impl fmt::Display for StateBakeoffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::BitPlaneItemLimit { items, maximum } => write!(
                formatter,
                "bit-plane lowering supports at most {maximum} items; received {items}"
            ),
            Self::FrontierNotVisited { item } => {
                write!(formatter, "graph item {item} is frontier but not visited")
            }
        }
    }
}

impl Error for StateBakeoffError {}

/// Traces one synchronous graph frontier/visited/blocked round.
///
/// Dimensions are `frontier`, `visited`, and `blocked` in that order. Every
/// lowering examines the complete dense relation.
///
/// # Errors
///
/// Returns an error when frontier is not a subset of visited or when the
/// bit-plane lowering is asked to represent more than 128 items.
pub fn trace_graph_state_round<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
    lowering: StateLowering,
) -> Result<StateBakeoffTrace<ITEMS, 3>, StateBakeoffError> {
    validate_graph_input(&input)?;
    match lowering {
        StateLowering::PackedRows => Ok(graph_packed_rows(input, relation)),
        StateLowering::BitPlanes => {
            validate_plane_items::<ITEMS>()?;
            Ok(graph_bit_planes(input, relation))
        }
        StateLowering::ScalarCells => Ok(graph_scalar_cells(input, relation)),
        StateLowering::SparsePlanes => Ok(graph_sparse_planes(input, relation)),
    }
}

/// Traces one selected workflow claim operation.
///
/// Dimensions are `present`, `claimed`, `complete`, and `failed` in that
/// order. Eligible items set `claimed`; every other bit is preserved.
///
/// # Errors
///
/// Returns an error when the bit-plane lowering is asked to represent more
/// than 128 items.
pub fn trace_workflow_claim<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
    lowering: StateLowering,
) -> Result<StateBakeoffTrace<ITEMS, 4>, StateBakeoffError> {
    match lowering {
        StateLowering::PackedRows => Ok(workflow_packed_rows(input, selected)),
        StateLowering::BitPlanes => {
            validate_plane_items::<ITEMS>()?;
            Ok(workflow_bit_planes(input, selected))
        }
        StateLowering::ScalarCells => Ok(workflow_scalar_cells(input, selected)),
        StateLowering::SparsePlanes => Ok(workflow_sparse_planes(input, selected)),
    }
}

#[derive(Clone, Copy)]
struct PackedRows<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [u128; ITEMS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> PackedRows<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            rows: array::from_fn(|item| state.rows()[item].value()),
        }
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        StateMatrix::new(array::from_fn(|item| {
            DimBit::new(self.rows[item]).expect("packed row came from validated state")
        }))
        .expect("source StateMatrix had a valid shape")
    }
}

#[derive(Clone, Copy)]
struct BitPlanes<const ITEMS: usize, const DIMENSIONS: usize> {
    planes: [u128; DIMENSIONS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> BitPlanes<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            planes: array::from_fn(|dimension| {
                (0..ITEMS).fold(0_u128, |plane, item| {
                    plane
                        | (u128::from(state.rows()[item].value() & (1_u128 << dimension) != 0)
                            << item)
                })
            }),
        }
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        StateMatrix::new(array::from_fn(|item| {
            let packed = (0..DIMENSIONS).fold(0_u128, |row, dimension| {
                row | (((self.planes[dimension] >> item) & 1) << dimension)
            });
            DimBit::new(packed).expect("bit planes contain only declared dimensions")
        }))
        .expect("source StateMatrix had a valid shape")
    }
}

#[derive(Clone, Copy)]
struct ScalarCells<const ITEMS: usize, const DIMENSIONS: usize> {
    cells: [[bool; DIMENSIONS]; ITEMS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> ScalarCells<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            cells: state.scalar_table(),
        }
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        StateMatrix::from_scalar_table(self.cells).expect("source StateMatrix had a valid shape")
    }
}

#[derive(Clone)]
struct SparsePlanes<const ITEMS: usize, const DIMENSIONS: usize> {
    active: [Vec<usize>; DIMENSIONS],
}

impl<const ITEMS: usize, const DIMENSIONS: usize> SparsePlanes<ITEMS, DIMENSIONS> {
    fn from_state(state: StateMatrix<ITEMS, DIMENSIONS>) -> Self {
        Self {
            active: array::from_fn(|dimension| {
                (0..ITEMS)
                    .filter(|item| state.rows()[*item].value() & (1_u128 << dimension) != 0)
                    .collect()
            }),
        }
    }

    fn contains(&self, dimension: usize, item: usize) -> bool {
        self.active[dimension].binary_search(&item).is_ok()
    }

    fn set(&mut self, dimension: usize, item: usize, value: bool) -> SparseMutation {
        match self.active[dimension].binary_search(&item) {
            Ok(index) if !value => {
                self.active[dimension].remove(index);
                SparseMutation::Removed
            }
            Err(index) if value => {
                self.active[dimension].insert(index, item);
                SparseMutation::Inserted
            }
            _ => SparseMutation::Unchanged,
        }
    }

    fn into_state(self) -> StateMatrix<ITEMS, DIMENSIONS> {
        let mut cells = [[false; DIMENSIONS]; ITEMS];
        for (dimension, items) in self.active.into_iter().enumerate() {
            for item in items {
                cells[item][dimension] = true;
            }
        }
        StateMatrix::from_scalar_table(cells).expect("source StateMatrix had a valid shape")
    }
}

#[derive(Clone, Copy)]
enum SparseMutation {
    Inserted,
    Removed,
    Unchanged,
}

fn graph_packed_rows<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
) -> StateBakeoffTrace<ITEMS, 3> {
    let mut state = PackedRows::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 3>();
    let frontier = array::from_fn(|item| {
        cost.row_reads += 1;
        state.rows[item] & 1 != 0
    });
    let reached = dense_reached(frontier, relation, &mut cost);
    let mut advanced = 0;
    for (item, reached_item) in reached.into_iter().enumerate() {
        cost.row_reads += 1;
        cost.scalar_predicates += 2;
        let row = state.rows[item];
        let visited = row & 0b010 != 0;
        let blocked = row & 0b100 != 0;
        let candidate = reached_item && !visited && !blocked;
        advanced += usize::from(candidate);
        state.rows[item] =
            set_packed_bit(set_packed_bit(row, 0, candidate), 1, visited || candidate);
        cost.row_writes += 1;
    }
    trace(
        StateLowering::PackedRows,
        state.into_state(),
        advanced,
        cost,
    )
}

fn graph_bit_planes<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
) -> StateBakeoffTrace<ITEMS, 3> {
    let mut state = BitPlanes::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 3>();
    cost.plane_word_reads = 3;
    let frontier = array::from_fn(|item| state.planes[0] & (1_u128 << item) != 0);
    let reached_array = dense_reached(frontier, relation, &mut cost);
    let reached = bools_to_word(reached_array);
    let next_frontier = reached & !state.planes[1] & !state.planes[2];
    let next_visited = state.planes[1] | next_frontier;
    cost.mask_operations = 5;
    state.planes[0] = next_frontier;
    state.planes[1] = next_visited;
    cost.plane_word_writes = 2;
    trace(
        StateLowering::BitPlanes,
        state.into_state(),
        next_frontier.count_ones() as usize,
        cost,
    )
}

fn graph_scalar_cells<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
) -> StateBakeoffTrace<ITEMS, 3> {
    let mut state = ScalarCells::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 3>();
    let frontier = array::from_fn(|item| {
        cost.scalar_cell_reads += 1;
        state.cells[item][0]
    });
    let reached = dense_reached(frontier, relation, &mut cost);
    let mut advanced = 0;
    for (item, reached_item) in reached.into_iter().enumerate() {
        cost.scalar_cell_reads += 2;
        cost.scalar_predicates += 2;
        let visited = state.cells[item][1];
        let blocked = state.cells[item][2];
        let candidate = reached_item && !visited && !blocked;
        advanced += usize::from(candidate);
        state.cells[item][0] = candidate;
        state.cells[item][1] |= candidate;
        cost.scalar_cell_writes += 2;
    }
    trace(
        StateLowering::ScalarCells,
        state.into_state(),
        advanced,
        cost,
    )
}

fn graph_sparse_planes<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
) -> StateBakeoffTrace<ITEMS, 3> {
    let mut state = SparsePlanes::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 3>();
    let frontier = array::from_fn(|item| {
        cost.sparse_membership_checks += 1;
        state.contains(0, item)
    });
    let reached = dense_reached(frontier, relation, &mut cost);
    let mut advanced = 0;
    for (item, reached_item) in reached.into_iter().enumerate() {
        cost.sparse_membership_checks += 2;
        cost.scalar_predicates += 2;
        let visited = state.contains(1, item);
        let blocked = state.contains(2, item);
        let candidate = reached_item && !visited && !blocked;
        advanced += usize::from(candidate);
        account_sparse_mutation(state.set(0, item, candidate), &mut cost);
        account_sparse_mutation(state.set(1, item, visited || candidate), &mut cost);
    }
    trace(
        StateLowering::SparsePlanes,
        state.into_state(),
        advanced,
        cost,
    )
}

fn workflow_packed_rows<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
) -> StateBakeoffTrace<ITEMS, 4> {
    let mut state = PackedRows::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 4>();
    let mut advanced = 0;
    for (item, is_selected) in selected.into_iter().enumerate() {
        cost.scalar_predicates += 1;
        if !is_selected {
            continue;
        }
        cost.row_reads += 1;
        cost.mask_operations += 2;
        let row = state.rows[item];
        let present = row & 0b0001 != 0;
        let unavailable = row & 0b1110 != 0;
        let eligible = present && !unavailable;
        if eligible {
            state.rows[item] = row | 0b0010;
            cost.mask_operations += 1;
            cost.row_writes += 1;
            advanced += 1;
        }
    }
    trace(
        StateLowering::PackedRows,
        state.into_state(),
        advanced,
        cost,
    )
}

fn workflow_bit_planes<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
) -> StateBakeoffTrace<ITEMS, 4> {
    let mut state = BitPlanes::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 4>();
    let selected = bools_to_word(selected);
    cost.plane_word_reads = 4;
    let ineligible = state.planes[1] | state.planes[2] | state.planes[3];
    let eligible = (selected & state.planes[0]) & !ineligible;
    state.planes[1] |= eligible;
    cost.mask_operations = 6;
    cost.plane_word_writes = 1;
    trace(
        StateLowering::BitPlanes,
        state.into_state(),
        eligible.count_ones() as usize,
        cost,
    )
}

fn workflow_scalar_cells<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
) -> StateBakeoffTrace<ITEMS, 4> {
    let mut state = ScalarCells::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 4>();
    let mut advanced = 0;
    for (item, is_selected) in selected.into_iter().enumerate() {
        cost.scalar_predicates += 1;
        if !is_selected {
            continue;
        }
        cost.scalar_cell_reads += 4;
        cost.scalar_predicates += 3;
        let present = state.cells[item][0];
        let claimed = state.cells[item][1];
        let complete = state.cells[item][2];
        let failed = state.cells[item][3];
        let eligible = present && !claimed && !complete && !failed;
        if eligible {
            state.cells[item][1] = true;
            cost.scalar_cell_writes += 1;
            advanced += 1;
        }
    }
    trace(
        StateLowering::ScalarCells,
        state.into_state(),
        advanced,
        cost,
    )
}

fn workflow_sparse_planes<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
) -> StateBakeoffTrace<ITEMS, 4> {
    let mut state = SparsePlanes::from_state(input);
    let mut cost = snapshot_cost::<ITEMS, 4>();
    let mut advanced = 0;
    for (item, is_selected) in selected.into_iter().enumerate() {
        cost.scalar_predicates += 1;
        if !is_selected {
            continue;
        }
        cost.sparse_membership_checks += 4;
        cost.scalar_predicates += 3;
        let present = state.contains(0, item);
        let claimed = state.contains(1, item);
        let complete = state.contains(2, item);
        let failed = state.contains(3, item);
        let eligible = present && !claimed && !complete && !failed;
        if eligible {
            account_sparse_mutation(state.set(1, item, true), &mut cost);
            advanced += 1;
        }
    }
    trace(
        StateLowering::SparsePlanes,
        state.into_state(),
        advanced,
        cost,
    )
}

fn validate_graph_input<const ITEMS: usize>(
    input: &StateMatrix<ITEMS, 3>,
) -> Result<(), StateBakeoffError> {
    for (item, row) in input.rows().iter().copied().enumerate() {
        if row.value() & 0b001 != 0 && row.value() & 0b010 == 0 {
            return Err(StateBakeoffError::FrontierNotVisited { item });
        }
    }
    Ok(())
}

fn validate_plane_items<const ITEMS: usize>() -> Result<(), StateBakeoffError> {
    if ITEMS > u128::BITS as usize {
        Err(StateBakeoffError::BitPlaneItemLimit {
            items: ITEMS,
            maximum: u128::BITS as usize,
        })
    } else {
        Ok(())
    }
}

fn dense_reached<const ITEMS: usize>(
    frontier: [bool; ITEMS],
    relation: &ItemRelation<ITEMS>,
    cost: &mut StateLoweringCost,
) -> [bool; ITEMS] {
    array::from_fn(|destination| {
        let mut reached = false;
        for (source, source_active) in frontier.iter().copied().enumerate() {
            cost.relation_edges_examined += 1;
            cost.scalar_predicates += 1;
            let edge = relation.edges()[source][destination];
            reached |= source_active && edge;
        }
        reached
    })
}

fn set_packed_bit(row: u128, dimension: usize, value: bool) -> u128 {
    let bit = 1_u128 << dimension;
    if value {
        row | bit
    } else {
        row & !bit
    }
}

fn bools_to_word<const ITEMS: usize>(values: [bool; ITEMS]) -> u128 {
    values
        .into_iter()
        .enumerate()
        .fold(0_u128, |word, (item, value)| {
            word | (u128::from(value) << item)
        })
}

fn account_sparse_mutation(mutation: SparseMutation, cost: &mut StateLoweringCost) {
    match mutation {
        SparseMutation::Inserted => cost.sparse_insertions += 1,
        SparseMutation::Removed => cost.sparse_removals += 1,
        SparseMutation::Unchanged => {}
    }
}

fn snapshot_cost<const ITEMS: usize, const DIMENSIONS: usize>() -> StateLoweringCost {
    StateLoweringCost {
        snapshot_bits: u64::try_from(ITEMS.saturating_mul(DIMENSIONS)).unwrap_or(u64::MAX),
        ..StateLoweringCost::default()
    }
}

fn trace<const ITEMS: usize, const DIMENSIONS: usize>(
    lowering: StateLowering,
    state: StateMatrix<ITEMS, DIMENSIONS>,
    advanced_items: usize,
    cost: StateLoweringCost,
) -> StateBakeoffTrace<ITEMS, DIMENSIONS> {
    StateBakeoffTrace {
        lowering,
        state,
        advanced_items,
        cost,
        setup_conversion_excluded: true,
        result_conversion_excluded: true,
    }
}
