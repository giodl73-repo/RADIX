//! Multidimensional Boolean state across a collection of items.

use crate::{DimBit, MAX_DIMENSIONS};
use std::array;
use std::error::Error;
use std::fmt;
use std::ops::AddAssign;

/// State for `ITEMS` items, each carrying `DIMENSIONS` Boolean dimensions.
///
/// Rows are items and columns are named state dimensions. The rectangular
/// shape does not imply arithmetic matrix multiplication.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StateMatrix<const ITEMS: usize, const DIMENSIONS: usize> {
    rows: [DimBit<DIMENSIONS>; ITEMS],
}

/// A validated guarded transition over one item's state dimensions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateTransition<const DIMENSIONS: usize> {
    must_be_one: DimBit<DIMENSIONS>,
    must_be_zero: DimBit<DIMENSIONS>,
    set: DimBit<DIMENSIONS>,
    clear: DimBit<DIMENSIONS>,
    toggle: DimBit<DIMENSIONS>,
}

/// A deterministic, inspectable constraint on one item's admitted states.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateConstraint<const DIMENSIONS: usize> {
    /// Every validated `DimBit<DIMENSIONS>` state is admitted.
    AllowAll,
    /// Admitted states must contain and omit the respective masks.
    RequiredMasks {
        must_be_one: DimBit<DIMENSIONS>,
        must_be_zero: DimBit<DIMENSIONS>,
    },
    /// Only the listed states are admitted.
    AllowedStates(Vec<DimBit<DIMENSIONS>>),
}

/// The semantic outcome of applying a transition to one item.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateTransitionOutcome<const DIMENSIONS: usize> {
    /// The guard and constraint passed, so the candidate replaced the row.
    Applied {
        before: DimBit<DIMENSIONS>,
        after: DimBit<DIMENSIONS>,
    },
    /// The input row did not satisfy the transition guard.
    GuardMismatch { observed: DimBit<DIMENSIONS> },
    /// The guard passed, but the candidate violated a workload constraint.
    ConstraintViolation {
        before: DimBit<DIMENSIONS>,
        candidate: DimBit<DIMENSIONS>,
    },
    /// A bulk transition did not select this item.
    NotSelected { observed: DimBit<DIMENSIONS> },
}

/// Unweighted logical accounting for state-matrix operations.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StateMatrixCost {
    pub row_reads: u64,
    pub row_writes: u64,
    pub plane_reads: u64,
    pub plane_writes: u64,
    pub guard_checks: u64,
    pub constraint_checks: u64,
    pub mask_operations: u64,
    pub relation_edges_examined: u64,
    pub snapshot_bits: u64,
    pub schedule_steps: u64,
}

impl AddAssign for StateMatrixCost {
    fn add_assign(&mut self, rhs: Self) {
        self.row_reads += rhs.row_reads;
        self.row_writes += rhs.row_writes;
        self.plane_reads += rhs.plane_reads;
        self.plane_writes += rhs.plane_writes;
        self.guard_checks += rhs.guard_checks;
        self.constraint_checks += rhs.constraint_checks;
        self.mask_operations += rhs.mask_operations;
        self.relation_edges_examined += rhs.relation_edges_examined;
        self.snapshot_bits += rhs.snapshot_bits;
        self.schedule_steps += rhs.schedule_steps;
    }
}

/// One local transition and its unweighted trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateTransitionTrace<const DIMENSIONS: usize> {
    pub outcome: StateTransitionOutcome<DIMENSIONS>,
    pub cost: StateMatrixCost,
}

/// One synchronous selected transition round.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateRoundTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub outcomes: [StateTransitionOutcome<DIMENSIONS>; ITEMS],
    pub cost: StateMatrixCost,
}

/// Directed relation between items, indexed `[source][destination]`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ItemRelation<const ITEMS: usize> {
    edges: [[bool; ITEMS]; ITEMS],
}

/// One relation-propagation operation and its unweighted trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatePropagationTrace<const ITEMS: usize, const DIMENSIONS: usize> {
    pub state: StateMatrix<ITEMS, DIMENSIONS>,
    pub cost: StateMatrixCost,
}

impl<const DIMENSIONS: usize> StateTransition<DIMENSIONS> {
    /// Constructs a rule whose guards are consistent and effects are disjoint.
    ///
    /// # Errors
    ///
    /// Returns an error for an unsupported dimension, contradictory guards, or
    /// overlapping set, clear, and toggle masks.
    pub fn new(
        must_be_one: DimBit<DIMENSIONS>,
        must_be_zero: DimBit<DIMENSIONS>,
        set: DimBit<DIMENSIONS>,
        clear: DimBit<DIMENSIONS>,
        toggle: DimBit<DIMENSIONS>,
    ) -> Result<Self, StateMatrixError> {
        validate_dimensions::<DIMENSIONS>()?;
        if (must_be_one & must_be_zero).value() != 0 {
            return Err(StateMatrixError::ContradictoryGuards);
        }
        if (set & clear).value() != 0
            || (set & toggle).value() != 0
            || (clear & toggle).value() != 0
        {
            return Err(StateMatrixError::OverlappingEffects);
        }
        Ok(Self {
            must_be_one,
            must_be_zero,
            set,
            clear,
            toggle,
        })
    }

    fn evaluate(
        self,
        before: DimBit<DIMENSIONS>,
        constraint: &StateConstraint<DIMENSIONS>,
    ) -> StateTransitionTrace<DIMENSIONS> {
        let mut cost = StateMatrixCost {
            row_reads: 1,
            guard_checks: 1,
            mask_operations: 2,
            ..StateMatrixCost::default()
        };
        let has_required_ones = (before & self.must_be_one) == self.must_be_one;
        let has_required_zeros = (before & self.must_be_zero).value() == 0;
        if !has_required_ones || !has_required_zeros {
            return StateTransitionTrace {
                outcome: StateTransitionOutcome::GuardMismatch { observed: before },
                cost,
            };
        }

        let candidate = ((before & !self.clear) | self.set) ^ self.toggle;
        cost.mask_operations += 4;
        cost.constraint_checks = 1;
        if !constraint.allows(candidate) {
            return StateTransitionTrace {
                outcome: StateTransitionOutcome::ConstraintViolation { before, candidate },
                cost,
            };
        }

        cost.row_writes = 1;
        StateTransitionTrace {
            outcome: StateTransitionOutcome::Applied {
                before,
                after: candidate,
            },
            cost,
        }
    }
}

impl<const DIMENSIONS: usize> StateConstraint<DIMENSIONS> {
    /// Constructs a constraint that admits every state.
    #[must_use]
    pub const fn allow_all() -> Self {
        Self::AllowAll
    }

    /// Constructs a mask constraint.
    ///
    /// # Errors
    ///
    /// Returns an error when one dimension is required both one and zero.
    pub fn required_masks(
        must_be_one: DimBit<DIMENSIONS>,
        must_be_zero: DimBit<DIMENSIONS>,
    ) -> Result<Self, StateMatrixError> {
        validate_dimensions::<DIMENSIONS>()?;
        if (must_be_one & must_be_zero).value() != 0 {
            return Err(StateMatrixError::ContradictoryConstraint);
        }
        Ok(Self::RequiredMasks {
            must_be_one,
            must_be_zero,
        })
    }

    /// Constructs a canonical allow-list constraint.
    #[must_use]
    pub fn allowed_states(mut states: Vec<DimBit<DIMENSIONS>>) -> Self {
        states.sort_unstable();
        states.dedup();
        Self::AllowedStates(states)
    }

    /// Reports whether `state` is admitted.
    #[must_use]
    pub fn allows(&self, state: DimBit<DIMENSIONS>) -> bool {
        match self {
            Self::AllowAll => true,
            Self::RequiredMasks {
                must_be_one,
                must_be_zero,
            } => (state & *must_be_one) == *must_be_one && (state & *must_be_zero).value() == 0,
            Self::AllowedStates(states) => states.binary_search(&state).is_ok(),
        }
    }
}

impl<const ITEMS: usize, const DIMENSIONS: usize> StateMatrix<ITEMS, DIMENSIONS> {
    /// Constructs a state matrix from item rows.
    ///
    /// # Errors
    ///
    /// Returns an error when either axis is unsupported.
    pub fn new(rows: [DimBit<DIMENSIONS>; ITEMS]) -> Result<Self, StateMatrixError> {
        validate_shape::<ITEMS, DIMENSIONS>()?;
        Ok(Self { rows })
    }

    /// Constructs a state matrix from `[item][dimension]` Booleans.
    ///
    /// # Errors
    ///
    /// Returns an error when either axis is unsupported.
    pub fn from_scalar_table(
        states: [[bool; DIMENSIONS]; ITEMS],
    ) -> Result<Self, StateMatrixError> {
        validate_shape::<ITEMS, DIMENSIONS>()?;
        Ok(Self {
            rows: array::from_fn(|item| {
                let packed = states[item]
                    .into_iter()
                    .enumerate()
                    .fold(0_u128, |value, (dimension, enabled)| {
                        value | (u128::from(enabled) << dimension)
                    });
                DimBit::from_validated_value(packed)
            }),
        })
    }

    /// Constructs a state matrix from `[dimension][item]` Boolean planes.
    ///
    /// # Errors
    ///
    /// Returns an error when either axis is unsupported.
    pub fn from_planes(planes: [[bool; ITEMS]; DIMENSIONS]) -> Result<Self, StateMatrixError> {
        validate_shape::<ITEMS, DIMENSIONS>()?;
        Self::from_scalar_table(array::from_fn(|item| {
            array::from_fn(|dimension| planes[dimension][item])
        }))
    }

    /// Returns the exact information capacity `ITEMS * DIMENSIONS` in bits.
    #[must_use]
    pub const fn capacity_bits(&self) -> usize {
        ITEMS * DIMENSIONS
    }

    /// Returns all item rows.
    #[must_use]
    pub const fn rows(&self) -> &[DimBit<DIMENSIONS>; ITEMS] {
        &self.rows
    }

    /// Returns one item row.
    ///
    /// # Errors
    ///
    /// Returns an error when `item` is outside the item axis.
    pub fn row(&self, item: usize) -> Result<DimBit<DIMENSIONS>, StateMatrixError> {
        self.rows
            .get(item)
            .copied()
            .ok_or(StateMatrixError::ItemOutOfRange { item, items: ITEMS })
    }

    /// Returns a copy with one item row replaced.
    ///
    /// # Errors
    ///
    /// Returns an error when `item` is outside the item axis.
    pub fn with_row(
        self,
        item: usize,
        state: DimBit<DIMENSIONS>,
    ) -> Result<Self, StateMatrixError> {
        if item >= ITEMS {
            return Err(StateMatrixError::ItemOutOfRange { item, items: ITEMS });
        }
        let mut result = self;
        result.rows[item] = state;
        Ok(result)
    }

    /// Returns `[item][dimension]` scalar Boolean storage.
    #[must_use]
    pub fn scalar_table(&self) -> [[bool; DIMENSIONS]; ITEMS] {
        array::from_fn(|item| self.rows[item].coordinates())
    }

    /// Returns `[dimension][item]` Boolean planes.
    #[must_use]
    pub fn planes(&self) -> [[bool; ITEMS]; DIMENSIONS] {
        array::from_fn(|dimension| {
            array::from_fn(|item| self.rows[item].value() & (1_u128 << dimension) != 0)
        })
    }

    /// Projects one state dimension across every item.
    ///
    /// # Errors
    ///
    /// Returns an error when `dimension` is outside the state-dimension axis.
    pub fn plane(&self, dimension: usize) -> Result<[bool; ITEMS], StateMatrixError> {
        validate_dimension::<DIMENSIONS>(dimension)?;
        Ok(array::from_fn(|item| {
            self.rows[item].value() & (1_u128 << dimension) != 0
        }))
    }

    /// Reduces one dimension plane to `any`, `all`, and population count.
    ///
    /// # Errors
    ///
    /// Returns an error when `dimension` is outside the state-dimension axis.
    pub fn summarize_plane(&self, dimension: usize) -> Result<StatePlaneSummary, StateMatrixError> {
        let plane = self.plane(dimension)?;
        let population = plane.iter().filter(|state| **state).count();
        Ok(StatePlaneSummary {
            any: population != 0,
            all: population == ITEMS,
            population,
        })
    }

    /// Applies one guarded, constrained transition to one item in place.
    ///
    /// Failed guards and constraints leave the matrix unchanged.
    ///
    /// # Errors
    ///
    /// Returns an error when `item` is outside the item axis.
    pub fn transition(
        &mut self,
        item: usize,
        rule: StateTransition<DIMENSIONS>,
        constraint: &StateConstraint<DIMENSIONS>,
    ) -> Result<StateTransitionTrace<DIMENSIONS>, StateMatrixError> {
        let before = self.row(item)?;
        let trace = rule.evaluate(before, constraint);
        if let StateTransitionOutcome::Applied { after, .. } = trace.outcome {
            self.rows[item] = after;
        }
        Ok(trace)
    }

    /// Applies one rule to selected rows using immutable-snapshot semantics.
    #[must_use]
    pub fn transition_snapshot(
        &self,
        selected: [bool; ITEMS],
        rule: StateTransition<DIMENSIONS>,
        constraints: &[StateConstraint<DIMENSIONS>; ITEMS],
    ) -> StateRoundTrace<ITEMS, DIMENSIONS> {
        let mut state = *self;
        let mut cost = StateMatrixCost {
            snapshot_bits: capacity_as_u64::<ITEMS, DIMENSIONS>(),
            ..StateMatrixCost::default()
        };
        let outcomes = array::from_fn(|item| {
            let before = self.rows[item];
            if !selected[item] {
                return StateTransitionOutcome::NotSelected { observed: before };
            }
            let trace = rule.evaluate(before, &constraints[item]);
            cost += trace.cost;
            if let StateTransitionOutcome::Applied { after, .. } = trace.outcome {
                state.rows[item] = after;
            }
            trace.outcome
        });
        StateRoundTrace {
            state,
            outcomes,
            cost,
        }
    }

    /// Propagates one source plane through a relation into a destination plane
    /// using one immutable source snapshot.
    ///
    /// # Errors
    ///
    /// Returns an error when either dimension is outside the state axis.
    pub fn propagate_snapshot(
        &self,
        relation: &ItemRelation<ITEMS>,
        source_dimension: usize,
        destination_dimension: usize,
    ) -> Result<StatePropagationTrace<ITEMS, DIMENSIONS>, StateMatrixError> {
        validate_dimension::<DIMENSIONS>(source_dimension)?;
        validate_dimension::<DIMENSIONS>(destination_dimension)?;
        let source = self.plane(source_dimension)?;
        let (destination, examined) = relation.existential_image(source);
        let mut state = *self;
        for (item, value) in destination.into_iter().enumerate() {
            state.rows[item] = with_coordinate(state.rows[item], destination_dimension, value);
        }
        Ok(StatePropagationTrace {
            state,
            cost: StateMatrixCost {
                row_writes: usize_as_u64(ITEMS),
                plane_reads: 1,
                plane_writes: 1,
                relation_edges_examined: examined,
                snapshot_bits: capacity_as_u64::<ITEMS, DIMENSIONS>(),
                schedule_steps: usize_as_u64(ITEMS),
                ..StateMatrixCost::default()
            },
        })
    }

    /// Propagates while updating destinations in an explicit item order.
    ///
    /// Later steps observe earlier writes when source and destination are the
    /// same dimension. This method validates the complete schedule before
    /// changing any state.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid dimensions or an order that is not a
    /// permutation of every item.
    pub fn propagate_in_place(
        &mut self,
        relation: &ItemRelation<ITEMS>,
        source_dimension: usize,
        destination_dimension: usize,
        order: [usize; ITEMS],
    ) -> Result<StateMatrixCost, StateMatrixError> {
        validate_dimension::<DIMENSIONS>(source_dimension)?;
        validate_dimension::<DIMENSIONS>(destination_dimension)?;
        validate_schedule(order)?;

        let mut cost = StateMatrixCost::default();
        for destination in order {
            let mut value = false;
            for source in 0..ITEMS {
                cost.relation_edges_examined += 1;
                if relation.edges[source][destination] {
                    cost.row_reads += 1;
                    value |= self.rows[source].value() & (1_u128 << source_dimension) != 0;
                }
            }
            self.rows[destination] =
                with_coordinate(self.rows[destination], destination_dimension, value);
            cost.row_writes += 1;
            cost.schedule_steps += 1;
        }
        Ok(cost)
    }
}

impl<const ITEMS: usize> ItemRelation<ITEMS> {
    /// Constructs a directed relation indexed `[source][destination]`.
    ///
    /// # Errors
    ///
    /// Returns an error when the item axis is empty.
    pub const fn new(edges: [[bool; ITEMS]; ITEMS]) -> Result<Self, StateMatrixError> {
        if ITEMS == 0 {
            Err(StateMatrixError::UnsupportedItems { items: ITEMS })
        } else {
            Ok(Self { edges })
        }
    }

    /// Returns the relation table indexed `[source][destination]`.
    #[must_use]
    pub const fn edges(&self) -> &[[bool; ITEMS]; ITEMS] {
        &self.edges
    }

    /// Computes existential Boolean-semiring propagation through the relation.
    #[must_use]
    pub fn existential_image(&self, source_plane: [bool; ITEMS]) -> ([bool; ITEMS], u64) {
        let mut examined = 0_u64;
        let image = array::from_fn(|destination| {
            let mut value = false;
            for (source, source_value) in source_plane.iter().copied().enumerate() {
                examined += 1;
                value |= source_value && self.edges[source][destination];
            }
            value
        });
        (image, examined)
    }
}

/// Reduction of one Boolean state plane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatePlaneSummary {
    pub any: bool,
    pub all: bool,
    pub population: usize,
}

/// Invalid state-matrix shape, transition rule, address, or schedule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateMatrixError {
    UnsupportedItems { items: usize },
    UnsupportedDimensions { dimensions: usize, maximum: usize },
    CapacityOverflow { items: usize, dimensions: usize },
    ItemOutOfRange { item: usize, items: usize },
    DimensionOutOfRange { dimension: usize, dimensions: usize },
    ContradictoryGuards,
    ContradictoryConstraint,
    OverlappingEffects,
    DuplicateScheduleItem { item: usize },
}

impl fmt::Display for StateMatrixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedItems { items } => {
                write!(
                    formatter,
                    "StateMatrix item count must be positive; received {items}"
                )
            }
            Self::UnsupportedDimensions {
                dimensions,
                maximum,
            } => write!(
                formatter,
                "StateMatrix dimensions must be in 1..={maximum}; received {dimensions}"
            ),
            Self::CapacityOverflow { items, dimensions } => write!(
                formatter,
                "StateMatrix capacity {items} * {dimensions} does not fit in usize"
            ),
            Self::ItemOutOfRange { item, items } => {
                write!(formatter, "item {item} is outside 0..{items}")
            }
            Self::DimensionOutOfRange {
                dimension,
                dimensions,
            } => write!(
                formatter,
                "state dimension {dimension} is outside 0..{dimensions}"
            ),
            Self::ContradictoryGuards => {
                write!(
                    formatter,
                    "a state dimension cannot be required both one and zero"
                )
            }
            Self::ContradictoryConstraint => write!(
                formatter,
                "a constraint cannot require one state dimension both one and zero"
            ),
            Self::OverlappingEffects => write!(
                formatter,
                "set, clear, and toggle effect masks must be pairwise disjoint"
            ),
            Self::DuplicateScheduleItem { item } => {
                write!(formatter, "schedule contains item {item} more than once")
            }
        }
    }
}

impl Error for StateMatrixError {}

fn validate_shape<const ITEMS: usize, const DIMENSIONS: usize>() -> Result<(), StateMatrixError> {
    if ITEMS == 0 {
        return Err(StateMatrixError::UnsupportedItems { items: ITEMS });
    }
    validate_dimensions::<DIMENSIONS>()?;
    ITEMS
        .checked_mul(DIMENSIONS)
        .ok_or(StateMatrixError::CapacityOverflow {
            items: ITEMS,
            dimensions: DIMENSIONS,
        })?;
    Ok(())
}

fn validate_dimensions<const DIMENSIONS: usize>() -> Result<(), StateMatrixError> {
    if DIMENSIONS == 0 || DIMENSIONS > MAX_DIMENSIONS {
        Err(StateMatrixError::UnsupportedDimensions {
            dimensions: DIMENSIONS,
            maximum: MAX_DIMENSIONS,
        })
    } else {
        Ok(())
    }
}

fn validate_dimension<const DIMENSIONS: usize>(dimension: usize) -> Result<(), StateMatrixError> {
    validate_dimensions::<DIMENSIONS>()?;
    if dimension >= DIMENSIONS {
        Err(StateMatrixError::DimensionOutOfRange {
            dimension,
            dimensions: DIMENSIONS,
        })
    } else {
        Ok(())
    }
}

fn validate_schedule<const ITEMS: usize>(order: [usize; ITEMS]) -> Result<(), StateMatrixError> {
    let mut seen = [false; ITEMS];
    for item in order {
        if item >= ITEMS {
            return Err(StateMatrixError::ItemOutOfRange { item, items: ITEMS });
        }
        if seen[item] {
            return Err(StateMatrixError::DuplicateScheduleItem { item });
        }
        seen[item] = true;
    }
    Ok(())
}

fn with_coordinate<const DIMENSIONS: usize>(
    state: DimBit<DIMENSIONS>,
    dimension: usize,
    value: bool,
) -> DimBit<DIMENSIONS> {
    let bit = 1_u128 << dimension;
    let packed = if value {
        state.value() | bit
    } else {
        state.value() & !bit
    };
    DimBit::from_validated_value(packed)
}

fn usize_as_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

fn capacity_as_u64<const ITEMS: usize, const DIMENSIONS: usize>() -> u64 {
    usize_as_u64(ITEMS.saturating_mul(DIMENSIONS))
}
