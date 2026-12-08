use half::bf16;
use safetensors::{tensor::Dtype, SafeTensors};
use sha2::{Digest, Sha256};
use squarebit::{
    fit_four_levels, fit_optimal_additive_levels, project_additive_codebook, stratified_ordinals,
    AdditiveFitFace,
};
use std::error::Error;
use std::fmt::{self, Write as _};
use std::fs;
use std::io;
use std::path::Path;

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

#[derive(Default)]
struct Summary {
    groups: usize,
    weights: usize,
    residuals: Vec<f64>,
    threshold_1e6: usize,
    threshold_1e3: usize,
    threshold_1e2: usize,
    unrestricted_sse: f64,
    projected_sse: f64,
    reassigned_sse: f64,
    optimal_additive_sse: f64,
    additive_faces: [usize; 4],
    energy: f64,
}

#[derive(Clone, Copy)]
struct GroupResult {
    residual: f64,
    unrestricted_sse: f64,
    projected_sse: f64,
    reassigned_sse: f64,
    optimal_additive_sse: f64,
    additive_face: AdditiveFitFace,
    energy: f64,
}

impl Summary {
    fn add_group(&mut self, group_size: usize, result: GroupResult) -> Result<(), Box<dyn Error>> {
        self.groups = self
            .groups
            .checked_add(1)
            .ok_or_else(|| invalid_data("group count overflow"))?;
        self.weights = self
            .weights
            .checked_add(group_size)
            .ok_or_else(|| invalid_data("weight count overflow"))?;
        self.residuals.push(result.residual);
        self.threshold_1e6 += usize::from(result.residual <= 1.0e-6);
        self.threshold_1e3 += usize::from(result.residual <= 1.0e-3);
        self.threshold_1e2 += usize::from(result.residual <= 1.0e-2);
        self.unrestricted_sse += result.unrestricted_sse;
        self.projected_sse += result.projected_sse;
        self.reassigned_sse += result.reassigned_sse;
        self.optimal_additive_sse += result.optimal_additive_sse;
        self.additive_faces[face_index(result.additive_face)] += 1;
        self.energy += result.energy;
        if [
            self.unrestricted_sse,
            self.projected_sse,
            self.reassigned_sse,
            self.optimal_additive_sse,
            self.energy,
        ]
        .iter()
        .any(|value| !value.is_finite())
        {
            return Err(invalid_data("aggregate floating-point overflow").into());
        }
        Ok(())
    }

    fn merge(&mut self, other: &Self) -> Result<(), Box<dyn Error>> {
        for &residual in &other.residuals {
            self.residuals.push(residual);
        }
        self.groups = self
            .groups
            .checked_add(other.groups)
            .ok_or_else(|| invalid_data("group count overflow"))?;
        self.weights = self
            .weights
            .checked_add(other.weights)
            .ok_or_else(|| invalid_data("weight count overflow"))?;
        self.threshold_1e6 += other.threshold_1e6;
        self.threshold_1e3 += other.threshold_1e3;
        self.threshold_1e2 += other.threshold_1e2;
        self.unrestricted_sse += other.unrestricted_sse;
        self.projected_sse += other.projected_sse;
        self.reassigned_sse += other.reassigned_sse;
        self.optimal_additive_sse += other.optimal_additive_sse;
        for (target, source) in self.additive_faces.iter_mut().zip(other.additive_faces) {
            *target += source;
        }
        self.energy += other.energy;
        Ok(())
    }

    fn write_to(&self, output: &mut String, label: &str) -> Result<(), Box<dyn Error>> {
        let mut residuals = self.residuals.clone();
        residuals.sort_by(f64::total_cmp);
        let count = residuals.len();
        if count == 0 {
            return Err(invalid_data("summary contains no groups").into());
        }
        let mean = residuals.iter().sum::<f64>() / count_f64(count)?;
        let median = residuals[nearest_rank_index(count, 50)?];
        let p95 = residuals[nearest_rank_index(count, 95)?];
        let maximum = residuals[count - 1];
        let energy_denominator = self.energy.max(f64::MIN_POSITIVE);
        writeln!(output, "[{label}]")?;
        writeln!(output, "groups={}", self.groups)?;
        writeln!(output, "weights={}", self.weights)?;
        writeln!(output, "residual_mean={mean:.12e}")?;
        writeln!(output, "residual_median={median:.12e}")?;
        writeln!(output, "residual_p95={p95:.12e}")?;
        writeln!(output, "residual_max={maximum:.12e}")?;
        writeln!(
            output,
            "fraction_residual_le_1e-6={:.12e}",
            count_f64(self.threshold_1e6)? / count_f64(count)?
        )?;
        writeln!(
            output,
            "fraction_residual_le_1e-3={:.12e}",
            count_f64(self.threshold_1e3)? / count_f64(count)?
        )?;
        writeln!(
            output,
            "fraction_residual_le_1e-2={:.12e}",
            count_f64(self.threshold_1e2)? / count_f64(count)?
        )?;
        writeln!(output, "unrestricted_sse={:.12e}", self.unrestricted_sse)?;
        writeln!(output, "projected_sse={:.12e}", self.projected_sse)?;
        writeln!(output, "reassigned_sse={:.12e}", self.reassigned_sse)?;
        self.write_additive_counts(output)?;
        writeln!(output, "energy={:.12e}", self.energy)?;
        writeln!(
            output,
            "unrestricted_sse_over_energy={:.12e}",
            self.unrestricted_sse / energy_denominator
        )?;
        writeln!(
            output,
            "projected_sse_over_energy={:.12e}",
            self.projected_sse / energy_denominator
        )?;
        writeln!(
            output,
            "reassigned_sse_over_energy={:.12e}",
            self.reassigned_sse / energy_denominator
        )?;
        writeln!(
            output,
            "optimal_additive_sse_over_energy={:.12e}",
            self.optimal_additive_sse / energy_denominator
        )?;
        writeln!(
            output,
            "projected_penalty_over_energy={:.12e}",
            (self.projected_sse - self.unrestricted_sse) / energy_denominator
        )?;
        writeln!(
            output,
            "reassigned_penalty_over_energy={:.12e}",
            (self.reassigned_sse - self.unrestricted_sse) / energy_denominator
        )?;
        let projected_penalty = self.reassigned_sse - self.unrestricted_sse;
        let optimal_penalty = self.optimal_additive_sse - self.unrestricted_sse;
        writeln!(
            output,
            "optimal_additive_penalty_over_energy={:.12e}",
            optimal_penalty / energy_denominator
        )?;
        writeln!(
            output,
            "optimal_additive_recovery_fraction={:.12e}",
            (projected_penalty - optimal_penalty) / projected_penalty.max(f64::MIN_POSITIVE)
        )?;
        Ok(())
    }

    fn write_additive_counts(&self, output: &mut String) -> Result<(), fmt::Error> {
        writeln!(
            output,
            "optimal_additive_sse={:.12e}",
            self.optimal_additive_sse
        )?;
        writeln!(output, "additive_face_interior={}", self.additive_faces[0])?;
        writeln!(
            output,
            "additive_face_middle_coincident={}",
            self.additive_faces[1]
        )?;
        writeln!(
            output,
            "additive_face_paired_coincident={}",
            self.additive_faces[2]
        )?;
        writeln!(
            output,
            "additive_face_all_coincident={}",
            self.additive_faces[3]
        )?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let input = arguments
        .next()
        .ok_or_else(|| invalid_input("usage: llm_tensor_fit INPUT.safetensors OUTPUT.txt"))?;
    let output = arguments
        .next()
        .ok_or_else(|| invalid_input("usage: llm_tensor_fit INPUT.safetensors OUTPUT.txt"))?;
    if arguments.next().is_some() {
        return Err(invalid_input("usage: llm_tensor_fit INPUT.safetensors OUTPUT.txt").into());
    }
    let bytes = fs::read(&input)?;
    let digest = verify_digest(&bytes)?;
    let tensors = SafeTensors::deserialize(&bytes)?;
    let report = analyze(&tensors, &digest)?;
    write_report(Path::new(&output), &report)?;
    Ok(())
}

fn analyze(tensors: &SafeTensors<'_>, digest: &str) -> Result<String, Box<dyn Error>> {
    let mut report = String::new();
    writeln!(report, "schema=squarebit-llm-tensor-fit-v2")?;
    writeln!(report, "tool_version={}", env!("CARGO_PKG_VERSION"))?;
    writeln!(report, "model_id={MODEL_ID}")?;
    writeln!(report, "revision={REVISION}")?;
    writeln!(report, "file=model.safetensors")?;
    writeln!(report, "sha256={digest}")?;
    writeln!(report, "dtype=BF16")?;
    writeln!(
        report,
        "requested_groups_per_tensor_size={REQUESTED_GROUPS}"
    )?;
    let mut aggregate = Summary::default();
    let mut group_size_aggregates = [Summary::default(), Summary::default()];
    let mut layer_aggregates: [Summary; 3] = std::array::from_fn(|_| Summary::default());
    let mut projection_aggregates: [Summary; 4] = std::array::from_fn(|_| Summary::default());
    for (layer_position, layer) in LAYERS.into_iter().enumerate() {
        for (projection_position, projection) in PROJECTIONS.into_iter().enumerate() {
            let name = format!("model.layers.{layer}.{projection}");
            let tensor = tensors.tensor(&name)?;
            if tensor.dtype() != Dtype::BF16 {
                return Err(invalid_data(format!(
                    "tensor {name} has unsupported dtype {:?}",
                    tensor.dtype()
                ))
                .into());
            }
            let shape = tensor.shape();
            if shape.len() != 2 {
                return Err(invalid_data(format!("tensor {name} is not a matrix")).into());
            }
            let values = decode_bf16(tensor.data())?;
            for (size_position, group_size) in GROUP_SIZES.into_iter().enumerate() {
                let summary = analyze_tensor_groups(&values, shape[0], shape[1], group_size)?;
                let label = format!(
                    "tensor={name};shape={}x{};group={group_size}",
                    shape[0], shape[1]
                );
                let total_groups = shape[0]
                    .checked_mul(shape[1] / group_size)
                    .ok_or_else(|| invalid_data("tensor group count overflow"))?;
                let ordinals = stratified_ordinals(total_groups, REQUESTED_GROUPS)?;
                writeln!(report, "[sample={label}]")?;
                writeln!(report, "sample_ordinals={}", join_ordinals(&ordinals))?;
                summary.write_to(&mut report, &label)?;
                group_size_aggregates[size_position].merge(&summary)?;
                layer_aggregates[layer_position].merge(&summary)?;
                projection_aggregates[projection_position].merge(&summary)?;
                aggregate.merge(&summary)?;
            }
        }
    }
    for (group_size, summary) in GROUP_SIZES.into_iter().zip(&group_size_aggregates) {
        summary.write_to(&mut report, &format!("group_size={group_size}"))?;
    }
    for (layer, summary) in LAYERS.into_iter().zip(&layer_aggregates) {
        summary.write_to(&mut report, &format!("layer={layer}"))?;
    }
    for (projection, summary) in PROJECTIONS.into_iter().zip(&projection_aggregates) {
        summary.write_to(&mut report, &format!("projection={projection}"))?;
    }
    aggregate.write_to(&mut report, "aggregate")?;
    Ok(report)
}

fn analyze_tensor_groups(
    values: &[f64],
    rows: usize,
    columns: usize,
    group_size: usize,
) -> Result<Summary, Box<dyn Error>> {
    if !columns.is_multiple_of(group_size) {
        return Err(invalid_data("group size does not divide matrix row").into());
    }
    let expected = rows
        .checked_mul(columns)
        .ok_or_else(|| invalid_data("tensor element count overflow"))?;
    if values.len() != expected {
        return Err(invalid_data("tensor byte length does not match shape").into());
    }
    let groups_per_row = columns / group_size;
    let total_groups = rows
        .checked_mul(groups_per_row)
        .ok_or_else(|| invalid_data("tensor group count overflow"))?;
    let ordinals = stratified_ordinals(total_groups, REQUESTED_GROUPS)?;
    let mut summary = Summary::default();
    for ordinal in ordinals {
        let row = ordinal / groups_per_row;
        let within_row = ordinal % groups_per_row;
        let start = row
            .checked_mul(columns)
            .and_then(|offset| offset.checked_add(within_row * group_size))
            .ok_or_else(|| invalid_data("group offset overflow"))?;
        let group = &values[start..start + group_size];
        let fit = fit_four_levels(group)?;
        let projection = project_additive_codebook(group, &fit)?;
        let additive = fit_optimal_additive_levels(group)?;
        let tolerance = f64::EPSILON * 1024.0 * projection.energy.abs().max(1.0);
        if additive.squared_error + tolerance < fit.squared_error
            || additive.reassigned_squared_error > projection.reassigned_squared_error + tolerance
        {
            return Err(invalid_data("additive fit violates paired error bounds").into());
        }
        summary.add_group(
            group_size,
            GroupResult {
                residual: projection.normalized_residual,
                unrestricted_sse: fit.squared_error,
                projected_sse: projection.fixed_assignment_squared_error,
                reassigned_sse: projection.reassigned_squared_error,
                optimal_additive_sse: additive.reassigned_squared_error,
                additive_face: additive.face,
                energy: projection.energy,
            },
        )?;
    }
    Ok(summary)
}

const fn face_index(face: AdditiveFitFace) -> usize {
    match face {
        AdditiveFitFace::Interior => 0,
        AdditiveFitFace::MiddleCoincident => 1,
        AdditiveFitFace::PairedCoincident => 2,
        AdditiveFitFace::AllCoincident => 3,
    }
}

fn decode_bf16(data: &[u8]) -> Result<Vec<f64>, Box<dyn Error>> {
    if !data.len().is_multiple_of(2) {
        return Err(invalid_data("BF16 tensor has an odd byte length").into());
    }
    let mut values = Vec::with_capacity(data.len() / 2);
    for bytes in data.chunks_exact(2) {
        let bits = u16::from_le_bytes([bytes[0], bytes[1]]);
        let value = f64::from(bf16::from_bits(bits).to_f32());
        if !value.is_finite() {
            return Err(invalid_data("BF16 tensor contains a nonfinite value").into());
        }
        values.push(value);
    }
    Ok(values)
}

fn nearest_rank_index(count: usize, percentile: usize) -> Result<usize, Box<dyn Error>> {
    let numerator = percentile
        .checked_mul(count)
        .and_then(|value| value.checked_add(99))
        .ok_or_else(|| invalid_data("percentile rank overflow"))?;
    Ok(numerator / 100 - 1)
}

fn count_f64(count: usize) -> Result<f64, Box<dyn Error>> {
    Ok(f64::from(
        u32::try_from(count).map_err(|_| invalid_data("count exceeds u32"))?,
    ))
}

fn join_ordinals(ordinals: &[usize]) -> String {
    ordinals
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn write_report(path: &Path, report: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, report)?;
    Ok(())
}

fn verify_digest(bytes: &[u8]) -> Result<String, io::Error> {
    let digest = format!("{:x}", Sha256::digest(bytes));
    if digest == EXPECTED_SHA256 {
        Ok(digest)
    } else {
        Err(invalid_data(format!(
            "model digest mismatch: expected {EXPECTED_SHA256}, got {digest}"
        )))
    }
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests {
    use super::{decode_bf16, nearest_rank_index, verify_digest};
    use safetensors::SafeTensors;

    #[test]
    fn bf16_decoder_is_little_endian_and_rejects_odd_length() {
        let values = decode_bf16(&[0x80, 0x3f, 0x00, 0xc0]).unwrap();
        assert!((values[0] - 1.0).abs() < f64::EPSILON);
        assert!((values[1] + 2.0).abs() < f64::EPSILON);
        assert!(decode_bf16(&[0]).is_err());
        assert!(decode_bf16(&[0x80, 0x7f]).is_err());
    }

    #[test]
    fn nearest_rank_percentiles_have_stable_indices() {
        assert_eq!(nearest_rank_index(5, 50).unwrap(), 2);
        assert_eq!(nearest_rank_index(100, 95).unwrap(), 94);
    }

    #[test]
    fn wrong_digest_and_truncated_safetensors_fail_closed() {
        assert!(verify_digest(b"wrong model").is_err());
        assert!(SafeTensors::deserialize(&[0_u8; 8]).is_err());
    }
}
