use half::bf16;
use safetensors::{tensor::Dtype, SafeTensors};
use sha2::{Digest, Sha256};
use squarebit::{
    fit_optimal_additive_levels_instrumented, fit_optimal_additive_levels_oracle,
    stratified_ordinals, AdditiveFitFace, AdditiveFitInstrumentation, OptimalAdditiveFit,
};
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MODEL_ID: &str = "HuggingFaceTB/SmolLM2-135M";
const REVISION: &str = "93efa2f097d58c2a74874c7e644dbc9b0cee75a2";
const EXPECTED_SHA256: &str = "80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1";
const LAYERS: [usize; 3] = [0, 15, 29];
const PROJECTIONS: [&str; 4] = [
    "self_attn.q_proj.weight",
    "self_attn.o_proj.weight",
    "mlp.gate_proj.weight",
    "mlp.down_proj.weight",
];
const GROUP_SIZES: [usize; 2] = [32, 64];
const REQUESTED_GROUPS: usize = 256;
const EXPECTED_FROZEN_GROUPS: usize = 6_144;
const K5_GROUP_COUNTS: [u64; 2] = [3_317_760, 1_658_880];
const SPEEDUP_GATE: f64 = 20.0;
const PROJECTED_SECONDS_GATE: f64 = 30.0 * 60.0;

#[derive(Clone)]
struct BenchmarkGroup {
    group_size: usize,
    values: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SourceMode {
    FrozenK4,
    DeterministicSynthetic,
}

impl SourceMode {
    const fn label(self) -> &'static str {
        match self {
            Self::FrozenK4 => "frozen-k4",
            Self::DeterministicSynthetic => "deterministic-synthetic",
        }
    }
}

#[derive(Default)]
struct TimingSummary {
    latencies_ns: Vec<u64>,
    total: Duration,
}

impl TimingSummary {
    fn push(&mut self, latency: Duration) -> Result<(), io::Error> {
        self.total = self
            .total
            .checked_add(latency)
            .ok_or_else(|| invalid_data("benchmark duration overflow"))?;
        self.latencies_ns.push(
            u64::try_from(latency.as_nanos())
                .map_err(|_| invalid_data("group latency exceeds u64 nanoseconds"))?,
        );
        Ok(())
    }

    fn groups_per_second(&self) -> Result<f64, io::Error> {
        if self.latencies_ns.is_empty() || self.total.is_zero() {
            return Err(invalid_data(
                "benchmark timing contains no positive duration",
            ));
        }
        Ok(count_f64(self.latencies_ns.len())? / self.total.as_secs_f64())
    }

    fn percentile_ns(&self, percentile: usize) -> Result<u64, io::Error> {
        if self.latencies_ns.is_empty() {
            return Err(invalid_data("benchmark timing contains no groups"));
        }
        let mut sorted = self.latencies_ns.clone();
        sorted.sort_unstable();
        Ok(sorted[nearest_rank_index(sorted.len(), percentile)?])
    }

    fn maximum_ns(&self) -> Result<u64, io::Error> {
        self.latencies_ns
            .iter()
            .copied()
            .max()
            .ok_or_else(|| invalid_data("benchmark timing contains no groups"))
    }

    fn mean_seconds(&self) -> Result<f64, io::Error> {
        Ok(self.total.as_secs_f64() / count_f64(self.latencies_ns.len())?)
    }
}

#[derive(Clone, Copy, Default)]
struct FaceCounterTotals {
    arrangement_cells: u64,
    candidates_solved: u64,
    candidates_pruned: u64,
}

#[derive(Default)]
struct InstrumentationSummary {
    group_count: usize,
    unique_sum: u64,
    unique_min: usize,
    unique_max: usize,
    peak_temporary_bytes: usize,
    faces: [FaceCounterTotals; 4],
}

impl InstrumentationSummary {
    fn add(&mut self, instrumentation: &AdditiveFitInstrumentation) -> Result<(), io::Error> {
        let unique_count = instrumentation.faces[0].unique_value_count;
        self.unique_min = if self.group_count == 0 {
            unique_count
        } else {
            self.unique_min.min(unique_count)
        };
        self.unique_max = self.unique_max.max(unique_count);
        self.unique_sum = self
            .unique_sum
            .checked_add(
                u64::try_from(unique_count)
                    .map_err(|_| invalid_data("unique-value counter overflow"))?,
            )
            .ok_or_else(|| invalid_data("unique-value counter overflow"))?;
        self.group_count = self
            .group_count
            .checked_add(1)
            .ok_or_else(|| invalid_data("instrumented group count overflow"))?;
        self.peak_temporary_bytes = self
            .peak_temporary_bytes
            .max(instrumentation.peak_temporary_bytes);
        for (target, source) in self.faces.iter_mut().zip(instrumentation.faces) {
            target.arrangement_cells = target
                .arrangement_cells
                .checked_add(source.arrangement_cells)
                .ok_or_else(|| invalid_data("arrangement-cell counter overflow"))?;
            target.candidates_solved = target
                .candidates_solved
                .checked_add(source.candidates_solved)
                .ok_or_else(|| invalid_data("solved-candidate counter overflow"))?;
            target.candidates_pruned = target
                .candidates_pruned
                .checked_add(source.candidates_pruned)
                .ok_or_else(|| invalid_data("pruned-candidate counter overflow"))?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct SolverBenchmark {
    aggregate: TimingSummary,
    by_size: [TimingSummary; 2],
    instrumentation_by_size: [InstrumentationSummary; 2],
}

fn main() -> Result<(), Box<dyn Error>> {
    if cfg!(debug_assertions) {
        return Err(invalid_input(
            "llm_additive_scaling_report must be run with cargo run --release",
        )
        .into());
    }
    let (mode, input, output) = parse_arguments()?;
    let (groups, digest) = match mode {
        SourceMode::FrozenK4 => {
            let input = input.ok_or_else(|| invalid_input("missing frozen K4 input"))?;
            load_frozen_groups(&input)?
        }
        SourceMode::DeterministicSynthetic => (synthetic_groups()?, "not-applicable".to_owned()),
    };
    if groups.len() != EXPECTED_FROZEN_GROUPS {
        return Err(invalid_data(format!(
            "benchmark requires {EXPECTED_FROZEN_GROUPS} groups; got {}",
            groups.len()
        ))
        .into());
    }

    let equivalence_count = warmup_and_verify(&groups)?;
    let oracle = benchmark_oracle(&groups)?;
    let scalable = benchmark_scalable(&groups)?;
    let report = serialize_report(mode, &digest, equivalence_count, &oracle, &scalable)?;
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, report)?;
    println!("{}", output.display());
    Ok(())
}

fn parse_arguments() -> Result<(SourceMode, Option<PathBuf>, PathBuf), io::Error> {
    let arguments = std::env::args_os().skip(1).collect::<Vec<_>>();
    match arguments.as_slice() {
        [flag, output] if flag == "--synthetic" => Ok((
            SourceMode::DeterministicSynthetic,
            None,
            PathBuf::from(output),
        )),
        [input, output] => Ok((
            SourceMode::FrozenK4,
            Some(PathBuf::from(input)),
            PathBuf::from(output),
        )),
        _ => Err(invalid_input(
            "usage: llm_additive_scaling_report INPUT.safetensors OUTPUT.txt\n\
             or: llm_additive_scaling_report --synthetic OUTPUT.txt",
        )),
    }
}

fn load_frozen_groups(path: &Path) -> Result<(Vec<BenchmarkGroup>, String), Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if digest != EXPECTED_SHA256 {
        return Err(invalid_data(format!(
            "model digest mismatch: expected {EXPECTED_SHA256}, got {digest}"
        ))
        .into());
    }
    let tensors = SafeTensors::deserialize(&bytes)?;
    let mut groups = Vec::with_capacity(EXPECTED_FROZEN_GROUPS);
    for layer in LAYERS {
        for projection in PROJECTIONS {
            let name = format!("model.layers.{layer}.{projection}");
            let tensor = tensors.tensor(&name)?;
            if tensor.dtype() != Dtype::BF16 || tensor.shape().len() != 2 {
                return Err(invalid_data(format!("tensor {name} must be one BF16 matrix")).into());
            }
            let shape = tensor.shape();
            let values = decode_bf16(tensor.data())?;
            for group_size in GROUP_SIZES {
                append_stratified_groups(&mut groups, &values, shape[0], shape[1], group_size)?;
            }
        }
    }
    Ok((groups, digest))
}

fn append_stratified_groups(
    groups: &mut Vec<BenchmarkGroup>,
    values: &[f64],
    rows: usize,
    columns: usize,
    group_size: usize,
) -> Result<(), Box<dyn Error>> {
    if !columns.is_multiple_of(group_size) {
        return Err(invalid_data("group size does not divide tensor row").into());
    }
    let expected = rows
        .checked_mul(columns)
        .ok_or_else(|| invalid_data("tensor element count overflow"))?;
    if values.len() != expected {
        return Err(invalid_data("tensor data length disagrees with shape").into());
    }
    let groups_per_row = columns / group_size;
    let total_groups = rows
        .checked_mul(groups_per_row)
        .ok_or_else(|| invalid_data("tensor group count overflow"))?;
    for ordinal in stratified_ordinals(total_groups, REQUESTED_GROUPS)? {
        let row = ordinal / groups_per_row;
        let within_row = ordinal % groups_per_row;
        let start = row
            .checked_mul(columns)
            .and_then(|offset| offset.checked_add(within_row * group_size))
            .ok_or_else(|| invalid_data("group offset overflow"))?;
        groups.push(BenchmarkGroup {
            group_size,
            values: values[start..start + group_size].to_vec(),
        });
    }
    Ok(())
}

fn synthetic_groups() -> Result<Vec<BenchmarkGroup>, io::Error> {
    let palette = [-32.0, -3.0, -0.5, 0.0, 1.0, 5.0, 47.0];
    let mut state = 0x5eed_0600_5a17_cafe_u64;
    let mut groups = Vec::with_capacity(EXPECTED_FROZEN_GROUPS);
    for group_size in GROUP_SIZES {
        for _ in 0..EXPECTED_FROZEN_GROUPS / 2 {
            let mut values = Vec::with_capacity(group_size);
            for _ in 0..group_size {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let index = usize::try_from(state >> 32)
                    .map_err(|_| invalid_data("synthetic index conversion overflow"))?
                    % palette.len();
                values.push(palette[index]);
            }
            groups.push(BenchmarkGroup { group_size, values });
        }
    }
    Ok(groups)
}

fn warmup_and_verify(groups: &[BenchmarkGroup]) -> Result<usize, Box<dyn Error>> {
    let mut count = 0_usize;
    for group in groups {
        let oracle = fit_optimal_additive_levels_oracle(&group.values)?;
        let (scalable, _) = fit_optimal_additive_levels_instrumented(&group.values)?;
        assert_equivalent(&scalable, &oracle)?;
        black_box((&oracle, &scalable));
        count = count
            .checked_add(1)
            .ok_or_else(|| invalid_data("equivalence counter overflow"))?;
    }
    Ok(count)
}

fn benchmark_oracle(groups: &[BenchmarkGroup]) -> Result<SolverBenchmark, Box<dyn Error>> {
    let mut benchmark = SolverBenchmark::default();
    for group in groups {
        let start = Instant::now();
        let fit = fit_optimal_additive_levels_oracle(&group.values)?;
        let elapsed = start.elapsed();
        black_box(fit);
        benchmark.aggregate.push(elapsed)?;
        benchmark.by_size[size_index(group.group_size)?].push(elapsed)?;
    }
    Ok(benchmark)
}

fn benchmark_scalable(groups: &[BenchmarkGroup]) -> Result<SolverBenchmark, Box<dyn Error>> {
    let mut benchmark = SolverBenchmark::default();
    for group in groups {
        let start = Instant::now();
        let (fit, instrumentation) = fit_optimal_additive_levels_instrumented(&group.values)?;
        let elapsed = start.elapsed();
        black_box(fit);
        benchmark.aggregate.push(elapsed)?;
        let index = size_index(group.group_size)?;
        benchmark.by_size[index].push(elapsed)?;
        benchmark.instrumentation_by_size[index].add(&instrumentation)?;
    }
    Ok(benchmark)
}

#[allow(clippy::too_many_lines)]
fn serialize_report(
    mode: SourceMode,
    digest: &str,
    equivalence_count: usize,
    oracle: &SolverBenchmark,
    scalable: &SolverBenchmark,
) -> Result<String, Box<dyn Error>> {
    let speedup = oracle.aggregate.total.as_secs_f64() / scalable.aggregate.total.as_secs_f64();
    let projected_k5_seconds = GROUP_SIZES
        .into_iter()
        .enumerate()
        .map(|(index, _)| {
            Ok::<f64, io::Error>(
                scalable.by_size[index].mean_seconds()?
                    * f64::from(
                        u32::try_from(K5_GROUP_COUNTS[index])
                            .map_err(|_| invalid_data("K5 group count exceeds u32"))?,
                    ),
            )
        })
        .sum::<Result<f64, io::Error>>()?;
    let exact_gate = equivalence_count == EXPECTED_FROZEN_GROUPS;
    let speedup_pass = speedup >= SPEEDUP_GATE;
    let projection_pass = projected_k5_seconds <= PROJECTED_SECONDS_GATE;
    let admitted = mode == SourceMode::FrozenK4 && exact_gate && speedup_pass && projection_pass;

    let mut report = String::new();
    writeln!(report, "schema=squarebit-llm-additive-scaling-v1")?;
    writeln!(report, "tool_version={}", env!("CARGO_PKG_VERSION"))?;
    writeln!(report, "source_mode={}", mode.label())?;
    writeln!(report, "model_id={MODEL_ID}")?;
    writeln!(report, "revision={REVISION}")?;
    writeln!(report, "sha256={digest}")?;
    writeln!(report, "host_os={}", std::env::consts::OS)?;
    writeln!(report, "host_arch={}", std::env::consts::ARCH)?;
    writeln!(
        report,
        "host_processor={}",
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".to_owned())
    )?;
    writeln!(
        report,
        "host_available_parallelism={}",
        std::thread::available_parallelism()?.get()
    )?;
    writeln!(report, "benchmark_threads=1")?;
    writeln!(report, "warmup_passes=1")?;
    writeln!(
        report,
        "group_count={}",
        oracle.aggregate.latencies_ns.len()
    )?;
    writeln!(report, "equivalence_groups={equivalence_count}")?;
    writeln!(report, "oracle_fallback_groups=0")?;
    write_timing(&mut report, "oracle", &oracle.aggregate)?;
    write_timing(&mut report, "scalable", &scalable.aggregate)?;
    writeln!(report, "oracle_over_scalable_speedup={speedup:.12e}")?;
    writeln!(
        report,
        "projected_k5_single_thread_seconds={projected_k5_seconds:.12e}"
    )?;
    writeln!(
        report,
        "projected_k5_single_thread_minutes={:.12e}",
        projected_k5_seconds / 60.0
    )?;

    for (index, group_size) in GROUP_SIZES.into_iter().enumerate() {
        writeln!(report, "[group_size={group_size}]")?;
        write_timing(&mut report, "oracle", &oracle.by_size[index])?;
        write_timing(&mut report, "scalable", &scalable.by_size[index])?;
        let counters = &scalable.instrumentation_by_size[index];
        writeln!(report, "unique_count_min={}", counters.unique_min)?;
        writeln!(
            report,
            "unique_count_mean={:.12e}",
            f64::from(
                u32::try_from(counters.unique_sum)
                    .map_err(|_| invalid_data("unique-value sum exceeds u32"))?,
            ) / count_f64(counters.group_count)?
        )?;
        writeln!(report, "unique_count_max={}", counters.unique_max)?;
        writeln!(
            report,
            "peak_temporary_bytes_upper_bound={}",
            counters.peak_temporary_bytes
        )?;
        for face in [
            AdditiveFitFace::Interior,
            AdditiveFitFace::MiddleCoincident,
            AdditiveFitFace::PairedCoincident,
            AdditiveFitFace::AllCoincident,
        ] {
            let totals = counters.faces[face_index(face)];
            let label = face_label(face);
            writeln!(
                report,
                "{label}_arrangement_cells={}",
                totals.arrangement_cells
            )?;
            writeln!(
                report,
                "{label}_candidates_solved={}",
                totals.candidates_solved
            )?;
            writeln!(
                report,
                "{label}_candidates_pruned={}",
                totals.candidates_pruned
            )?;
        }
    }

    writeln!(report, "[gates]")?;
    writeln!(report, "exact_equivalence_pass={exact_gate}")?;
    writeln!(report, "speedup_gate={SPEEDUP_GATE:.1}")?;
    writeln!(report, "speedup_pass={speedup_pass}")?;
    writeln!(
        report,
        "projected_k5_seconds_gate={PROJECTED_SECONDS_GATE:.1}"
    )?;
    writeln!(report, "projected_k5_time_pass={projection_pass}")?;
    writeln!(
        report,
        "admission={}",
        if admitted { "admitted" } else { "held" }
    )?;
    writeln!(
        report,
        "admission_reason={}",
        admission_reason(mode, exact_gate, speedup_pass, projection_pass)
    )?;
    Ok(report)
}

fn write_timing(
    report: &mut String,
    label: &str,
    timing: &TimingSummary,
) -> Result<(), Box<dyn Error>> {
    writeln!(
        report,
        "{label}_groups_per_second={:.12e}",
        timing.groups_per_second()?
    )?;
    writeln!(
        report,
        "{label}_median_latency_ns={}",
        timing.percentile_ns(50)?
    )?;
    writeln!(
        report,
        "{label}_p95_latency_ns={}",
        timing.percentile_ns(95)?
    )?;
    writeln!(report, "{label}_max_latency_ns={}", timing.maximum_ns()?)?;
    Ok(())
}

fn assert_equivalent(
    scalable: &OptimalAdditiveFit,
    oracle: &OptimalAdditiveFit,
) -> Result<(), io::Error> {
    if scalable.face != oracle.face
        || scalable.boundaries != oracle.boundaries
        || scalable.counts != oracle.counts
    {
        return Err(invalid_data(format!(
            "oracle identity disagreement: scalable={scalable:?}; oracle={oracle:?}"
        )));
    }
    let span = (scalable.levels[3] - scalable.levels[0])
        .abs()
        .max((oracle.levels[3] - oracle.levels[0]).abs())
        .max(f64::MIN_POSITIVE);
    for (left, right) in scalable.levels.into_iter().zip(oracle.levels) {
        let tolerance = f64::EPSILON * 4096.0 * span;
        if (left - right).abs() > tolerance {
            return Err(invalid_data("oracle level disagreement"));
        }
    }
    let count = f64::from(
        u32::try_from(scalable.counts.iter().sum::<usize>())
            .map_err(|_| invalid_data("equivalence count exceeds u32"))?,
    );
    let tolerance = f64::EPSILON
        * 4096.0
        * scalable
            .squared_error
            .abs()
            .max(oracle.squared_error.abs())
            .max(span * span * count)
            .max(f64::MIN_POSITIVE);
    if (scalable.squared_error - oracle.squared_error).abs() > tolerance
        || (scalable.reassigned_squared_error - oracle.reassigned_squared_error).abs() > tolerance
    {
        return Err(invalid_data("oracle SSE disagreement"));
    }
    Ok(())
}

fn decode_bf16(data: &[u8]) -> Result<Vec<f64>, io::Error> {
    if !data.len().is_multiple_of(2) {
        return Err(invalid_data("BF16 tensor has an odd byte length"));
    }
    let mut values = Vec::with_capacity(data.len() / 2);
    for bytes in data.chunks_exact(2) {
        let value = f64::from(bf16::from_bits(u16::from_le_bytes([bytes[0], bytes[1]])).to_f32());
        if !value.is_finite() {
            return Err(invalid_data("BF16 tensor contains a nonfinite value"));
        }
        values.push(value);
    }
    Ok(values)
}

fn size_index(group_size: usize) -> Result<usize, io::Error> {
    GROUP_SIZES
        .iter()
        .position(|candidate| *candidate == group_size)
        .ok_or_else(|| invalid_data(format!("unsupported benchmark group size {group_size}")))
}

const fn face_index(face: AdditiveFitFace) -> usize {
    match face {
        AdditiveFitFace::Interior => 0,
        AdditiveFitFace::MiddleCoincident => 1,
        AdditiveFitFace::PairedCoincident => 2,
        AdditiveFitFace::AllCoincident => 3,
    }
}

const fn face_label(face: AdditiveFitFace) -> &'static str {
    match face {
        AdditiveFitFace::Interior => "interior",
        AdditiveFitFace::MiddleCoincident => "middle_coincident",
        AdditiveFitFace::PairedCoincident => "paired_coincident",
        AdditiveFitFace::AllCoincident => "all_coincident",
    }
}

fn admission_reason(
    mode: SourceMode,
    exact_gate: bool,
    speedup_pass: bool,
    projection_pass: bool,
) -> &'static str {
    if mode == SourceMode::DeterministicSynthetic {
        "synthetic evidence cannot satisfy frozen K4 admission"
    } else if !exact_gate {
        "frozen K4 exact equivalence failed"
    } else if !speedup_pass {
        "single-thread 20x speedup gate failed"
    } else if !projection_pass {
        "projected K5 single-thread 30-minute gate failed"
    } else {
        "all WP-SQ-060 exactness and performance gates passed"
    }
}

fn nearest_rank_index(count: usize, percentile: usize) -> Result<usize, io::Error> {
    let numerator = percentile
        .checked_mul(count)
        .and_then(|value| value.checked_add(99))
        .ok_or_else(|| invalid_data("percentile rank overflow"))?;
    numerator
        .checked_div(100)
        .and_then(|rank| rank.checked_sub(1))
        .ok_or_else(|| invalid_data("invalid percentile rank"))
}

fn count_f64(count: usize) -> Result<f64, io::Error> {
    Ok(f64::from(
        u32::try_from(count).map_err(|_| invalid_data("count exceeds u32"))?,
    ))
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
