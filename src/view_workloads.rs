//! Declared workload families for bounded secondary-view policy controls.

use crate::{
    trace_bounded_view_program_with_replacement, BoundedViewError, BoundedViewTrace, DimBit,
    LazyViewPolicy, StateMatrix, StateViewOperation, ViewReplacementPolicy,
};
use std::error::Error;
use std::fmt;

/// One deterministic cold-start row/plane access family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewWorkloadFamily {
    RowScan,
    PlaneScan,
    RowHotSet { size: usize },
    PlaneHotSet { size: usize },
    AlternatingViews,
    WriteInvalidation,
    PhaseShift,
}

/// Invalid workload shape/parameter or an unexpected bounded-trace failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewWorkloadError {
    ZeroCycles,
    EmptyItems,
    EmptyDimensions,
    HotSetOutOfRange {
        family: ViewWorkloadFamily,
        size: usize,
        maximum: usize,
    },
    Trace(BoundedViewError),
}

impl fmt::Display for ViewWorkloadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroCycles => write!(formatter, "view workload cycles must be positive"),
            Self::EmptyItems => write!(formatter, "view workloads require at least one item"),
            Self::EmptyDimensions => {
                write!(formatter, "view workloads require at least one dimension")
            }
            Self::HotSetOutOfRange {
                family,
                size,
                maximum,
            } => write!(
                formatter,
                "{family:?} hot-set size {size} is outside 1..={maximum}"
            ),
            Self::Trace(error) => error.fmt(formatter),
        }
    }
}

impl Error for ViewWorkloadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Trace(error) => Some(error),
            _ => None,
        }
    }
}

impl From<BoundedViewError> for ViewWorkloadError {
    fn from(error: BoundedViewError) -> Self {
        Self::Trace(error)
    }
}

/// One unweighted orientation/capacity/replacement candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewPolicyCandidate<const ITEMS: usize, const DIMENSIONS: usize> {
    pub orientation: LazyViewPolicy,
    pub replacement_policy: ViewReplacementPolicy,
    pub capacity_slices: usize,
    pub trace: BoundedViewTrace<ITEMS, DIMENSIONS>,
}

/// Complete candidate matrix for one declared workload program.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewWorkloadBakeoff<const ITEMS: usize, const DIMENSIONS: usize> {
    pub family: ViewWorkloadFamily,
    pub cycles: usize,
    pub operations: Vec<StateViewOperation<DIMENSIONS>>,
    pub candidates: Vec<ViewPolicyCandidate<ITEMS, DIMENSIONS>>,
}

/// Generates an exact cold-start workload program after validating all inputs.
///
/// # Errors
///
/// Returns an error without a partial program when cycles, shape, or hot-set
/// size is invalid.
pub fn generate_view_workload<const ITEMS: usize, const DIMENSIONS: usize>(
    family: ViewWorkloadFamily,
    cycles: usize,
) -> Result<Vec<StateViewOperation<DIMENSIONS>>, ViewWorkloadError> {
    validate_workload::<ITEMS, DIMENSIONS>(family, cycles)?;
    let mut operations = Vec::new();
    for cycle in 0..cycles {
        match family {
            ViewWorkloadFamily::RowScan => append_row_scan::<ITEMS, DIMENSIONS>(&mut operations),
            ViewWorkloadFamily::PlaneScan => {
                append_plane_scan::<DIMENSIONS>(&mut operations);
            }
            ViewWorkloadFamily::RowHotSet { size } => {
                for item in 0..size {
                    operations.push(StateViewOperation::ReadRow { item });
                }
                operations.push(StateViewOperation::ReadRow { item: 0 });
            }
            ViewWorkloadFamily::PlaneHotSet { size } => {
                for dimension in 0..size {
                    operations.push(StateViewOperation::ReadPlane { dimension });
                }
                operations.push(StateViewOperation::ReadPlane { dimension: 0 });
            }
            ViewWorkloadFamily::AlternatingViews => {
                operations.push(StateViewOperation::ReadRow {
                    item: cycle % ITEMS,
                });
                operations.push(StateViewOperation::ReadPlane {
                    dimension: cycle % DIMENSIONS,
                });
            }
            ViewWorkloadFamily::WriteInvalidation => {
                let dimension = cycle % DIMENSIONS;
                operations.push(StateViewOperation::ReadPlane { dimension });
                let packed = if cycle % 2 == 0 {
                    dimension_mask::<DIMENSIONS>()
                } else {
                    0
                };
                operations.push(StateViewOperation::ReplaceRow {
                    item: cycle % ITEMS,
                    value: DimBit::from_validated_value(packed),
                });
                operations.push(StateViewOperation::ReadPlane { dimension });
            }
            ViewWorkloadFamily::PhaseShift => {
                append_row_scan::<ITEMS, DIMENSIONS>(&mut operations);
                append_plane_scan::<DIMENSIONS>(&mut operations);
            }
        }
    }
    Ok(operations)
}

/// Runs both orientations, both replacement policies, and every legal capacity.
///
/// The result intentionally supplies no weighted score or selected winner.
///
/// # Errors
///
/// Returns an error before emitting a bakeoff if workload generation fails, or
/// if an internally generated candidate cannot be traced.
pub fn trace_view_workload_bakeoff<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    family: ViewWorkloadFamily,
    cycles: usize,
) -> Result<ViewWorkloadBakeoff<ITEMS, DIMENSIONS>, ViewWorkloadError> {
    let operations = generate_view_workload::<ITEMS, DIMENSIONS>(family, cycles)?;
    let candidates = trace_view_program_bakeoff(input, &operations)?;
    Ok(ViewWorkloadBakeoff {
        family,
        cycles,
        operations,
        candidates,
    })
}

/// Runs an arbitrary row/plane program over the complete policy matrix.
///
/// # Errors
///
/// Returns an error without candidates when the program is invalid or a
/// bounded trace cannot be completed.
pub fn trace_view_program_bakeoff<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
) -> Result<Vec<ViewPolicyCandidate<ITEMS, DIMENSIONS>>, BoundedViewError> {
    let mut candidates = Vec::new();
    for orientation in LazyViewPolicy::ALL {
        let maximum = match orientation {
            LazyViewPolicy::RowPrimary => DIMENSIONS,
            LazyViewPolicy::PlanePrimary => ITEMS,
        };
        for replacement_policy in ViewReplacementPolicy::ALL {
            for capacity_slices in 0..=maximum {
                let trace = trace_bounded_view_program_with_replacement(
                    input,
                    operations,
                    orientation,
                    capacity_slices,
                    replacement_policy,
                )?;
                candidates.push(ViewPolicyCandidate {
                    orientation,
                    replacement_policy,
                    capacity_slices,
                    trace,
                });
            }
        }
    }
    Ok(candidates)
}

fn validate_workload<const ITEMS: usize, const DIMENSIONS: usize>(
    family: ViewWorkloadFamily,
    cycles: usize,
) -> Result<(), ViewWorkloadError> {
    if cycles == 0 {
        return Err(ViewWorkloadError::ZeroCycles);
    }
    if ITEMS == 0 {
        return Err(ViewWorkloadError::EmptyItems);
    }
    if DIMENSIONS == 0 {
        return Err(ViewWorkloadError::EmptyDimensions);
    }
    let hot_set = match family {
        ViewWorkloadFamily::RowHotSet { size } => Some((size, ITEMS)),
        ViewWorkloadFamily::PlaneHotSet { size } => Some((size, DIMENSIONS)),
        _ => None,
    };
    if let Some((size, maximum)) = hot_set {
        if size == 0 || size > maximum {
            return Err(ViewWorkloadError::HotSetOutOfRange {
                family,
                size,
                maximum,
            });
        }
    }
    Ok(())
}

fn append_row_scan<const ITEMS: usize, const DIMENSIONS: usize>(
    operations: &mut Vec<StateViewOperation<DIMENSIONS>>,
) {
    for item in 0..ITEMS {
        operations.push(StateViewOperation::ReadRow { item });
    }
}

fn append_plane_scan<const DIMENSIONS: usize>(
    operations: &mut Vec<StateViewOperation<DIMENSIONS>>,
) {
    for dimension in 0..DIMENSIONS {
        operations.push(StateViewOperation::ReadPlane { dimension });
    }
}

const fn dimension_mask<const DIMENSIONS: usize>() -> u128 {
    if DIMENSIONS == u128::BITS as usize {
        u128::MAX
    } else {
        (1_u128 << DIMENSIONS) - 1
    }
}
