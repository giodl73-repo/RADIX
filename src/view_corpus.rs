//! Provenance-bearing state-view trace corpora and explicit Pareto analysis.

use crate::dual_view::validate_view_program;
use crate::{
    trace_dual_view_program, trace_view_program_bakeoff, BoundedViewCost, BoundedViewError,
    DualViewError, DualViewPolicy, LazyViewPolicy, StateMatrix, StateViewOperation,
    ViewReplacementPolicy,
};
use std::error::Error;
use std::fmt;

/// The only corpus schema admitted by this reference.
pub const VIEW_TRACE_CORPUS_SCHEMA_VERSION: u16 = 1;

/// Declared custody origin. This is not authentication or representativeness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewTraceOrigin {
    Synthetic,
    Captured,
    Transcribed,
}

/// One validated trace record with its canonical input and ordered program.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewTraceRecord<const ITEMS: usize, const DIMENSIONS: usize> {
    trace_id: String,
    origin: ViewTraceOrigin,
    source_locator: String,
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: Vec<StateViewOperation<DIMENSIONS>>,
}

impl<const ITEMS: usize, const DIMENSIONS: usize> ViewTraceRecord<ITEMS, DIMENSIONS> {
    /// Constructs a record only after metadata and the complete program pass.
    ///
    /// # Errors
    ///
    /// Rejects empty metadata/programs or any invalid operation before returning
    /// a record.
    pub fn new(
        trace_id: impl Into<String>,
        origin: ViewTraceOrigin,
        source_locator: impl Into<String>,
        input: StateMatrix<ITEMS, DIMENSIONS>,
        operations: Vec<StateViewOperation<DIMENSIONS>>,
    ) -> Result<Self, ViewCorpusError> {
        let trace_id = trace_id.into();
        if trace_id.trim().is_empty() {
            return Err(ViewCorpusError::EmptyTraceId);
        }
        let source_locator = source_locator.into();
        if source_locator.trim().is_empty() {
            return Err(ViewCorpusError::EmptySourceLocator);
        }
        if operations.is_empty() {
            return Err(ViewCorpusError::EmptyProgram);
        }
        validate_view_program::<ITEMS, DIMENSIONS>(&operations)?;
        Ok(Self {
            trace_id,
            origin,
            source_locator,
            input,
            operations,
        })
    }

    #[must_use]
    pub fn trace_id(&self) -> &str {
        &self.trace_id
    }

    #[must_use]
    pub const fn origin(&self) -> ViewTraceOrigin {
        self.origin
    }

    #[must_use]
    pub fn source_locator(&self) -> &str {
        &self.source_locator
    }

    #[must_use]
    pub const fn input(&self) -> StateMatrix<ITEMS, DIMENSIONS> {
        self.input
    }

    #[must_use]
    pub fn operations(&self) -> &[StateViewOperation<DIMENSIONS>] {
        &self.operations
    }
}

/// A validated schema-v1 collection of uniquely identified traces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewTraceCorpus<const ITEMS: usize, const DIMENSIONS: usize> {
    corpus_id: String,
    schema_version: u16,
    records: Vec<ViewTraceRecord<ITEMS, DIMENSIONS>>,
}

impl<const ITEMS: usize, const DIMENSIONS: usize> ViewTraceCorpus<ITEMS, DIMENSIONS> {
    /// Constructs a corpus after complete metadata and uniqueness validation.
    ///
    /// # Errors
    ///
    /// Rejects unsupported schema, empty corpus metadata, no records, or any
    /// duplicate trace ID.
    pub fn new(
        corpus_id: impl Into<String>,
        schema_version: u16,
        records: Vec<ViewTraceRecord<ITEMS, DIMENSIONS>>,
    ) -> Result<Self, ViewCorpusError> {
        let corpus_id = corpus_id.into();
        if corpus_id.trim().is_empty() {
            return Err(ViewCorpusError::EmptyCorpusId);
        }
        if schema_version != VIEW_TRACE_CORPUS_SCHEMA_VERSION {
            return Err(ViewCorpusError::UnsupportedSchema {
                received: schema_version,
                supported: VIEW_TRACE_CORPUS_SCHEMA_VERSION,
            });
        }
        if records.is_empty() {
            return Err(ViewCorpusError::EmptyCorpus);
        }
        for (index, record) in records.iter().enumerate() {
            if records[..index]
                .iter()
                .any(|prior| prior.trace_id == record.trace_id)
            {
                return Err(ViewCorpusError::DuplicateTraceId {
                    trace_id: record.trace_id.clone(),
                });
            }
        }
        Ok(Self {
            corpus_id,
            schema_version,
            records,
        })
    }

    #[must_use]
    pub fn corpus_id(&self) -> &str {
        &self.corpus_id
    }

    #[must_use]
    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    #[must_use]
    pub fn records(&self) -> &[ViewTraceRecord<ITEMS, DIMENSIONS>] {
        &self.records
    }
}

/// One selectable unweighted trace metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewCostMetric {
    InitialRepresentationBits,
    PeakRepresentationBits,
    FinalRepresentationBits,
    RowReads,
    RowWrites,
    PlaneWordReads,
    PlaneWordWrites,
    CellBitExtractions,
    CellBitInsertions,
    CacheHits,
    CacheMisses,
    CacheReadFills,
    CacheWriteAllocations,
    CachedWriteUpdates,
    CacheEvictions,
    CacheInvalidations,
    CacheBypasses,
}

/// Explicit direction for one objective metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptimizationDirection {
    Minimize,
    Maximize,
}

/// A metric plus its non-inferred optimization direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewObjective {
    pub metric: ViewCostMetric,
    pub direction: OptimizationDirection,
}

/// Stable identity of one orientation/replacement/capacity candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewPolicyKey {
    pub orientation: LazyViewPolicy,
    pub replacement_policy: ViewReplacementPolicy,
    pub capacity_slices: usize,
}

/// Exact aggregate vector for one candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewCorpusCandidateSummary {
    pub key: ViewPolicyKey,
    pub totals: Vec<u128>,
}

/// Conditional multiobjective result for one complete corpus.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewCorpusAnalysis {
    pub corpus_id: String,
    pub schema_version: u16,
    pub trace_count: usize,
    pub total_operations: u128,
    pub objectives: Vec<ViewObjective>,
    pub candidates: Vec<ViewCorpusCandidateSummary>,
    pub frontier: Vec<ViewPolicyKey>,
}

/// Corpus custody, objective, replay, semantic, or arithmetic failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ViewCorpusError {
    EmptyCorpusId,
    UnsupportedSchema {
        received: u16,
        supported: u16,
    },
    EmptyCorpus,
    EmptyTraceId,
    EmptySourceLocator,
    EmptyProgram,
    DuplicateTraceId {
        trace_id: String,
    },
    EmptyObjectives,
    DuplicateObjective {
        metric: ViewCostMetric,
    },
    Program(DualViewError),
    Trace(BoundedViewError),
    SemanticMismatch {
        trace_index: usize,
        candidate: usize,
    },
    ArithmeticOverflow {
        metric: ViewCostMetric,
    },
    OperationCountOverflow,
}

impl fmt::Display for ViewCorpusError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCorpusId => write!(formatter, "view corpus ID must be nonempty"),
            Self::UnsupportedSchema {
                received,
                supported,
            } => write!(
                formatter,
                "view corpus schema {received} is unsupported; expected {supported}"
            ),
            Self::EmptyCorpus => write!(formatter, "view corpus must contain at least one trace"),
            Self::EmptyTraceId => write!(formatter, "view trace ID must be nonempty"),
            Self::EmptySourceLocator => {
                write!(formatter, "view trace source locator must be nonempty")
            }
            Self::EmptyProgram => write!(formatter, "view trace program must be nonempty"),
            Self::DuplicateTraceId { trace_id } => {
                write!(formatter, "duplicate view trace ID {trace_id:?}")
            }
            Self::EmptyObjectives => write!(formatter, "Pareto objectives must be nonempty"),
            Self::DuplicateObjective { metric } => {
                write!(formatter, "duplicate Pareto objective metric {metric:?}")
            }
            Self::Program(error) => error.fmt(formatter),
            Self::Trace(error) => error.fmt(formatter),
            Self::SemanticMismatch {
                trace_index,
                candidate,
            } => write!(
                formatter,
                "candidate {candidate} diverged from eager semantics for trace {trace_index}"
            ),
            Self::ArithmeticOverflow { metric } => {
                write!(formatter, "aggregate metric {metric:?} overflowed u128")
            }
            Self::OperationCountOverflow => {
                write!(formatter, "aggregate operation count overflowed u128")
            }
        }
    }
}

impl Error for ViewCorpusError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Program(error) => Some(error),
            Self::Trace(error) => Some(error),
            _ => None,
        }
    }
}

impl From<DualViewError> for ViewCorpusError {
    fn from(error: DualViewError) -> Self {
        Self::Program(error)
    }
}

impl From<BoundedViewError> for ViewCorpusError {
    fn from(error: BoundedViewError) -> Self {
        Self::Trace(error)
    }
}

/// Replays a corpus and computes its conditional Pareto frontier.
///
/// # Errors
///
/// Rejects empty/duplicate objectives before replay and fails the complete
/// analysis on trace, semantic, or checked-arithmetic failure.
pub fn analyze_view_trace_corpus<const ITEMS: usize, const DIMENSIONS: usize>(
    corpus: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    objectives: &[ViewObjective],
) -> Result<ViewCorpusAnalysis, ViewCorpusError> {
    validate_objectives(objectives)?;
    let mut candidates: Vec<ViewCorpusCandidateSummary> = Vec::new();
    let mut total_operations = 0_u128;

    for (trace_index, record) in corpus.records.iter().enumerate() {
        let operation_count = u128::try_from(record.operations.len())
            .map_err(|_| ViewCorpusError::OperationCountOverflow)?;
        total_operations = total_operations
            .checked_add(operation_count)
            .ok_or(ViewCorpusError::OperationCountOverflow)?;
        let eager =
            trace_dual_view_program(record.input, &record.operations, DualViewPolicy::EagerDual)?;
        let replay = trace_view_program_bakeoff(record.input, &record.operations)?;
        if candidates.is_empty() {
            candidates = replay
                .iter()
                .map(|candidate| ViewCorpusCandidateSummary {
                    key: candidate_key(candidate),
                    totals: vec![0; objectives.len()],
                })
                .collect();
        }
        for (candidate_index, (candidate, summary)) in
            replay.iter().zip(candidates.iter_mut()).enumerate()
        {
            if candidate_key(candidate) != summary.key
                || candidate.trace.state != eager.state
                || candidate.trace.observations != eager.observations
            {
                return Err(ViewCorpusError::SemanticMismatch {
                    trace_index,
                    candidate: candidate_index,
                });
            }
            for (objective_index, objective) in objectives.iter().copied().enumerate() {
                summary.totals[objective_index] = summary.totals[objective_index]
                    .checked_add(u128::from(metric_value(
                        &candidate.trace.cost,
                        objective.metric,
                    )))
                    .ok_or(ViewCorpusError::ArithmeticOverflow {
                        metric: objective.metric,
                    })?;
            }
        }
    }

    let frontier = candidates
        .iter()
        .enumerate()
        .filter_map(|(candidate_index, candidate)| {
            let is_dominated = candidates.iter().enumerate().any(|(other_index, other)| {
                other_index != candidate_index
                    && dominates(&other.totals, &candidate.totals, objectives)
            });
            (!is_dominated).then_some(candidate.key)
        })
        .collect();

    Ok(ViewCorpusAnalysis {
        corpus_id: corpus.corpus_id.clone(),
        schema_version: corpus.schema_version,
        trace_count: corpus.records.len(),
        total_operations,
        objectives: objectives.to_vec(),
        candidates,
        frontier,
    })
}

fn candidate_key<const ITEMS: usize, const DIMENSIONS: usize>(
    candidate: &crate::ViewPolicyCandidate<ITEMS, DIMENSIONS>,
) -> ViewPolicyKey {
    ViewPolicyKey {
        orientation: candidate.orientation,
        replacement_policy: candidate.replacement_policy,
        capacity_slices: candidate.capacity_slices,
    }
}

fn validate_objectives(objectives: &[ViewObjective]) -> Result<(), ViewCorpusError> {
    if objectives.is_empty() {
        return Err(ViewCorpusError::EmptyObjectives);
    }
    for (index, objective) in objectives.iter().enumerate() {
        if objectives[..index]
            .iter()
            .any(|prior| prior.metric == objective.metric)
        {
            return Err(ViewCorpusError::DuplicateObjective {
                metric: objective.metric,
            });
        }
    }
    Ok(())
}

fn dominates(left: &[u128], right: &[u128], objectives: &[ViewObjective]) -> bool {
    let mut strictly_better = false;
    for ((left_value, right_value), objective) in
        left.iter().zip(right).zip(objectives.iter().copied())
    {
        let no_worse = match objective.direction {
            OptimizationDirection::Minimize => left_value <= right_value,
            OptimizationDirection::Maximize => left_value >= right_value,
        };
        if !no_worse {
            return false;
        }
        strictly_better |= left_value != right_value;
    }
    strictly_better
}

const fn metric_value(cost: &BoundedViewCost, metric: ViewCostMetric) -> u64 {
    match metric {
        ViewCostMetric::InitialRepresentationBits => cost.initial_representation_bits,
        ViewCostMetric::PeakRepresentationBits => cost.peak_representation_bits,
        ViewCostMetric::FinalRepresentationBits => cost.final_representation_bits,
        ViewCostMetric::RowReads => cost.row_reads,
        ViewCostMetric::RowWrites => cost.row_writes,
        ViewCostMetric::PlaneWordReads => cost.plane_word_reads,
        ViewCostMetric::PlaneWordWrites => cost.plane_word_writes,
        ViewCostMetric::CellBitExtractions => cost.cell_bit_extractions,
        ViewCostMetric::CellBitInsertions => cost.cell_bit_insertions,
        ViewCostMetric::CacheHits => cost.cache_hits,
        ViewCostMetric::CacheMisses => cost.cache_misses,
        ViewCostMetric::CacheReadFills => cost.cache_read_fills,
        ViewCostMetric::CacheWriteAllocations => cost.cache_write_allocations,
        ViewCostMetric::CachedWriteUpdates => cost.cached_write_updates,
        ViewCostMetric::CacheEvictions => cost.cache_evictions,
        ViewCostMetric::CacheInvalidations => cost.cache_invalidations,
        ViewCostMetric::CacheBypasses => cost.cache_bypasses,
    }
}
