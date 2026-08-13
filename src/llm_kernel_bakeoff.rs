#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::missing_errors_doc,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::struct_field_names,
    clippy::too_many_lines
)]

use crate::{
    evaluation_artifact_manifest, projection_tensor_specs, quantize_optimal_additive_group,
    quantize_uniform_affine_group, quantize_unrestricted_four_level_group, verify_artifact_bytes,
    ArtifactSpec, FrozenLlamaConfig, LlmWholeModelQualityError, MODEL_REVISION,
};
use half::bf16;
use pulp::{Arch as PulpArch, Simd, WithSimd};
use safetensors::{tensor::Dtype, SafeTensors};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Write as _};
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

pub const LLM_KERNEL_BAKEOFF_SCHEMA_VERSION: &str = "squarebit-llm-kernel-bakeoff-v1";
pub const SQK1_MAGIC: [u8; 4] = *b"SQK1";
pub const SQK1_SCHEMA_VERSION: u16 = 1;
pub const SQK1_FILE_HEADER_BYTES: usize = 100;
pub const SQK1_RECORD_HEADER_BYTES: usize = 40;
pub const SQK1_RECORD_COUNT: usize = 9;
pub const SQK1_TRAILING_DIGEST_BYTES: usize = 32;
pub const SQK1_ARTIFACT_ROOT: &str = "target/research/llm-kernel-bakeoff";

const ACCEPTED_SAMPLE_COUNT: usize = 30;
const QUICK_SAMPLE_COUNT: usize = 8;
const ACCEPTED_TARGET_SAMPLE_NS: u64 = 100_000_000;
const WARM_CALIBRATION_HEADROOM_NUMERATOR: u64 = 5;
const WARM_CALIBRATION_HEADROOM_DENOMINATOR: u64 = 4;
const QUICK_TARGET_SAMPLE_NS: u64 = 10_000_000;
const QUICK_ONLY_TENSOR: Sqk1TensorTag = Sqk1TensorTag::SelfAttnQProj;
const RANDOM_ORDER_SEED_ACCEPTED: u64 = 0x5f38_6e52_8114_0a67;
const RANDOM_ORDER_SEED_QUICK: u64 = 0x18fe_61f3_c9d2_b20d;
const CACHE_THRASH_BYTES: usize = 64 * 1024 * 1024;
const OUTPUT_TOLERANCE_MULTIPLIER: f32 = 64.0;
const ACTIVATION_SCALE_DENOMINATOR: f32 = 8_388_608.0;
const ACTIVATION_MULTIPLIER: u64 = 2_685_821_657_736_338_717;
const SECOND_PROCESS_HOLD_REASON: &str =
    "accepted mode still requires a second independent process";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Sqk1Lane {
    Actual,
    Balanced,
}

impl Sqk1Lane {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Actual => "actual",
            Self::Balanced => "balanced",
        }
    }

    #[must_use]
    pub const fn tag(self) -> u8 {
        match self {
            Self::Actual => 1,
            Self::Balanced => 2,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, LlmKernelBakeoffError> {
        match tag {
            1 => Ok(Self::Actual),
            2 => Ok(Self::Balanced),
            _ => Err(LlmKernelBakeoffError::InvalidSqk1LaneTag(tag)),
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "actual" => Ok(Self::Actual),
            "balanced" => Ok(Self::Balanced),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "lane",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Sqk1RepresentationTag {
    UniformInt2,
    UnrestrictedFourLevel,
    AdditiveFourLevel,
}

impl Sqk1RepresentationTag {
    pub const ALL: [Self; 3] = [
        Self::UniformInt2,
        Self::UnrestrictedFourLevel,
        Self::AdditiveFourLevel,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UniformInt2 => "uniform-int2",
            Self::UnrestrictedFourLevel => "unrestricted-four-level",
            Self::AdditiveFourLevel => "additive-four-level",
        }
    }

    #[must_use]
    pub const fn tag(self) -> u8 {
        match self {
            Self::UniformInt2 => 1,
            Self::UnrestrictedFourLevel => 2,
            Self::AdditiveFourLevel => 3,
        }
    }

    #[must_use]
    pub const fn metadata_values_per_group(self) -> usize {
        match self {
            Self::UniformInt2 => 2,
            Self::UnrestrictedFourLevel => 4,
            Self::AdditiveFourLevel => 3,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, LlmKernelBakeoffError> {
        match tag {
            1 => Ok(Self::UniformInt2),
            2 => Ok(Self::UnrestrictedFourLevel),
            3 => Ok(Self::AdditiveFourLevel),
            _ => Err(LlmKernelBakeoffError::InvalidSqk1RepresentationTag(tag)),
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "uniform-int2" => Ok(Self::UniformInt2),
            "unrestricted-four-level" => Ok(Self::UnrestrictedFourLevel),
            "additive-four-level" => Ok(Self::AdditiveFourLevel),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "representation",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Sqk1TensorTag {
    SelfAttnQProj,
    MlpGateProj,
    MlpDownProj,
}

impl Sqk1TensorTag {
    pub const ALL: [Self; 3] = [Self::SelfAttnQProj, Self::MlpGateProj, Self::MlpDownProj];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SelfAttnQProj => "self-attn-q-proj",
            Self::MlpGateProj => "mlp-gate-proj",
            Self::MlpDownProj => "mlp-down-proj",
        }
    }

    #[must_use]
    pub const fn tag(self) -> u8 {
        match self {
            Self::SelfAttnQProj => 1,
            Self::MlpGateProj => 2,
            Self::MlpDownProj => 3,
        }
    }

    #[must_use]
    pub const fn tensor_name(self) -> &'static str {
        match self {
            Self::SelfAttnQProj => "model.layers.0.self_attn.q_proj.weight",
            Self::MlpGateProj => "model.layers.0.mlp.gate_proj.weight",
            Self::MlpDownProj => "model.layers.0.mlp.down_proj.weight",
        }
    }

    #[must_use]
    pub const fn rows(self) -> usize {
        match self {
            Self::MlpGateProj => 1_536,
            Self::SelfAttnQProj | Self::MlpDownProj => 576,
        }
    }

    #[must_use]
    pub const fn columns(self) -> usize {
        match self {
            Self::SelfAttnQProj | Self::MlpGateProj => 576,
            Self::MlpDownProj => 1_536,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, LlmKernelBakeoffError> {
        match tag {
            1 => Ok(Self::SelfAttnQProj),
            2 => Ok(Self::MlpGateProj),
            3 => Ok(Self::MlpDownProj),
            _ => Err(LlmKernelBakeoffError::InvalidSqk1TensorTag(tag)),
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "self-attn-q-proj" => Ok(Self::SelfAttnQProj),
            "mlp-gate-proj" => Ok(Self::MlpGateProj),
            "mlp-down-proj" => Ok(Self::MlpDownProj),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "tensor",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Sqk1ArtifactId {
    pub lane: Sqk1Lane,
    pub group_size: usize,
}

impl Sqk1ArtifactId {
    pub const ALL: [Self; 4] = [
        Self {
            lane: Sqk1Lane::Actual,
            group_size: 32,
        },
        Self {
            lane: Sqk1Lane::Actual,
            group_size: 64,
        },
        Self {
            lane: Sqk1Lane::Balanced,
            group_size: 32,
        },
        Self {
            lane: Sqk1Lane::Balanced,
            group_size: 64,
        },
    ];

    pub fn new(lane: Sqk1Lane, group_size: usize) -> Result<Self, LlmKernelBakeoffError> {
        if matches!(group_size, 32 | 64) {
            Ok(Self { lane, group_size })
        } else {
            Err(LlmKernelBakeoffError::InvalidSqk1GroupSize(group_size))
        }
    }

    #[must_use]
    pub fn file_name(self) -> String {
        format!("{}-g{}.sqk", self.lane.label(), self.group_size)
    }

    fn from_file_name(file_name: &str) -> Result<Self, LlmKernelBakeoffError> {
        let (lane_label, suffix) = file_name.split_once("-g").ok_or_else(|| {
            LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "artifact_id",
                value: file_name.to_owned(),
            }
        })?;
        let group_size_text = suffix.strip_suffix(".sqk").ok_or_else(|| {
            LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "artifact_id",
                value: file_name.to_owned(),
            }
        })?;
        let lane = Sqk1Lane::from_label(lane_label)?;
        let group_size = group_size_text.parse::<usize>().map_err(|_| {
            LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "artifact_id",
                value: file_name.to_owned(),
            }
        })?;
        Self::new(lane, group_size)
    }

    #[must_use]
    pub fn relative_path(self) -> String {
        format!(r"{SQK1_ARTIFACT_ROOT}\{}", self.file_name())
    }

    #[must_use]
    pub const fn activation_seed(self) -> u64 {
        match (self.lane, self.group_size) {
            (Sqk1Lane::Actual, 32) => 1,
            (Sqk1Lane::Actual, 64) => 2,
            (Sqk1Lane::Balanced, 32) => 3,
            (Sqk1Lane::Balanced, 64) => 4,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sqk1TargetValidation {
    IgnoreHostFeatures,
    RequireSafeVectorBackend,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KernelId {
    F32Owner,
    Int2Lut,
    U4Lut,
    AddLut,
    PackedBitplaneAdd,
    AxisAdd,
    Interaction,
    MaterializeThenF32,
}

impl KernelId {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::F32Owner => "F32-OWNER",
            Self::Int2Lut => "INT2-LUT",
            Self::U4Lut => "U4-LUT",
            Self::AddLut => "ADD-LUT",
            Self::PackedBitplaneAdd => "PACKED-BITPLANE-ADD",
            Self::AxisAdd => "AXIS-ADD",
            Self::Interaction => "INTERACTION",
            Self::MaterializeThenF32 => "MATERIALIZE-THEN-F32",
        }
    }

    #[must_use]
    pub const fn alias_of(self) -> Option<Self> {
        match self {
            Self::AxisAdd => Some(Self::PackedBitplaneAdd),
            _ => None,
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "F32-OWNER" => Ok(Self::F32Owner),
            "INT2-LUT" => Ok(Self::Int2Lut),
            "U4-LUT" => Ok(Self::U4Lut),
            "ADD-LUT" => Ok(Self::AddLut),
            "PACKED-BITPLANE-ADD" => Ok(Self::PackedBitplaneAdd),
            "AXIS-ADD" => Ok(Self::AxisAdd),
            "INTERACTION" => Ok(Self::Interaction),
            "MATERIALIZE-THEN-F32" => Ok(Self::MaterializeThenF32),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "kernel",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum KernelTimingMode {
    OneShot,
    SteadyState,
}

impl KernelTimingMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OneShot => "one-shot",
            Self::SteadyState => "steady-state",
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "one-shot" => Ok(Self::OneShot),
            "steady-state" => Ok(Self::SteadyState),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "timing_mode",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum KernelCacheLane {
    WarmCache,
    ColdCache,
}

impl KernelCacheLane {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::WarmCache => "warm-cache",
            Self::ColdCache => "cold-cache",
        }
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        match label {
            "warm-cache" => Ok(Self::WarmCache),
            "cold-cache" => Ok(Self::ColdCache),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "cache_lane",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KernelBakeoffMode {
    AcceptedFullMatrix,
    QuickDiagnostic,
}

impl KernelBakeoffMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AcceptedFullMatrix => "accepted-full-matrix",
            Self::QuickDiagnostic => "quick-diagnostic",
        }
    }

    #[must_use]
    pub const fn sample_count(self) -> usize {
        match self {
            Self::AcceptedFullMatrix => ACCEPTED_SAMPLE_COUNT,
            Self::QuickDiagnostic => QUICK_SAMPLE_COUNT,
        }
    }

    #[must_use]
    pub const fn target_sample_ns(self) -> u64 {
        match self {
            Self::AcceptedFullMatrix => ACCEPTED_TARGET_SAMPLE_NS,
            Self::QuickDiagnostic => QUICK_TARGET_SAMPLE_NS,
        }
    }

    #[must_use]
    pub const fn random_seed(self) -> u64 {
        match self {
            Self::AcceptedFullMatrix => RANDOM_ORDER_SEED_ACCEPTED,
            Self::QuickDiagnostic => RANDOM_ORDER_SEED_QUICK,
        }
    }

    #[must_use]
    pub const fn allows_admission(self) -> bool {
        matches!(self, Self::AcceptedFullMatrix)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KernelBakeoffAcceptance {
    Accepted,
    Held { reason: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuantizedKernelCase {
    pub representation: Sqk1RepresentationTag,
    pub rows: usize,
    pub columns: usize,
    pub group_size: usize,
    pub packed_ordinals: Vec<u8>,
    pub metadata: Vec<f32>,
    pub activations: Vec<f32>,
}

impl QuantizedKernelCase {
    pub fn groups_per_row(&self) -> Result<usize, LlmKernelBakeoffError> {
        if self.group_size == 0 || !self.columns.is_multiple_of(self.group_size) {
            return Err(LlmKernelBakeoffError::InvalidKernelCase(
                "columns must be divisible by the group size".to_owned(),
            ));
        }
        Ok(self.columns / self.group_size)
    }

    pub fn group_count(&self) -> Result<usize, LlmKernelBakeoffError> {
        self.rows
            .checked_mul(self.groups_per_row()?)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group count"))
    }

    pub fn weight_count(&self) -> Result<usize, LlmKernelBakeoffError> {
        self.rows
            .checked_mul(self.columns)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("weight count"))
    }

    #[must_use]
    pub fn packed_ordinal_bytes(&self) -> usize {
        self.packed_ordinals.len()
    }

    #[must_use]
    pub fn metadata_bytes(&self) -> usize {
        self.metadata
            .len()
            .saturating_mul(std::mem::size_of::<f32>())
    }

    #[must_use]
    pub fn activation_bytes(&self) -> usize {
        self.activations
            .len()
            .saturating_mul(std::mem::size_of::<f32>())
    }

    #[must_use]
    pub fn canonical_input_bytes(&self) -> usize {
        self.packed_ordinal_bytes()
            .saturating_add(self.metadata_bytes())
            .saturating_add(self.activation_bytes())
    }

    pub fn dense_weight_bytes(&self) -> Result<usize, LlmKernelBakeoffError> {
        self.weight_count()?
            .checked_mul(std::mem::size_of::<f32>())
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "dense weight bytes",
            ))
    }

    #[must_use]
    pub fn bitplane_bytes(&self) -> usize {
        self.packed_ordinals.len()
    }

    pub fn bitplane_state_bytes(&self) -> Result<usize, LlmKernelBakeoffError> {
        self.weight_count()?.div_ceil(8).checked_mul(2).ok_or(
            LlmKernelBakeoffError::ArithmeticOverflow("bitplane state bytes"),
        )
    }

    pub fn validate(&self) -> Result<(), LlmKernelBakeoffError> {
        if self.rows == 0 || self.columns == 0 {
            return Err(LlmKernelBakeoffError::InvalidKernelCase(
                "matrix dimensions must be positive".to_owned(),
            ));
        }
        let weight_count = self.weight_count()?;
        let expected_packed = weight_count.div_ceil(4);
        if self.packed_ordinals.len() != expected_packed {
            return Err(LlmKernelBakeoffError::InvalidKernelCase(format!(
                "packed ordinals have {} bytes, expected {expected_packed}",
                self.packed_ordinals.len()
            )));
        }
        let trailing_ordinals = weight_count % 4;
        if trailing_ordinals != 0 {
            let trailing_mask = !((1_u8 << (trailing_ordinals * 2)) - 1);
            if self.packed_ordinals.last().copied().unwrap_or(0) & trailing_mask != 0 {
                return Err(LlmKernelBakeoffError::InvalidKernelCase(
                    "packed ordinals contain nonzero trailing bits".to_owned(),
                ));
            }
        }
        let groups = self.group_count()?;
        let expected_metadata = groups
            .checked_mul(self.representation.metadata_values_per_group())
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "metadata value count",
            ))?;
        if self.metadata.len() != expected_metadata {
            return Err(LlmKernelBakeoffError::InvalidKernelCase(format!(
                "metadata contains {} values, expected {expected_metadata}",
                self.metadata.len()
            )));
        }
        if self.activations.len() != self.columns {
            return Err(LlmKernelBakeoffError::InvalidKernelCase(format!(
                "activations contain {} values, expected {}",
                self.activations.len(),
                self.columns
            )));
        }
        if let Some(index) = self.metadata.iter().position(|value| !value.is_finite()) {
            return Err(LlmKernelBakeoffError::NonFiniteMetadata {
                representation: self.representation,
                value_index: index,
            });
        }
        if let Some(index) = self.activations.iter().position(|value| !value.is_finite()) {
            return Err(LlmKernelBakeoffError::NonFiniteActivation { value_index: index });
        }
        for group_index in 0..groups {
            let metadata_offset = group_index
                .checked_mul(self.representation.metadata_values_per_group())
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "metadata group offset",
                ))?;
            match self.representation {
                Sqk1RepresentationTag::UniformInt2 => {
                    let minimum = self.metadata[metadata_offset];
                    let scale = self.metadata[metadata_offset + 1];
                    if !minimum.is_finite() || !scale.is_finite() || scale < 0.0 {
                        return Err(LlmKernelBakeoffError::InvalidUniformMetadata {
                            group_index,
                            minimum,
                            scale,
                        });
                    }
                }
                Sqk1RepresentationTag::UnrestrictedFourLevel => {
                    let levels = [
                        self.metadata[metadata_offset],
                        self.metadata[metadata_offset + 1],
                        self.metadata[metadata_offset + 2],
                        self.metadata[metadata_offset + 3],
                    ];
                    if !levels
                        .windows(2)
                        .all(|pair| pair[0].total_cmp(&pair[1]).is_le())
                    {
                        return Err(LlmKernelBakeoffError::InvalidUnrestrictedLevels {
                            group_index,
                            levels,
                        });
                    }
                }
                Sqk1RepresentationTag::AdditiveFourLevel => {
                    let midpoint = self.metadata[metadata_offset];
                    let outer_offset = self.metadata[metadata_offset + 1];
                    let inner_offset = self.metadata[metadata_offset + 2];
                    if !midpoint.is_finite()
                        || !outer_offset.is_finite()
                        || !inner_offset.is_finite()
                        || outer_offset < 0.0
                        || inner_offset < 0.0
                        || outer_offset < inner_offset
                    {
                        return Err(LlmKernelBakeoffError::InvalidAdditiveMetadata {
                            group_index,
                            midpoint,
                            outer_offset,
                            inner_offset,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    pub fn unpack_ordinals(&self) -> Result<Vec<u8>, LlmKernelBakeoffError> {
        unpack_two_bit_ordinals(&self.packed_ordinals, self.weight_count()?)
    }

    fn levels_for_group(&self, group_index: usize) -> Result<[f32; 4], LlmKernelBakeoffError> {
        let width = self.representation.metadata_values_per_group();
        let offset =
            group_index
                .checked_mul(width)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "levels metadata offset",
                ))?;
        match self.representation {
            Sqk1RepresentationTag::UniformInt2 => {
                let minimum = self.metadata[offset];
                let scale = self.metadata[offset + 1];
                Ok([
                    minimum,
                    minimum + scale,
                    minimum + scale * 2.0,
                    minimum + scale * 3.0,
                ])
            }
            Sqk1RepresentationTag::UnrestrictedFourLevel => Ok([
                self.metadata[offset],
                self.metadata[offset + 1],
                self.metadata[offset + 2],
                self.metadata[offset + 3],
            ]),
            Sqk1RepresentationTag::AdditiveFourLevel => {
                let midpoint = self.metadata[offset];
                let outer_offset = self.metadata[offset + 1];
                let inner_offset = self.metadata[offset + 2];
                Ok([
                    midpoint - outer_offset,
                    midpoint - inner_offset,
                    midpoint + inner_offset,
                    midpoint + outer_offset,
                ])
            }
        }
    }

    fn additive_coefficients(&self, group_index: usize) -> Result<[f32; 3], LlmKernelBakeoffError> {
        match self.representation {
            Sqk1RepresentationTag::UniformInt2 | Sqk1RepresentationTag::UnrestrictedFourLevel => {
                let levels = self.levels_for_group(group_index)?;
                Ok([levels[0], levels[1] - levels[0], levels[2] - levels[0]])
            }
            Sqk1RepresentationTag::AdditiveFourLevel => {
                let offset =
                    group_index
                        .checked_mul(3)
                        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                            "additive metadata offset",
                        ))?;
                let midpoint = self.metadata[offset];
                let outer_offset = self.metadata[offset + 1];
                let inner_offset = self.metadata[offset + 2];
                Ok([
                    midpoint - outer_offset,
                    outer_offset - inner_offset,
                    outer_offset + inner_offset,
                ])
            }
        }
    }

    fn interaction_coefficients(
        &self,
        group_index: usize,
    ) -> Result<[f32; 4], LlmKernelBakeoffError> {
        let levels = self.levels_for_group(group_index)?;
        let base = levels[0];
        let x_delta = levels[1] - base;
        let y_delta = levels[2] - base;
        let xy_delta = levels[3] - base - x_delta - y_delta;
        Ok([base, x_delta, y_delta, xy_delta])
    }

    pub fn materialize_dense_weights(&self) -> Result<Vec<f32>, LlmKernelBakeoffError> {
        self.validate()?;
        let groups_per_row = self.groups_per_row()?;
        let packed_group_bytes = self.group_size.div_ceil(4);
        let packed_row_bytes = self.columns.div_ceil(4);
        let mut weights = Vec::with_capacity(self.weight_count()?);
        for row in 0..self.rows {
            let row_packed_start = row.checked_mul(packed_row_bytes).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("dense row packed start"),
            )?;
            for group in 0..groups_per_row {
                let group_index = row
                    .checked_mul(groups_per_row)
                    .and_then(|value| value.checked_add(group))
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group index"))?;
                let levels = self.levels_for_group(group_index)?;
                let group_packed_start = row_packed_start
                    .checked_add(group * packed_group_bytes)
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "dense group packed start",
                ))?;
                let group_packed_end = group_packed_start.checked_add(packed_group_bytes).ok_or(
                    LlmKernelBakeoffError::ArithmeticOverflow("dense group packed end"),
                )?;
                let packed = &self.packed_ordinals[group_packed_start..group_packed_end];
                for element in 0..self.group_size {
                    let ordinal = packed_two_bit_ordinal(packed, element);
                    weights.push(levels[usize::from(ordinal)]);
                }
            }
        }
        Ok(weights)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sqk1ArtifactRecord {
    pub tensor: Sqk1TensorTag,
    pub case: QuantizedKernelCase,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sqk1Artifact {
    pub artifact_id: Sqk1ArtifactId,
    pub model_revision: String,
    pub model_sha256: [u8; 32],
    pub records: Vec<Sqk1ArtifactRecord>,
}

impl Sqk1Artifact {
    pub fn validate_frozen(
        &self,
        target_validation: Sqk1TargetValidation,
    ) -> Result<(), LlmKernelBakeoffError> {
        if self.model_revision != MODEL_REVISION {
            return Err(LlmKernelBakeoffError::InvalidSqk1ModelRevision(
                self.model_revision.clone(),
            ));
        }
        let expected_sha256 = expected_model_sha256_bytes()?;
        if self.model_sha256 != expected_sha256 {
            return Err(LlmKernelBakeoffError::InvalidSqk1ModelDigest {
                expected: hex_bytes(&expected_sha256),
                actual: hex_bytes(&self.model_sha256),
            });
        }
        if self.records.len() != SQK1_RECORD_COUNT {
            return Err(LlmKernelBakeoffError::InvalidSqk1RecordCount(
                self.records.len(),
            ));
        }
        for (record_index, expected_tensor) in Sqk1TensorTag::ALL.into_iter().enumerate() {
            for expected_representation in Sqk1RepresentationTag::ALL {
                let index = record_index
                    .checked_mul(Sqk1RepresentationTag::ALL.len())
                    .and_then(|value| value.checked_add(expected_representation.tag() as usize - 1))
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                        "record order index",
                    ))?;
                let record = self
                    .records
                    .get(index)
                    .ok_or(LlmKernelBakeoffError::Sqk1UnexpectedEof("record ordering"))?;
                if record.tensor != expected_tensor
                    || record.case.representation != expected_representation
                {
                    return Err(LlmKernelBakeoffError::InvalidSqk1RecordOrder {
                        expected_tensor,
                        expected_representation,
                        actual_tensor: record.tensor,
                        actual_representation: record.case.representation,
                    });
                }
                if record.case.rows != expected_tensor.rows()
                    || record.case.columns != expected_tensor.columns()
                {
                    return Err(LlmKernelBakeoffError::InvalidSqk1Shape {
                        tensor: expected_tensor,
                        rows: record.case.rows,
                        columns: record.case.columns,
                        expected_rows: expected_tensor.rows(),
                        expected_columns: expected_tensor.columns(),
                    });
                }
                if record.case.group_size != self.artifact_id.group_size {
                    return Err(LlmKernelBakeoffError::InvalidSqk1GroupSize(
                        record.case.group_size,
                    ));
                }
                record.case.validate()?;
                let expected_activations = generate_activation_vector(
                    record.case.columns,
                    self.artifact_id.activation_seed(),
                );
                for (value_index, (&expected, &actual)) in expected_activations
                    .iter()
                    .zip(&record.case.activations)
                    .enumerate()
                {
                    if expected.to_bits() != actual.to_bits() {
                        return Err(LlmKernelBakeoffError::ActivationMismatch {
                            value_index,
                            expected_bits: expected.to_bits(),
                            actual_bits: actual.to_bits(),
                        });
                    }
                }
                if self.artifact_id.lane == Sqk1Lane::Balanced {
                    let ordinals = record.case.unpack_ordinals()?;
                    for (ordinal_index, &ordinal) in ordinals.iter().enumerate() {
                        let expected = [0_u8, 1, 2, 3][ordinal_index % 4];
                        if ordinal != expected {
                            return Err(LlmKernelBakeoffError::Sqk1BalancedOrdinalMismatch {
                                index: ordinal_index,
                                expected,
                                actual: ordinal,
                            });
                        }
                    }
                }
            }
        }
        if matches!(
            target_validation,
            Sqk1TargetValidation::RequireSafeVectorBackend
        ) {
            let _ = validate_safe_vector_backend()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactGenerationReport {
    pub artifact_id: Sqk1ArtifactId,
    pub relative_path: String,
    pub bytes: usize,
    pub sha256: String,
    pub generation_wall_time_ns: u64,
    pub peak_temporary_bytes: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedSqk1Artifact {
    pub artifact: Sqk1Artifact,
    pub bytes: Vec<u8>,
    pub report: ArtifactGenerationReport,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KernelSimdBackend {
    Scalar,
    SafeVectorized { runtime_label: String },
}

impl KernelSimdBackend {
    #[must_use]
    pub const fn is_vectorized(&self) -> bool {
        matches!(self, Self::SafeVectorized { .. })
    }

    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::Scalar => "scalar",
            Self::SafeVectorized { runtime_label } => runtime_label.as_str(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostEnvironment {
    pub target_triple: String,
    pub target_arch: String,
    pub target_os: String,
    pub target_env: String,
    pub rustc_version: String,
    pub processor_identifier: String,
    pub available_parallelism: usize,
    pub logical_processor_count: usize,
    pub detected_feature_labels: Vec<String>,
    pub runtime_backend: KernelSimdBackend,
    pub power_policy: String,
    pub release_profile: bool,
    pub thread_affinity_pinned: bool,
    pub pinned_logical_core: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DistributionSummaryU64 {
    pub sample_count: usize,
    pub median: u64,
    pub p5: u64,
    pub p95: u64,
    pub minimum: u64,
    pub mad: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DistributionSummaryF64 {
    pub sample_count: usize,
    pub median: f64,
    pub p5: f64,
    pub p95: f64,
    pub minimum: f64,
    pub mad: f64,
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct KernelCaseDescriptor {
    pub artifact_id: Sqk1ArtifactId,
    pub tensor: Sqk1TensorTag,
    pub representation: Sqk1RepresentationTag,
    pub kernel: KernelId,
}

impl KernelCaseDescriptor {
    #[must_use]
    pub fn label(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.artifact_id.file_name(),
            self.tensor.label(),
            self.representation.label(),
            self.kernel.label()
        )
    }

    fn from_label(label: &str) -> Result<Self, LlmKernelBakeoffError> {
        let mut parts = label.split(':');
        let artifact_id =
            parts
                .next()
                .ok_or_else(|| LlmKernelBakeoffError::InvalidSerializedReportField {
                    field: "descriptor",
                    value: label.to_owned(),
                })?;
        let tensor =
            parts
                .next()
                .ok_or_else(|| LlmKernelBakeoffError::InvalidSerializedReportField {
                    field: "descriptor",
                    value: label.to_owned(),
                })?;
        let representation =
            parts
                .next()
                .ok_or_else(|| LlmKernelBakeoffError::InvalidSerializedReportField {
                    field: "descriptor",
                    value: label.to_owned(),
                })?;
        let kernel =
            parts
                .next()
                .ok_or_else(|| LlmKernelBakeoffError::InvalidSerializedReportField {
                    field: "descriptor",
                    value: label.to_owned(),
                })?;
        if parts.next().is_some() {
            return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "descriptor",
                value: label.to_owned(),
            });
        }
        Ok(Self {
            artifact_id: Sqk1ArtifactId::from_file_name(artifact_id)?,
            tensor: Sqk1TensorTag::from_label(tensor)?,
            representation: Sqk1RepresentationTag::from_label(representation)?,
            kernel: KernelId::from_label(kernel)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KernelExecution {
    pub output: Vec<f32>,
    pub output_digest: String,
    pub resident_input_bytes: usize,
    pub peak_temporary_bytes: usize,
    pub alias_of: Option<KernelId>,
    pub backend: KernelSimdBackend,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KernelMeasurement {
    pub descriptor: KernelCaseDescriptor,
    pub timing_mode: KernelTimingMode,
    pub cache_lane: KernelCacheLane,
    pub sample_count: usize,
    pub iterations_per_sample: usize,
    pub resident_input_bytes: usize,
    pub peak_temporary_bytes: usize,
    pub output_bytes: usize,
    pub warmup_output_digest: String,
    pub retained_output_digest: String,
    pub preparation_ns: DistributionSummaryU64,
    pub execution_ns: DistributionSummaryU64,
    pub total_latency_ns: DistributionSummaryU64,
    pub vectors_per_second: DistributionSummaryF64,
    pub source_weights_per_second: DistributionSummaryF64,
    pub effective_bytes_per_second: DistributionSummaryF64,
    pub correctness_tolerance_abs: f32,
    pub correctness_tolerance_rel: f32,
    pub alias_of: Option<KernelId>,
    pub backend: KernelSimdBackend,
    pub materialization_break_even_calls: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KernelComparison {
    pub candidate: KernelCaseDescriptor,
    pub control: KernelCaseDescriptor,
    pub timing_mode: KernelTimingMode,
    pub cache_lane: KernelCacheLane,
    pub noise_fraction: f64,
    pub candidate_dominates_control: bool,
    pub control_dominates_candidate: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchedAdditiveFinding {
    pub candidate: KernelCaseDescriptor,
    pub timing_mode: KernelTimingMode,
    pub cache_lane: KernelCacheLane,
    pub nondominated_against_controls: bool,
    pub comparisons: Vec<KernelComparison>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AxisAliasCheck {
    pub packed_descriptor: KernelCaseDescriptor,
    pub axis_descriptor: KernelCaseDescriptor,
    pub timing_mode: KernelTimingMode,
    pub cache_lane: KernelCacheLane,
    pub shared_implementation: bool,
    pub digests_match: bool,
    pub resident_input_bytes_match: bool,
    pub peak_temporary_bytes_match: bool,
    pub latency_tie_within_noise: bool,
    pub throughput_tie_within_noise: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KernelBakeoffReport {
    pub schema: &'static str,
    pub tool_version: &'static str,
    pub source_build_identity: String,
    pub executable_sha256: String,
    pub build_configuration: String,
    pub cargo_lock_sha256: String,
    pub mode: KernelBakeoffMode,
    pub acceptance: KernelBakeoffAcceptance,
    pub benchmark_identity: String,
    pub randomized_order_seed: u64,
    pub benchmark_threads: usize,
    pub warmup_passes: usize,
    pub required_sample_ns: u64,
    pub cache_thrash_bytes: usize,
    pub host: HostEnvironment,
    pub artifacts: Vec<ArtifactGenerationReport>,
    pub measurements: Vec<KernelMeasurement>,
    pub additive_findings: Vec<MatchedAdditiveFinding>,
    pub axis_alias_checks: Vec<AxisAliasCheck>,
    pub second_process_ready: bool,
    pub second_process_reference_identity: Option<String>,
}

impl KernelBakeoffReport {
    pub fn assert_accepted(&self) -> Result<(), LlmKernelBakeoffError> {
        match &self.acceptance {
            KernelBakeoffAcceptance::Accepted => {}
            KernelBakeoffAcceptance::Held { reason } => {
                return Err(LlmKernelBakeoffError::BenchmarkRejected(reason.clone()))
            }
        }
        if !self.mode.allows_admission() {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(
                "only the accepted-full-matrix mode may admit a report".to_owned(),
            ));
        }
        if !self.host.runtime_backend.is_vectorized() {
            return Err(LlmKernelBakeoffError::MissingSafeVectorBackend);
        }
        if !self.second_process_ready {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(
                "accepted reports require second-process-compatible reproduction".to_owned(),
            ));
        }
        if self
            .axis_alias_checks
            .iter()
            .any(|check| !axis_alias_check_passes(check))
        {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(
                "AXIS-ADD and PACKED-BITPLANE-ADD must remain semantic aliases".to_owned(),
            ));
        }
        if self
            .additive_findings
            .iter()
            .all(|finding| !finding.nondominated_against_controls)
        {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(
                "no additive candidate remained nondominated against the matched controls"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    pub fn apply_second_process_reproduction(
        &mut self,
        reference_report_text: &str,
    ) -> Result<(), LlmKernelBakeoffError> {
        let reference_summary = parse_report_reproduction_summary(reference_report_text)?;
        self.second_process_reference_identity = Some(reference_summary.benchmark_identity.clone());
        let override_hold_reason = compare_report_reproduction_summary(self, &reference_summary);
        self.second_process_ready = override_hold_reason.is_none();
        self.acceptance = determine_report_acceptance(
            self.mode,
            &self.host,
            &self.additive_findings,
            &self.axis_alias_checks,
            self.second_process_ready,
        );
        if let (Some(reason), KernelBakeoffAcceptance::Held { reason: current }) =
            (override_hold_reason, &mut self.acceptance)
        {
            if current == SECOND_PROCESS_HOLD_REASON {
                *current = reason;
            }
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum LlmKernelBakeoffError {
    WholeModelQuality(LlmWholeModelQualityError),
    Io(String),
    InvalidSafeTensors(String),
    MissingTensor(String),
    InvalidTensorDtype {
        name: String,
        actual: String,
    },
    InvalidTensorShape {
        name: String,
        expected: Vec<usize>,
        actual: Vec<usize>,
    },
    InvalidTensorDataLength {
        name: String,
        expected: usize,
        actual: usize,
    },
    InvalidSqk1Magic([u8; 4]),
    UnsupportedSqk1Version(u16),
    InvalidSqk1HeaderBytes(usize),
    InvalidSqk1LaneTag(u8),
    InvalidSqk1GroupSize(usize),
    InvalidSqk1RecordCount(usize),
    InvalidSqk1ModelRevision(String),
    InvalidSqk1ModelDigest {
        expected: String,
        actual: String,
    },
    InvalidSqk1ActivationSeed {
        expected: u64,
        actual: u64,
    },
    InvalidSqk1RepresentationTag(u8),
    InvalidSqk1TensorTag(u8),
    NonZeroReservedBytes {
        context: &'static str,
    },
    InvalidSqk1RecordOrder {
        expected_tensor: Sqk1TensorTag,
        expected_representation: Sqk1RepresentationTag,
        actual_tensor: Sqk1TensorTag,
        actual_representation: Sqk1RepresentationTag,
    },
    InvalidSqk1Shape {
        tensor: Sqk1TensorTag,
        rows: usize,
        columns: usize,
        expected_rows: usize,
        expected_columns: usize,
    },
    InvalidSqk1GroupsPerRow {
        actual: usize,
        expected: usize,
    },
    InvalidSqk1OrdinalBytes {
        actual: usize,
        expected: usize,
    },
    InvalidSqk1MetadataValueCount {
        actual: usize,
        expected: usize,
    },
    InvalidSqk1ActivationValueCount {
        actual: usize,
        expected: usize,
    },
    Sqk1UnexpectedEof(&'static str),
    Sqk1InvalidOrdinal {
        index: usize,
        value: u8,
    },
    Sqk1BalancedOrdinalMismatch {
        index: usize,
        expected: u8,
        actual: u8,
    },
    NonFiniteMetadata {
        representation: Sqk1RepresentationTag,
        value_index: usize,
    },
    NonFiniteActivation {
        value_index: usize,
    },
    ActivationMismatch {
        value_index: usize,
        expected_bits: u32,
        actual_bits: u32,
    },
    InvalidUniformMetadata {
        group_index: usize,
        minimum: f32,
        scale: f32,
    },
    InvalidUnrestrictedLevels {
        group_index: usize,
        levels: [f32; 4],
    },
    InvalidAdditiveMetadata {
        group_index: usize,
        midpoint: f32,
        outer_offset: f32,
        inner_offset: f32,
    },
    Sqk1DigestMismatch {
        expected: String,
        actual: String,
    },
    Sqk1TrailingBytes(usize),
    UnsupportedHostTarget(String),
    MissingAvx2,
    MissingSafeVectorBackend,
    InvalidKernelCase(String),
    UnsupportedKernel {
        kernel: KernelId,
        representation: Sqk1RepresentationTag,
    },
    ArithmeticOverflow(&'static str),
    MalformedSerializedReport {
        line_number: usize,
        detail: String,
    },
    MissingSerializedReportField(&'static str),
    InvalidSerializedReportField {
        field: &'static str,
        value: String,
    },
    BenchmarkRejected(String),
}

impl fmt::Display for LlmKernelBakeoffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WholeModelQuality(error) => error.fmt(formatter),
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::InvalidSafeTensors(error) => write!(formatter, "invalid safetensors: {error}"),
            Self::MissingTensor(name) => write!(formatter, "missing tensor {name}"),
            Self::InvalidTensorDtype { name, actual } => {
                write!(formatter, "tensor {name} has dtype {actual}, expected BF16")
            }
            Self::InvalidTensorShape {
                name,
                expected,
                actual,
            } => write!(
                formatter,
                "tensor {name} has shape {actual:?}, expected {expected:?}"
            ),
            Self::InvalidTensorDataLength {
                name,
                expected,
                actual,
            } => write!(
                formatter,
                "tensor {name} has {actual} data bytes, expected {expected}",
            ),
            Self::InvalidSqk1Magic(actual) => {
                write!(
                    formatter,
                    "SQK1 magic was {actual:?}, expected {SQK1_MAGIC:?}"
                )
            }
            Self::UnsupportedSqk1Version(version) => {
                write!(formatter, "SQK1 schema version {version} is unsupported")
            }
            Self::InvalidSqk1HeaderBytes(bytes) => {
                write!(
                    formatter,
                    "SQK1 header is {bytes} bytes, expected {SQK1_FILE_HEADER_BYTES}"
                )
            }
            Self::InvalidSqk1LaneTag(tag) => write!(formatter, "invalid SQK1 lane tag {tag}"),
            Self::InvalidSqk1GroupSize(group_size) => {
                write!(formatter, "SQK1 group size {group_size} is unsupported")
            }
            Self::InvalidSqk1RecordCount(count) => {
                write!(
                    formatter,
                    "SQK1 record count {count} is invalid; expected {SQK1_RECORD_COUNT}"
                )
            }
            Self::InvalidSqk1ModelRevision(actual) => {
                write!(
                    formatter,
                    "SQK1 model revision {actual} does not match {MODEL_REVISION}"
                )
            }
            Self::InvalidSqk1ModelDigest { expected, actual } => write!(
                formatter,
                "SQK1 model digest {actual} does not match {expected}"
            ),
            Self::InvalidSqk1ActivationSeed { expected, actual } => {
                write!(formatter, "SQK1 activation seed {actual} does not match {expected}")
            }
            Self::InvalidSqk1RepresentationTag(tag) => {
                write!(formatter, "invalid SQK1 representation tag {tag}")
            }
            Self::InvalidSqk1TensorTag(tag) => write!(formatter, "invalid SQK1 tensor tag {tag}"),
            Self::NonZeroReservedBytes { context } => {
                write!(formatter, "{context} reserved bytes must be zero")
            }
            Self::InvalidSqk1RecordOrder {
                expected_tensor,
                expected_representation,
                actual_tensor,
                actual_representation,
            } => write!(
                formatter,
                "record order expected {}:{} but found {}:{}",
                expected_tensor.label(),
                expected_representation.label(),
                actual_tensor.label(),
                actual_representation.label()
            ),
            Self::InvalidSqk1Shape {
                tensor,
                rows,
                columns,
                expected_rows,
                expected_columns,
            } => write!(
                formatter,
                "{} shape is {rows}x{columns}, expected {expected_rows}x{expected_columns}",
                tensor.label()
            ),
            Self::InvalidSqk1GroupsPerRow { actual, expected } => {
                write!(formatter, "groups per row {actual} does not match {expected}")
            }
            Self::InvalidSqk1OrdinalBytes { actual, expected } => {
                write!(formatter, "ordinal payload is {actual} bytes, expected {expected}")
            }
            Self::InvalidSqk1MetadataValueCount { actual, expected } => {
                write!(formatter, "metadata value count {actual} does not match {expected}")
            }
            Self::InvalidSqk1ActivationValueCount { actual, expected } => {
                write!(
                    formatter,
                    "activation value count {actual} does not match {expected}"
                )
            }
            Self::Sqk1UnexpectedEof(context) => {
                write!(formatter, "SQK1 input ended early while reading {context}")
            }
            Self::Sqk1InvalidOrdinal { index, value } => {
                write!(formatter, "ordinal {index} has invalid value {value}")
            }
            Self::Sqk1BalancedOrdinalMismatch {
                index,
                expected,
                actual,
            } => write!(
                formatter,
                "balanced ordinal {index} is {actual}, expected {expected}"
            ),
            Self::NonFiniteMetadata {
                representation,
                value_index,
            } => write!(
                formatter,
                "{} metadata value {value_index} is non-finite",
                representation.label()
            ),
            Self::NonFiniteActivation { value_index } => {
                write!(formatter, "activation value {value_index} is non-finite")
            }
            Self::ActivationMismatch {
                value_index,
                expected_bits,
                actual_bits,
            } => write!(
                formatter,
                "activation {value_index} has bits {actual_bits:#010x}, expected {expected_bits:#010x}"
            ),
            Self::InvalidUniformMetadata {
                group_index,
                minimum,
                scale,
            } => write!(
                formatter,
                "uniform metadata group {group_index} is invalid: minimum={minimum:.12e}, scale={scale:.12e}"
            ),
            Self::InvalidUnrestrictedLevels { group_index, levels } => write!(
                formatter,
                "unrestricted levels in group {group_index} are invalid: {levels:?}"
            ),
            Self::InvalidAdditiveMetadata {
                group_index,
                midpoint,
                outer_offset,
                inner_offset,
            } => write!(
                formatter,
                "additive metadata group {group_index} is invalid: midpoint={midpoint:.12e}, outer_offset={outer_offset:.12e}, inner_offset={inner_offset:.12e}"
            ),
            Self::Sqk1DigestMismatch { expected, actual } => {
                write!(formatter, "SQK1 digest {actual} does not match {expected}")
            }
            Self::Sqk1TrailingBytes(bytes) => {
                write!(formatter, "SQK1 input has {bytes} trailing bytes")
            }
            Self::UnsupportedHostTarget(target) => {
                write!(formatter, "host target {target} is unsupported; expected x86_64-pc-windows-msvc")
            }
            Self::MissingAvx2 => write!(formatter, "AVX2 support was not detected on the host"),
            Self::MissingSafeVectorBackend => {
                write!(formatter, "no safe vector backend admitted the requested AVX2 lane")
            }
            Self::InvalidKernelCase(reason) => write!(formatter, "invalid kernel case: {reason}"),
            Self::UnsupportedKernel {
                kernel,
                representation,
            } => write!(
                formatter,
                "{} is unsupported for {}",
                kernel.label(),
                representation.label()
            ),
            Self::ArithmeticOverflow(context) => write!(formatter, "{context} overflowed"),
            Self::MalformedSerializedReport {
                line_number,
                detail,
            } => write!(
                formatter,
                "malformed serialized report at line {line_number}: {detail}"
            ),
            Self::MissingSerializedReportField(field) => {
                write!(formatter, "serialized report is missing field {field}")
            }
            Self::InvalidSerializedReportField { field, value } => {
                write!(formatter, "serialized report field {field} has invalid value {value}")
            }
            Self::BenchmarkRejected(reason) => write!(formatter, "benchmark rejected: {reason}"),
        }
    }
}

impl Error for LlmKernelBakeoffError {}

impl From<LlmWholeModelQualityError> for LlmKernelBakeoffError {
    fn from(error: LlmWholeModelQualityError) -> Self {
        Self::WholeModelQuality(error)
    }
}

pub fn pack_two_bit_ordinals(ordinals: &[u8]) -> Result<Vec<u8>, LlmKernelBakeoffError> {
    if let Some((index, &value)) = ordinals.iter().enumerate().find(|(_, value)| **value > 3) {
        return Err(LlmKernelBakeoffError::Sqk1InvalidOrdinal { index, value });
    }
    let mut packed = Vec::with_capacity(ordinals.len().div_ceil(4));
    for chunk in ordinals.chunks(4) {
        let byte = chunk
            .iter()
            .enumerate()
            .fold(0_u8, |accumulator, (shift, &ordinal)| {
                accumulator | (ordinal << (shift * 2))
            });
        packed.push(byte);
    }
    Ok(packed)
}

fn pack_balanced_ordinals(ordinal_count: usize) -> Vec<u8> {
    let mut packed = vec![0_u8; ordinal_count.div_ceil(4)];
    for index in 0..ordinal_count {
        packed[index / 4] |= [0_u8, 1, 2, 3][index % 4] << ((index % 4) * 2);
    }
    packed
}

fn packed_two_bit_ordinal(packed: &[u8], ordinal_index: usize) -> u8 {
    (packed[ordinal_index / 4] >> ((ordinal_index % 4) * 2)) & 0b11
}

pub fn unpack_two_bit_ordinals(
    packed: &[u8],
    ordinal_count: usize,
) -> Result<Vec<u8>, LlmKernelBakeoffError> {
    let expected_packed = ordinal_count.div_ceil(4);
    if packed.len() != expected_packed {
        return Err(LlmKernelBakeoffError::InvalidKernelCase(format!(
            "packed ordinals have {} bytes, expected {expected_packed}",
            packed.len()
        )));
    }
    let mut ordinals = Vec::with_capacity(ordinal_count);
    for &byte in packed {
        for shift in 0..4 {
            if ordinals.len() == ordinal_count {
                let remaining_mask = match shift {
                    1 => 0b1111_1100,
                    2 => 0b1111_0000,
                    3 => 0b1100_0000,
                    _ => 0,
                };
                if byte & remaining_mask != 0 {
                    return Err(LlmKernelBakeoffError::InvalidKernelCase(
                        "unused packed ordinal bits must be zero".to_owned(),
                    ));
                }
                break;
            }
            ordinals.push((byte >> (shift * 2)) & 0b11);
        }
    }
    Ok(ordinals)
}

pub fn generate_activation_vector(length: usize, seed: u64) -> Vec<f32> {
    let mut state = seed;
    let mut activations = Vec::with_capacity(length);
    for _ in 0..length {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let bits = state.wrapping_mul(ACTIVATION_MULTIPLIER);
        let signed24 = i64::from((bits >> 40) as u32) - (1_i64 << 23);
        activations.push((signed24 as f32) / ACTIVATION_SCALE_DENOMINATOR);
    }
    activations
}

#[allow(clippy::needless_range_loop)]
pub fn reference_owner_output(
    case: &QuantizedKernelCase,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    case.validate()?;
    let ordinals = case.unpack_ordinals()?;
    let groups_per_row = case.groups_per_row()?;
    let mut output = vec![0.0_f32; case.rows];
    for row in 0..case.rows {
        let mut row_sum = 0.0_f32;
        for group in 0..groups_per_row {
            let group_index = row
                .checked_mul(groups_per_row)
                .and_then(|value| value.checked_add(group))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group index"))?;
            let levels = case.levels_for_group(group_index)?;
            let activation_offset = group.checked_mul(case.group_size).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("activation offset"),
            )?;
            let ordinal_offset = row
                .checked_mul(case.columns)
                .and_then(|value| value.checked_add(activation_offset))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("ordinal offset"))?;
            for element in 0..case.group_size {
                let ordinal = ordinals[ordinal_offset + element];
                row_sum +=
                    levels[usize::from(ordinal)] * case.activations[activation_offset + element];
            }
        }
        output[row] = row_sum;
    }
    Ok(output)
}

pub fn execute_kernel_once(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
) -> Result<KernelExecution, LlmKernelBakeoffError> {
    case.validate()?;
    let backend = detect_runtime_backend();
    let output = execute_sample(case, kernel, timing_mode, KernelCacheLane::WarmCache, 1)?.output;
    verify_kernel_output(case, &output)?;
    let resident_input_bytes = resident_input_bytes(case, kernel, timing_mode)?;
    let peak_temporary_bytes = peak_temporary_bytes(case, kernel, timing_mode)?;
    Ok(KernelExecution {
        output_digest: digest_f32s_hex(&output),
        output,
        resident_input_bytes,
        peak_temporary_bytes,
        alias_of: kernel.alias_of(),
        backend,
    })
}

fn prepare_kernel_state(
    case: &QuantizedKernelCase,
    kernel: KernelId,
) -> Result<PreparedKernelState, LlmKernelBakeoffError> {
    KernelPreparationOwnership::for_kernel(kernel).prepare(case)
}

pub fn generate_sqk1_artifact(
    repo_root: &Path,
    artifact_id: Sqk1ArtifactId,
) -> Result<GeneratedSqk1Artifact, LlmKernelBakeoffError> {
    let started = Instant::now();
    let config_bytes = read_verified_artifact(repo_root, "config.json")?;
    let config = FrozenLlamaConfig::from_json_bytes(&config_bytes)?;
    config.validate_pinned_spec()?;
    let required_specs = frozen_kernel_tensor_specs(&config)?;
    let weights_bytes = read_verified_artifact(repo_root, "model.safetensors")?;
    let tensors = SafeTensors::deserialize(&weights_bytes)
        .map_err(|error| LlmKernelBakeoffError::InvalidSafeTensors(error.to_string()))?;
    let stable_generation_bytes = config_bytes.len().checked_add(weights_bytes.len()).ok_or(
        LlmKernelBakeoffError::ArithmeticOverflow("artifact stable generation bytes"),
    )?;
    let mut peak_temporary_bytes = stable_generation_bytes;
    let mut records = Vec::with_capacity(SQK1_RECORD_COUNT);

    for tensor in Sqk1TensorTag::ALL {
        let _expected_spec = required_specs
            .iter()
            .find(|spec| spec.name == tensor.tensor_name())
            .ok_or_else(|| LlmKernelBakeoffError::MissingTensor(tensor.tensor_name().to_owned()))?;
        let values = load_frozen_tensor_values(&tensors, tensor)?;
        let values_bytes = values.len().checked_mul(std::mem::size_of::<f32>()).ok_or(
            LlmKernelBakeoffError::ArithmeticOverflow("tensor value bytes"),
        )?;
        peak_temporary_bytes = peak_temporary_bytes.max(artifact_generation_peak_bytes(
            stable_generation_bytes,
            artifact_records_payload_bytes(&records),
            0,
            values_bytes,
        )?);
        for representation in Sqk1RepresentationTag::ALL {
            let (ordinals, metadata) = quantize_tensor_case(
                &values,
                tensor.rows(),
                tensor.columns(),
                artifact_id.group_size,
                representation,
            )?;
            let ordinals_bytes = ordinals.len();
            let packed_ordinals = if artifact_id.lane == Sqk1Lane::Balanced {
                pack_balanced_ordinals(ordinals.len())
            } else {
                pack_two_bit_ordinals(&ordinals)?
            };
            let activations =
                generate_activation_vector(tensor.columns(), artifact_id.activation_seed());
            let metadata_bytes = metadata
                .len()
                .checked_mul(std::mem::size_of::<f32>())
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("metadata bytes"))?;
            let activations_bytes = activations
                .len()
                .checked_mul(std::mem::size_of::<f32>())
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "activation bytes",
                ))?;
            let current_case_bytes = packed_ordinals
                .len()
                .checked_add(metadata_bytes)
                .and_then(|subtotal| subtotal.checked_add(activations_bytes))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "artifact current case bytes",
                ))?;
            peak_temporary_bytes = peak_temporary_bytes.max(artifact_generation_peak_bytes(
                stable_generation_bytes,
                artifact_records_payload_bytes(&records),
                current_case_bytes,
                values_bytes.checked_add(ordinals_bytes).ok_or(
                    LlmKernelBakeoffError::ArithmeticOverflow("artifact scratch bytes"),
                )?,
            )?);
            let case = QuantizedKernelCase {
                representation,
                rows: tensor.rows(),
                columns: tensor.columns(),
                group_size: artifact_id.group_size,
                packed_ordinals,
                metadata,
                activations,
            };
            case.validate()?;
            records.push(Sqk1ArtifactRecord { tensor, case });
            peak_temporary_bytes = peak_temporary_bytes.max(artifact_generation_peak_bytes(
                stable_generation_bytes,
                artifact_records_payload_bytes(&records),
                0,
                values_bytes,
            )?);
        }
    }

    let artifact = Sqk1Artifact {
        artifact_id,
        model_revision: MODEL_REVISION.to_owned(),
        model_sha256: expected_model_sha256_bytes()?,
        records,
    };
    let bytes = write_sqk1_artifact(&artifact)?;
    let digest = sha256_hex(&bytes);
    let parsed = parse_sqk1_artifact(&bytes, Sqk1TargetValidation::IgnoreHostFeatures)?;
    if parsed != artifact {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "generated SQK1 artifact did not round-trip exactly".to_owned(),
        ));
    }
    let relative_path = artifact_id.relative_path();
    Ok(GeneratedSqk1Artifact {
        artifact,
        bytes,
        report: ArtifactGenerationReport {
            artifact_id,
            relative_path,
            bytes: parsed.records.iter().fold(
                SQK1_FILE_HEADER_BYTES + SQK1_TRAILING_DIGEST_BYTES,
                |accumulator, record| {
                    accumulator + SQK1_RECORD_HEADER_BYTES + record.case.canonical_input_bytes()
                },
            ),
            sha256: digest,
            generation_wall_time_ns: duration_ns(started.elapsed().as_nanos())?,
            peak_temporary_bytes,
        },
    })
}

pub fn write_sqk1_artifact(artifact: &Sqk1Artifact) -> Result<Vec<u8>, LlmKernelBakeoffError> {
    artifact.validate_frozen(Sqk1TargetValidation::IgnoreHostFeatures)?;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&SQK1_MAGIC);
    bytes.extend_from_slice(&SQK1_SCHEMA_VERSION.to_le_bytes());
    bytes.extend_from_slice(&(SQK1_FILE_HEADER_BYTES as u16).to_le_bytes());
    bytes.push(artifact.artifact_id.lane.tag());
    bytes.extend_from_slice(&[0_u8; 3]);
    bytes.extend_from_slice(
        &u32::try_from(artifact.artifact_id.group_size)
            .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("group size to u32"))?
            .to_le_bytes(),
    );
    bytes.extend_from_slice(
        &u32::try_from(SQK1_RECORD_COUNT)
            .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("record count to u32"))?
            .to_le_bytes(),
    );
    bytes.extend_from_slice(artifact.model_revision.as_bytes());
    bytes.extend_from_slice(&artifact.model_sha256);
    bytes.extend_from_slice(&artifact.artifact_id.activation_seed().to_le_bytes());
    for record in &artifact.records {
        let groups_per_row = record.case.groups_per_row()?;
        let metadata_count = record.case.metadata.len();
        bytes.push(record.case.representation.tag());
        bytes.push(record.tensor.tag());
        bytes.extend_from_slice(&[0_u8; 2]);
        bytes.extend_from_slice(
            &u32::try_from(record.case.rows)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("rows to u32"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u32::try_from(record.case.columns)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("columns to u32"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u32::try_from(groups_per_row)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("groups per row to u32"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u64::try_from(record.case.packed_ordinals.len())
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("ordinals bytes to u64"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u64::try_from(metadata_count)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("metadata values to u64"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u64::try_from(record.case.activations.len())
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("activations to u64"))?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(&record.case.packed_ordinals);
        for &value in &record.case.metadata {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        for &value in &record.case.activations {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
    }
    let digest = Sha256::digest(&bytes);
    bytes.extend_from_slice(digest.as_slice());
    Ok(bytes)
}

pub fn parse_sqk1_artifact(
    bytes: &[u8],
    target_validation: Sqk1TargetValidation,
) -> Result<Sqk1Artifact, LlmKernelBakeoffError> {
    let minimum_len = SQK1_FILE_HEADER_BYTES + SQK1_TRAILING_DIGEST_BYTES;
    if bytes.len() < minimum_len {
        return Err(LlmKernelBakeoffError::Sqk1UnexpectedEof("file header"));
    }
    if bytes[..4] != SQK1_MAGIC {
        let mut actual = [0_u8; 4];
        actual.copy_from_slice(&bytes[..4]);
        return Err(LlmKernelBakeoffError::InvalidSqk1Magic(actual));
    }
    let version = usize::from(read_u16_le(bytes, 4, "schema version")?);
    if version != usize::from(SQK1_SCHEMA_VERSION) {
        return Err(LlmKernelBakeoffError::UnsupportedSqk1Version(
            version as u16,
        ));
    }
    let header_bytes = usize::from(read_u16_le(bytes, 6, "header byte count")?);
    if header_bytes != SQK1_FILE_HEADER_BYTES {
        return Err(LlmKernelBakeoffError::InvalidSqk1HeaderBytes(header_bytes));
    }
    let lane = Sqk1Lane::from_tag(bytes[8])?;
    if bytes[9..12] != [0_u8; 3] {
        return Err(LlmKernelBakeoffError::NonZeroReservedBytes {
            context: "file header",
        });
    }
    let group_size = usize::try_from(read_u32_le(bytes, 12, "group size")?)
        .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("group size to usize"))?;
    let artifact_id = Sqk1ArtifactId::new(lane, group_size)?;
    let record_count = usize::try_from(read_u32_le(bytes, 16, "record count")?)
        .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("record count to usize"))?;
    if record_count != SQK1_RECORD_COUNT {
        return Err(LlmKernelBakeoffError::InvalidSqk1RecordCount(record_count));
    }
    let model_revision_bytes = take_bytes(bytes, 20, 40, "model revision")?;
    let model_revision = std::str::from_utf8(model_revision_bytes)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?
        .to_owned();
    let mut model_sha256 = [0_u8; 32];
    model_sha256.copy_from_slice(take_bytes(bytes, 60, 32, "model digest")?);
    let activation_seed = read_u64_le(bytes, 92, "activation seed")?;
    if activation_seed != artifact_id.activation_seed() {
        return Err(LlmKernelBakeoffError::InvalidSqk1ActivationSeed {
            expected: artifact_id.activation_seed(),
            actual: activation_seed,
        });
    }
    let mut offset = SQK1_FILE_HEADER_BYTES;
    let mut records = Vec::with_capacity(SQK1_RECORD_COUNT);
    for expected_tensor in Sqk1TensorTag::ALL {
        for expected_representation in Sqk1RepresentationTag::ALL {
            let header = take_bytes(bytes, offset, SQK1_RECORD_HEADER_BYTES, "record header")?;
            let representation = Sqk1RepresentationTag::from_tag(header[0])?;
            let tensor = Sqk1TensorTag::from_tag(header[1])?;
            if header[2..4] != [0_u8; 2] {
                return Err(LlmKernelBakeoffError::NonZeroReservedBytes {
                    context: "record header",
                });
            }
            if tensor != expected_tensor || representation != expected_representation {
                return Err(LlmKernelBakeoffError::InvalidSqk1RecordOrder {
                    expected_tensor,
                    expected_representation,
                    actual_tensor: tensor,
                    actual_representation: representation,
                });
            }
            let rows = usize::try_from(read_u32_le(header, 4, "record rows")?)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("record rows to usize"))?;
            let columns =
                usize::try_from(read_u32_le(header, 8, "record columns")?).map_err(|_| {
                    LlmKernelBakeoffError::ArithmeticOverflow("record columns to usize")
                })?;
            if rows != tensor.rows() || columns != tensor.columns() {
                return Err(LlmKernelBakeoffError::InvalidSqk1Shape {
                    tensor,
                    rows,
                    columns,
                    expected_rows: tensor.rows(),
                    expected_columns: tensor.columns(),
                });
            }
            let groups_per_row = usize::try_from(read_u32_le(header, 12, "groups per row")?)
                .map_err(|_| {
                    LlmKernelBakeoffError::ArithmeticOverflow("groups per row to usize")
                })?;
            let expected_groups_per_row = columns / artifact_id.group_size;
            if groups_per_row != expected_groups_per_row {
                return Err(LlmKernelBakeoffError::InvalidSqk1GroupsPerRow {
                    actual: groups_per_row,
                    expected: expected_groups_per_row,
                });
            }
            let ordinal_bytes = usize::try_from(read_u64_le(header, 16, "ordinal payload bytes")?)
                .map_err(|_| {
                    LlmKernelBakeoffError::ArithmeticOverflow("ordinal payload bytes to usize")
                })?;
            let expected_ordinal_bytes = rows
                .checked_mul(columns)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "record weight count",
                ))?
                .div_ceil(4);
            if ordinal_bytes != expected_ordinal_bytes {
                return Err(LlmKernelBakeoffError::InvalidSqk1OrdinalBytes {
                    actual: ordinal_bytes,
                    expected: expected_ordinal_bytes,
                });
            }
            let metadata_count = usize::try_from(read_u64_le(header, 24, "metadata value count")?)
                .map_err(|_| {
                    LlmKernelBakeoffError::ArithmeticOverflow("metadata value count to usize")
                })?;
            let expected_metadata_count = rows
                .checked_mul(groups_per_row)
                .and_then(|value| value.checked_mul(representation.metadata_values_per_group()))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "metadata value count",
                ))?;
            if metadata_count != expected_metadata_count {
                return Err(LlmKernelBakeoffError::InvalidSqk1MetadataValueCount {
                    actual: metadata_count,
                    expected: expected_metadata_count,
                });
            }
            let activation_count =
                usize::try_from(read_u64_le(header, 32, "activation value count")?).map_err(
                    |_| LlmKernelBakeoffError::ArithmeticOverflow("activation values to usize"),
                )?;
            if activation_count != columns {
                return Err(LlmKernelBakeoffError::InvalidSqk1ActivationValueCount {
                    actual: activation_count,
                    expected: columns,
                });
            }
            offset = offset.checked_add(SQK1_RECORD_HEADER_BYTES).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("record payload offset"),
            )?;
            let packed_ordinals =
                take_bytes(bytes, offset, ordinal_bytes, "record ordinals")?.to_vec();
            offset = offset
                .checked_add(ordinal_bytes)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("metadata offset"))?;
            let mut metadata = Vec::with_capacity(metadata_count);
            for value_index in 0..metadata_count {
                let bits = read_u32_le(bytes, offset, "metadata value")?;
                metadata.push(f32::from_bits(bits));
                offset = offset
                    .checked_add(4)
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                        "metadata read offset",
                    ))?;
                let _ = value_index;
            }
            let mut activations = Vec::with_capacity(activation_count);
            for _ in 0..activation_count {
                let bits = read_u32_le(bytes, offset, "activation value")?;
                activations.push(f32::from_bits(bits));
                offset = offset
                    .checked_add(4)
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                        "activation read offset",
                    ))?;
            }
            let case = QuantizedKernelCase {
                representation,
                rows,
                columns,
                group_size: artifact_id.group_size,
                packed_ordinals,
                metadata,
                activations,
            };
            records.push(Sqk1ArtifactRecord { tensor, case });
        }
    }
    let digest_offset = offset;
    let actual_digest = take_bytes(
        bytes,
        digest_offset,
        SQK1_TRAILING_DIGEST_BYTES,
        "trailing digest",
    )?;
    let expected_digest = Sha256::digest(&bytes[..digest_offset]);
    if actual_digest != expected_digest.as_slice() {
        return Err(LlmKernelBakeoffError::Sqk1DigestMismatch {
            expected: hex_bytes(expected_digest.as_slice()),
            actual: hex_bytes(actual_digest),
        });
    }
    offset = offset.checked_add(SQK1_TRAILING_DIGEST_BYTES).ok_or(
        LlmKernelBakeoffError::ArithmeticOverflow("post-digest offset"),
    )?;
    if offset != bytes.len() {
        return Err(LlmKernelBakeoffError::Sqk1TrailingBytes(
            bytes.len() - offset,
        ));
    }
    let artifact = Sqk1Artifact {
        artifact_id,
        model_revision,
        model_sha256,
        records,
    };
    artifact.validate_frozen(target_validation)?;
    Ok(artifact)
}

pub fn determine_report_acceptance(
    mode: KernelBakeoffMode,
    host: &HostEnvironment,
    additive_findings: &[MatchedAdditiveFinding],
    axis_alias_checks: &[AxisAliasCheck],
    second_process_ready: bool,
) -> KernelBakeoffAcceptance {
    if !mode.allows_admission() {
        return KernelBakeoffAcceptance::Held {
            reason: "quick diagnostic mode is bounded and cannot admit a result".to_owned(),
        };
    }
    if !host.release_profile {
        return KernelBakeoffAcceptance::Held {
            reason: "accepted mode requires a release-profile build".to_owned(),
        };
    }
    if !host.runtime_backend.is_vectorized() {
        return KernelBakeoffAcceptance::Held {
            reason: "accepted mode requires the safe vector backend".to_owned(),
        };
    }
    if axis_alias_checks
        .iter()
        .any(|check| !axis_alias_check_passes(check))
    {
        return KernelBakeoffAcceptance::Held {
            reason: "AXIS-ADD and PACKED-BITPLANE-ADD diverged".to_owned(),
        };
    }
    if additive_findings
        .iter()
        .all(|finding| !finding.nondominated_against_controls)
    {
        return KernelBakeoffAcceptance::Held {
            reason: "no additive kernel remained nondominated against the matched controls"
                .to_owned(),
        };
    }
    if !second_process_ready {
        return KernelBakeoffAcceptance::Held {
            reason: SECOND_PROCESS_HOLD_REASON.to_owned(),
        };
    }
    KernelBakeoffAcceptance::Accepted
}

pub fn run_llm_kernel_bakeoff(
    repo_root: &Path,
    mode: KernelBakeoffMode,
) -> Result<KernelBakeoffReport, LlmKernelBakeoffError> {
    let mut host = gather_host_environment()?;
    host.runtime_backend = validate_safe_vector_backend()?;
    pin_benchmark_thread(&mut host);
    let source_build_identity = source_build_identity(repo_root)?;
    let executable_sha256 = current_executable_sha256()?;
    let build_configuration = normalized_build_configuration();
    let cargo_lock_sha256 = cargo_lock_sha256(repo_root)?;
    let mut generated = Vec::with_capacity(Sqk1ArtifactId::ALL.len());
    for artifact_id in Sqk1ArtifactId::ALL {
        let generated_artifact = generate_sqk1_artifact(repo_root, artifact_id)?;
        persist_generated_artifact(repo_root, &generated_artifact)?;
        generated.push(generated_artifact);
    }

    let mut parsed_artifacts = Vec::with_capacity(generated.len());
    for generated_artifact in &generated {
        parsed_artifacts.push(parse_sqk1_artifact(
            &generated_artifact.bytes,
            Sqk1TargetValidation::RequireSafeVectorBackend,
        )?);
    }

    let mut work_items = build_benchmark_work_items(mode, &parsed_artifacts);
    shuffle_work_items(&mut work_items, mode.random_seed());
    let mut measurements = Vec::with_capacity(work_items.len());
    for work_item in &work_items {
        let artifact = &parsed_artifacts[work_item.artifact_index];
        let record = &artifact.records[work_item.record_index];
        measurements.push(measure_kernel(
            work_item.descriptor(artifact, record),
            &record.case,
            work_item.timing_mode,
            work_item.cache_lane,
            mode,
        )?);
    }
    apply_materialization_break_even(&mut measurements);
    append_axis_alias_measurements(&mut measurements);
    let additive_findings = compute_additive_findings(&measurements)?;
    let axis_alias_checks = compute_axis_alias_checks(&measurements)?;
    let acceptance =
        determine_report_acceptance(mode, &host, &additive_findings, &axis_alias_checks, false);
    let artifacts = generated
        .iter()
        .map(|artifact| artifact.report.clone())
        .collect::<Vec<_>>();
    let benchmark_identity = benchmark_identity(
        mode,
        &host,
        &artifacts,
        &measurements,
        BenchmarkIdentityInputs {
            tool_version: env!("CARGO_PKG_VERSION"),
            source_build_identity: &source_build_identity,
            executable_sha256: &executable_sha256,
            build_configuration: &build_configuration,
            cargo_lock_sha256: &cargo_lock_sha256,
        },
    )?;
    Ok(KernelBakeoffReport {
        schema: LLM_KERNEL_BAKEOFF_SCHEMA_VERSION,
        tool_version: env!("CARGO_PKG_VERSION"),
        source_build_identity,
        executable_sha256,
        build_configuration,
        cargo_lock_sha256,
        mode,
        acceptance,
        benchmark_identity,
        randomized_order_seed: mode.random_seed(),
        benchmark_threads: 1,
        warmup_passes: 1,
        required_sample_ns: mode.target_sample_ns(),
        cache_thrash_bytes: CACHE_THRASH_BYTES,
        host,
        artifacts,
        measurements,
        additive_findings,
        axis_alias_checks,
        second_process_ready: false,
        second_process_reference_identity: None,
    })
}

pub fn serialize_llm_kernel_bakeoff_report(
    report: &KernelBakeoffReport,
) -> Result<String, LlmKernelBakeoffError> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "tool_version={}", report.tool_version)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "source_build_identity={}",
        report.source_build_identity
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "executable_sha256={}", report.executable_sha256)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "build_configuration={}",
        encode_value(&report.build_configuration)
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "cargo_lock_sha256={}", report.cargo_lock_sha256)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "mode={}", report.mode.label())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "report_acceptance={}",
        match &report.acceptance {
            KernelBakeoffAcceptance::Accepted => "accepted",
            KernelBakeoffAcceptance::Held { .. } => "held",
        }
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    if let KernelBakeoffAcceptance::Held { reason } = &report.acceptance {
        writeln!(output, "report_hold_reason={reason}")
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    writeln!(output, "benchmark_identity={}", report.benchmark_identity)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "randomized_order_seed={:#018x}",
        report.randomized_order_seed
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "benchmark_threads={}", report.benchmark_threads)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "warmup_passes={}", report.warmup_passes)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "required_sample_ns={}", report.required_sample_ns)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "cache_thrash_bytes={}", report.cache_thrash_bytes)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "target_triple={}", report.host.target_triple)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "target_arch={}", report.host.target_arch)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "target_os={}", report.host.target_os)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "target_env={}", report.host.target_env)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "rustc_version={}",
        encode_value(&report.host.rustc_version)
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "processor_identifier={}",
        encode_value(&report.host.processor_identifier)
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "available_parallelism={}",
        report.host.available_parallelism
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "logical_processor_count={}",
        report.host.logical_processor_count
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "detected_features={}",
        encode_value(&report.host.detected_feature_labels.join(","))
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "runtime_backend={}",
        encode_value(report.host.runtime_backend.label())
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "power_policy={}",
        encode_value(&report.host.power_policy)
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "release_profile={}", report.host.release_profile)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        output,
        "thread_affinity_pinned={}",
        report.host.thread_affinity_pinned
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    if let Some(core) = report.host.pinned_logical_core {
        writeln!(output, "pinned_logical_core={core}")
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    writeln!(
        output,
        "second_process_ready={}",
        report.second_process_ready
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    if let Some(reference_identity) = &report.second_process_reference_identity {
        writeln!(
            output,
            "second_process_reference_identity={reference_identity}"
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    writeln!(output, "k5_quality_boundary=two-bit quality remains poor; additive perplexity was 10.81x and 15.47x the BF16 owner")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;

    for artifact in &report.artifacts {
        writeln!(output, "[artifact={}]", artifact.artifact_id.file_name())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "relative_path={}",
            encode_value(&artifact.relative_path)
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "bytes={}", artifact.bytes)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "sha256={}", artifact.sha256)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "generation_wall_time_ns={}",
            artifact.generation_wall_time_ns
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "peak_temporary_bytes={}",
            artifact.peak_temporary_bytes
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }

    for measurement in &report.measurements {
        writeln!(
            output,
            "[measurement={}]",
            encode_value(&measurement.descriptor.label())
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "timing_mode={}", measurement.timing_mode.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "cache_lane={}", measurement.cache_lane.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "sample_count={}", measurement.sample_count)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "iterations_per_sample={}",
            measurement.iterations_per_sample
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "resident_input_bytes={}",
            measurement.resident_input_bytes
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "peak_temporary_bytes={}",
            measurement.peak_temporary_bytes
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "output_bytes={}", measurement.output_bytes)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "warmup_output_digest={}",
            measurement.warmup_output_digest
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "retained_output_digest={}",
            measurement.retained_output_digest
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "correctness_tolerance_abs={:.12e}",
            measurement.correctness_tolerance_abs
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "correctness_tolerance_rel={:.12e}",
            measurement.correctness_tolerance_rel
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "runtime_backend={}",
            encode_value(measurement.backend.label())
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        if let Some(alias_of) = measurement.alias_of {
            writeln!(output, "alias_of={}", alias_of.label())
                .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        }
        write_summary_u64(&mut output, "preparation_ns", &measurement.preparation_ns)?;
        write_summary_u64(&mut output, "execution_ns", &measurement.execution_ns)?;
        write_summary_u64(
            &mut output,
            "total_latency_ns",
            &measurement.total_latency_ns,
        )?;
        write_summary_f64(
            &mut output,
            "vectors_per_second",
            &measurement.vectors_per_second,
        )?;
        write_summary_f64(
            &mut output,
            "source_weights_per_second",
            &measurement.source_weights_per_second,
        )?;
        write_summary_f64(
            &mut output,
            "effective_bytes_per_second",
            &measurement.effective_bytes_per_second,
        )?;
        if let Some(break_even) = measurement.materialization_break_even_calls {
            writeln!(output, "materialization_break_even_calls={break_even:.12e}")
                .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        }
    }

    for finding in &report.additive_findings {
        writeln!(
            output,
            "[additive-finding={}]",
            encode_value(&finding.candidate.label())
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "timing_mode={}", finding.timing_mode.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "cache_lane={}", finding.cache_lane.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "nondominated_against_controls={}",
            finding.nondominated_against_controls
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        for comparison in &finding.comparisons {
            writeln!(
                output,
                "comparison:{}:{}:noise={:.12e}:candidate_dominates={}:control_dominates={}",
                comparison.candidate.kernel.label(),
                comparison.control.kernel.label(),
                comparison.noise_fraction,
                comparison.candidate_dominates_control,
                comparison.control_dominates_candidate
            )
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        }
    }

    for alias_check in &report.axis_alias_checks {
        writeln!(
            output,
            "[axis-alias={}]",
            encode_value(&alias_check.axis_descriptor.label())
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "timing_mode={}", alias_check.timing_mode.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "cache_lane={}", alias_check.cache_lane.label())
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "shared_implementation={}",
            alias_check.shared_implementation
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(output, "digests_match={}", alias_check.digests_match)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "resident_input_bytes_match={}",
            alias_check.resident_input_bytes_match
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "peak_temporary_bytes_match={}",
            alias_check.peak_temporary_bytes_match
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "latency_tie_within_noise={}",
            alias_check.latency_tie_within_noise
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        writeln!(
            output,
            "throughput_tie_within_noise={}",
            alias_check.throughput_tie_within_noise
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    Ok(output)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ComparisonDirection {
    CandidateDominates,
    ControlDominates,
    Tie,
}

impl ComparisonDirection {
    fn from_flags(
        candidate_dominates_control: bool,
        control_dominates_candidate: bool,
    ) -> Result<Self, LlmKernelBakeoffError> {
        match (candidate_dominates_control, control_dominates_candidate) {
            (true, false) => Ok(Self::CandidateDominates),
            (false, true) => Ok(Self::ControlDominates),
            (false, false) => Ok(Self::Tie),
            (true, true) => Err(LlmKernelBakeoffError::BenchmarkRejected(
                "comparison direction cannot favor both kernels".to_owned(),
            )),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::CandidateDominates => "candidate-dominates",
            Self::ControlDominates => "control-dominates",
            Self::Tie => "tie",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdditiveFindingSummary {
    candidate: KernelCaseDescriptor,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    nondominated_against_controls: bool,
    comparison_directions: BTreeMap<KernelId, ComparisonDirection>,
}

impl AdditiveFindingSummary {
    fn key(&self) -> String {
        format!(
            "{}|{}|{}",
            self.candidate.label(),
            self.timing_mode.label(),
            self.cache_lane.label()
        )
    }

    fn from_finding(finding: &MatchedAdditiveFinding) -> Self {
        Self {
            candidate: finding.candidate.clone(),
            timing_mode: finding.timing_mode,
            cache_lane: finding.cache_lane,
            nondominated_against_controls: finding.nondominated_against_controls,
            comparison_directions: finding
                .comparisons
                .iter()
                .map(|comparison| {
                    (
                        comparison.control.kernel,
                        ComparisonDirection::from_flags(
                            comparison.candidate_dominates_control,
                            comparison.control_dominates_candidate,
                        )
                        .expect("comparison directions are constructed consistently"),
                    )
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ReportReproductionSummary {
    tool_version: String,
    source_build_identity: String,
    executable_sha256: String,
    build_configuration: String,
    cargo_lock_sha256: String,
    mode: KernelBakeoffMode,
    report_acceptance: SerializedReportAcceptance,
    report_hold_reason: Option<String>,
    benchmark_identity: String,
    randomized_order_seed: u64,
    benchmark_threads: usize,
    warmup_passes: usize,
    required_sample_ns: u64,
    cache_thrash_bytes: usize,
    host: HostIdentitySummary,
    artifacts: BTreeMap<String, ArtifactIdentitySummary>,
    measurements: BTreeMap<String, KernelMeasurement>,
    additive_findings: BTreeMap<String, AdditiveFindingSummary>,
    axis_alias_checks: BTreeMap<String, AxisAliasSummary>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SerializedReportAcceptance {
    Accepted,
    Held,
}

impl SerializedReportAcceptance {
    fn from_label(value: &str) -> Result<Self, LlmKernelBakeoffError> {
        match value {
            "accepted" => Ok(Self::Accepted),
            "held" => Ok(Self::Held),
            _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "report_acceptance",
                value: value.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct HostIdentitySummary {
    target_triple: String,
    target_arch: String,
    target_os: String,
    target_env: String,
    rustc_version: String,
    processor_identifier: String,
    available_parallelism: usize,
    logical_processor_count: usize,
    detected_feature_labels: Vec<String>,
    runtime_backend: String,
    power_policy: String,
    release_profile: bool,
    thread_affinity_pinned: bool,
    pinned_logical_core: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ArtifactIdentitySummary {
    artifact_id: Sqk1ArtifactId,
    bytes: usize,
    sha256: String,
}

impl ArtifactIdentitySummary {
    fn key(&self) -> String {
        self.artifact_id.file_name()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct MeasurementIdentitySummary {
    descriptor: KernelCaseDescriptor,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    sample_count: usize,
    resident_input_bytes: usize,
    peak_temporary_bytes: usize,
    output_bytes: usize,
    warmup_output_digest: String,
    retained_output_digest: String,
    alias_of: Option<KernelId>,
    runtime_backend: String,
}

impl MeasurementIdentitySummary {
    fn from_measurement(measurement: &KernelMeasurement) -> Self {
        Self {
            descriptor: measurement.descriptor.clone(),
            timing_mode: measurement.timing_mode,
            cache_lane: measurement.cache_lane,
            sample_count: measurement.sample_count,
            resident_input_bytes: measurement.resident_input_bytes,
            peak_temporary_bytes: measurement.peak_temporary_bytes,
            output_bytes: measurement.output_bytes,
            warmup_output_digest: measurement.warmup_output_digest.clone(),
            retained_output_digest: measurement.retained_output_digest.clone(),
            alias_of: measurement.alias_of,
            runtime_backend: measurement.backend.label().to_owned(),
        }
    }

    fn key(&self) -> String {
        format!(
            "{}|{}|{}",
            self.descriptor.label(),
            self.timing_mode.label(),
            self.cache_lane.label()
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AxisAliasSummary {
    packed_descriptor: KernelCaseDescriptor,
    axis_descriptor: KernelCaseDescriptor,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    shared_implementation: bool,
    digests_match: bool,
    resident_input_bytes_match: bool,
    peak_temporary_bytes_match: bool,
    latency_tie_within_noise: bool,
    throughput_tie_within_noise: bool,
}

impl AxisAliasSummary {
    fn key(&self) -> String {
        format!(
            "{}|{}|{}",
            self.axis_descriptor.label(),
            self.timing_mode.label(),
            self.cache_lane.label()
        )
    }

    fn from_check(check: &AxisAliasCheck) -> Self {
        Self {
            packed_descriptor: check.packed_descriptor.clone(),
            axis_descriptor: check.axis_descriptor.clone(),
            timing_mode: check.timing_mode,
            cache_lane: check.cache_lane,
            shared_implementation: check.shared_implementation,
            digests_match: check.digests_match,
            resident_input_bytes_match: check.resident_input_bytes_match,
            peak_temporary_bytes_match: check.peak_temporary_bytes_match,
            latency_tie_within_noise: check.latency_tie_within_noise,
            throughput_tie_within_noise: check.throughput_tie_within_noise,
        }
    }
}

#[derive(Clone, Debug)]
struct SerializedAdditiveComparison {
    control: KernelId,
    noise_fraction: f64,
    direction: ComparisonDirection,
}

#[derive(Clone, Debug)]
struct SerializedAdditiveFindingSummary {
    candidate: KernelCaseDescriptor,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    nondominated_against_controls: bool,
    comparisons: BTreeMap<KernelId, SerializedAdditiveComparison>,
}

impl SerializedAdditiveFindingSummary {
    fn key(&self) -> String {
        format!(
            "{}|{}|{}",
            self.candidate.label(),
            self.timing_mode.label(),
            self.cache_lane.label()
        )
    }
}

struct ArtifactIdentitySummaryBuilder {
    artifact_id: Sqk1ArtifactId,
    bytes: Option<usize>,
    sha256: Option<String>,
}

impl ArtifactIdentitySummaryBuilder {
    fn new(artifact_id: Sqk1ArtifactId) -> Self {
        Self {
            artifact_id,
            bytes: None,
            sha256: None,
        }
    }

    fn finish(self) -> Result<ArtifactIdentitySummary, LlmKernelBakeoffError> {
        Ok(ArtifactIdentitySummary {
            artifact_id: self.artifact_id,
            bytes: self
                .bytes
                .ok_or(LlmKernelBakeoffError::MissingSerializedReportField("bytes"))?,
            sha256: self
                .sha256
                .ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
                    "sha256",
                ))?,
        })
    }
}

#[derive(Default)]
struct DistributionSummaryU64Builder {
    median: Option<u64>,
    p5: Option<u64>,
    p95: Option<u64>,
    minimum: Option<u64>,
    mad: Option<u64>,
}

impl DistributionSummaryU64Builder {
    fn set(
        &mut self,
        prefix: &str,
        suffix: &str,
        value: u64,
        line_number: usize,
    ) -> Result<(), LlmKernelBakeoffError> {
        match suffix {
            "median" => set_optional_field_dynamic(
                &mut self.median,
                value,
                &format!("{prefix}_median"),
                line_number,
            ),
            "p5" => set_optional_field_dynamic(
                &mut self.p5,
                value,
                &format!("{prefix}_p5"),
                line_number,
            ),
            "p95" => set_optional_field_dynamic(
                &mut self.p95,
                value,
                &format!("{prefix}_p95"),
                line_number,
            ),
            "minimum" => set_optional_field_dynamic(
                &mut self.minimum,
                value,
                &format!("{prefix}_minimum"),
                line_number,
            ),
            "mad" => set_optional_field_dynamic(
                &mut self.mad,
                value,
                &format!("{prefix}_mad"),
                line_number,
            ),
            _ => Ok(()),
        }
    }

    fn finish(
        self,
        prefix: &str,
        sample_count: usize,
        line_number: usize,
    ) -> Result<DistributionSummaryU64, LlmKernelBakeoffError> {
        Ok(DistributionSummaryU64 {
            sample_count,
            median: self.median.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_median"), line_number)
            })?,
            p5: self.p5.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_p5"), line_number)
            })?,
            p95: self.p95.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_p95"), line_number)
            })?,
            minimum: self.minimum.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_minimum"), line_number)
            })?,
            mad: self.mad.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_mad"), line_number)
            })?,
        })
    }
}

#[derive(Default)]
struct DistributionSummaryF64Builder {
    median: Option<f64>,
    p5: Option<f64>,
    p95: Option<f64>,
    minimum: Option<f64>,
    mad: Option<f64>,
}

impl DistributionSummaryF64Builder {
    fn set(
        &mut self,
        prefix: &str,
        suffix: &str,
        value: f64,
        line_number: usize,
    ) -> Result<(), LlmKernelBakeoffError> {
        match suffix {
            "median" => set_optional_field_dynamic(
                &mut self.median,
                value,
                &format!("{prefix}_median"),
                line_number,
            ),
            "p5" => set_optional_field_dynamic(
                &mut self.p5,
                value,
                &format!("{prefix}_p5"),
                line_number,
            ),
            "p95" => set_optional_field_dynamic(
                &mut self.p95,
                value,
                &format!("{prefix}_p95"),
                line_number,
            ),
            "minimum" => set_optional_field_dynamic(
                &mut self.minimum,
                value,
                &format!("{prefix}_minimum"),
                line_number,
            ),
            "mad" => set_optional_field_dynamic(
                &mut self.mad,
                value,
                &format!("{prefix}_mad"),
                line_number,
            ),
            _ => Ok(()),
        }
    }

    fn finish(
        self,
        prefix: &str,
        sample_count: usize,
        line_number: usize,
    ) -> Result<DistributionSummaryF64, LlmKernelBakeoffError> {
        Ok(DistributionSummaryF64 {
            sample_count,
            median: self.median.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_median"), line_number)
            })?,
            p5: self.p5.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_p5"), line_number)
            })?,
            p95: self.p95.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_p95"), line_number)
            })?,
            minimum: self.minimum.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_minimum"), line_number)
            })?,
            mad: self.mad.ok_or_else(|| {
                missing_section_field("measurement", &format!("{prefix}_mad"), line_number)
            })?,
        })
    }
}

struct MeasurementSummaryBuilder {
    descriptor: KernelCaseDescriptor,
    timing_mode: Option<KernelTimingMode>,
    cache_lane: Option<KernelCacheLane>,
    sample_count: Option<usize>,
    iterations_per_sample: Option<usize>,
    resident_input_bytes: Option<usize>,
    peak_temporary_bytes: Option<usize>,
    output_bytes: Option<usize>,
    warmup_output_digest: Option<String>,
    retained_output_digest: Option<String>,
    correctness_tolerance_abs: Option<f32>,
    correctness_tolerance_rel: Option<f32>,
    alias_of: Option<KernelId>,
    runtime_backend: Option<KernelSimdBackend>,
    preparation_ns: DistributionSummaryU64Builder,
    execution_ns: DistributionSummaryU64Builder,
    total_latency_ns: DistributionSummaryU64Builder,
    vectors_per_second: DistributionSummaryF64Builder,
    source_weights_per_second: DistributionSummaryF64Builder,
    effective_bytes_per_second: DistributionSummaryF64Builder,
    materialization_break_even_calls: Option<f64>,
}

impl MeasurementSummaryBuilder {
    fn new(descriptor: KernelCaseDescriptor) -> Self {
        Self {
            descriptor,
            timing_mode: None,
            cache_lane: None,
            sample_count: None,
            iterations_per_sample: None,
            resident_input_bytes: None,
            peak_temporary_bytes: None,
            output_bytes: None,
            warmup_output_digest: None,
            retained_output_digest: None,
            correctness_tolerance_abs: None,
            correctness_tolerance_rel: None,
            alias_of: None,
            runtime_backend: None,
            preparation_ns: DistributionSummaryU64Builder::default(),
            execution_ns: DistributionSummaryU64Builder::default(),
            total_latency_ns: DistributionSummaryU64Builder::default(),
            vectors_per_second: DistributionSummaryF64Builder::default(),
            source_weights_per_second: DistributionSummaryF64Builder::default(),
            effective_bytes_per_second: DistributionSummaryF64Builder::default(),
            materialization_break_even_calls: None,
        }
    }

    fn finish(self, line_number: usize) -> Result<KernelMeasurement, LlmKernelBakeoffError> {
        let sample_count = self
            .sample_count
            .ok_or_else(|| missing_section_field("measurement", "sample_count", line_number))?;
        Ok(KernelMeasurement {
            descriptor: self.descriptor,
            timing_mode: self
                .timing_mode
                .ok_or_else(|| missing_section_field("measurement", "timing_mode", line_number))?,
            cache_lane: self
                .cache_lane
                .ok_or_else(|| missing_section_field("measurement", "cache_lane", line_number))?,
            sample_count,
            iterations_per_sample: self.iterations_per_sample.ok_or_else(|| {
                missing_section_field("measurement", "iterations_per_sample", line_number)
            })?,
            resident_input_bytes: self.resident_input_bytes.ok_or_else(|| {
                missing_section_field("measurement", "resident_input_bytes", line_number)
            })?,
            peak_temporary_bytes: self.peak_temporary_bytes.ok_or_else(|| {
                missing_section_field("measurement", "peak_temporary_bytes", line_number)
            })?,
            output_bytes: self
                .output_bytes
                .ok_or_else(|| missing_section_field("measurement", "output_bytes", line_number))?,
            warmup_output_digest: self.warmup_output_digest.ok_or_else(|| {
                missing_section_field("measurement", "warmup_output_digest", line_number)
            })?,
            retained_output_digest: self.retained_output_digest.ok_or_else(|| {
                missing_section_field("measurement", "retained_output_digest", line_number)
            })?,
            preparation_ns: self.preparation_ns.finish(
                "preparation_ns",
                sample_count,
                line_number,
            )?,
            execution_ns: self
                .execution_ns
                .finish("execution_ns", sample_count, line_number)?,
            total_latency_ns: self.total_latency_ns.finish(
                "total_latency_ns",
                sample_count,
                line_number,
            )?,
            vectors_per_second: self.vectors_per_second.finish(
                "vectors_per_second",
                sample_count,
                line_number,
            )?,
            source_weights_per_second: self.source_weights_per_second.finish(
                "source_weights_per_second",
                sample_count,
                line_number,
            )?,
            effective_bytes_per_second: self.effective_bytes_per_second.finish(
                "effective_bytes_per_second",
                sample_count,
                line_number,
            )?,
            correctness_tolerance_abs: self.correctness_tolerance_abs.ok_or_else(|| {
                missing_section_field("measurement", "correctness_tolerance_abs", line_number)
            })?,
            correctness_tolerance_rel: self.correctness_tolerance_rel.ok_or_else(|| {
                missing_section_field("measurement", "correctness_tolerance_rel", line_number)
            })?,
            alias_of: self.alias_of,
            backend: self.runtime_backend.ok_or_else(|| {
                missing_section_field("measurement", "runtime_backend", line_number)
            })?,
            materialization_break_even_calls: self.materialization_break_even_calls,
        })
    }
}

struct SerializedAdditiveFindingSummaryBuilder {
    candidate: KernelCaseDescriptor,
    timing_mode: Option<KernelTimingMode>,
    cache_lane: Option<KernelCacheLane>,
    nondominated_against_controls: Option<bool>,
    comparisons: BTreeMap<KernelId, SerializedAdditiveComparison>,
}

impl SerializedAdditiveFindingSummaryBuilder {
    fn new(candidate: KernelCaseDescriptor) -> Self {
        Self {
            candidate,
            timing_mode: None,
            cache_lane: None,
            nondominated_against_controls: None,
            comparisons: BTreeMap::new(),
        }
    }

    fn finish(self) -> Result<SerializedAdditiveFindingSummary, LlmKernelBakeoffError> {
        Ok(SerializedAdditiveFindingSummary {
            candidate: self.candidate,
            timing_mode: self.timing_mode.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("timing_mode"),
            )?,
            cache_lane: self.cache_lane.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("cache_lane"),
            )?,
            nondominated_against_controls: self.nondominated_against_controls.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField(
                    "nondominated_against_controls",
                ),
            )?,
            comparisons: self.comparisons,
        })
    }
}

struct AxisAliasSummaryBuilder {
    axis_descriptor: KernelCaseDescriptor,
    timing_mode: Option<KernelTimingMode>,
    cache_lane: Option<KernelCacheLane>,
    shared_implementation: Option<bool>,
    digests_match: Option<bool>,
    resident_input_bytes_match: Option<bool>,
    peak_temporary_bytes_match: Option<bool>,
    latency_tie_within_noise: Option<bool>,
    throughput_tie_within_noise: Option<bool>,
}

impl AxisAliasSummaryBuilder {
    fn new(axis_descriptor: KernelCaseDescriptor) -> Result<Self, LlmKernelBakeoffError> {
        if axis_descriptor.kernel != KernelId::AxisAdd {
            return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                field: "axis_descriptor",
                value: axis_descriptor.label(),
            });
        }
        Ok(Self {
            axis_descriptor,
            timing_mode: None,
            cache_lane: None,
            shared_implementation: None,
            digests_match: None,
            resident_input_bytes_match: None,
            peak_temporary_bytes_match: None,
            latency_tie_within_noise: None,
            throughput_tie_within_noise: None,
        })
    }

    fn finish(self) -> Result<AxisAliasSummary, LlmKernelBakeoffError> {
        let mut packed_descriptor = self.axis_descriptor.clone();
        packed_descriptor.kernel = KernelId::PackedBitplaneAdd;
        Ok(AxisAliasSummary {
            packed_descriptor,
            axis_descriptor: self.axis_descriptor,
            timing_mode: self.timing_mode.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("timing_mode"),
            )?,
            cache_lane: self.cache_lane.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("cache_lane"),
            )?,
            shared_implementation: self.shared_implementation.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("shared_implementation"),
            )?,
            digests_match: self.digests_match.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("digests_match"),
            )?,
            resident_input_bytes_match: self.resident_input_bytes_match.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("resident_input_bytes_match"),
            )?,
            peak_temporary_bytes_match: self.peak_temporary_bytes_match.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("peak_temporary_bytes_match"),
            )?,
            latency_tie_within_noise: self.latency_tie_within_noise.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("latency_tie_within_noise"),
            )?,
            throughput_tie_within_noise: self.throughput_tie_within_noise.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("throughput_tie_within_noise"),
            )?,
        })
    }
}

enum ActiveReportSection {
    Artifact(ArtifactIdentitySummaryBuilder),
    Measurement(Box<MeasurementSummaryBuilder>),
    Additive(SerializedAdditiveFindingSummaryBuilder),
    AxisAlias(AxisAliasSummaryBuilder),
}

fn parse_report_reproduction_summary(
    report_text: &str,
) -> Result<ReportReproductionSummary, LlmKernelBakeoffError> {
    let mut schema_seen = false;
    let mut tool_version = None::<String>;
    let mut source_build_identity = None::<String>;
    let mut executable_sha256 = None::<String>;
    let mut build_configuration = None::<String>;
    let mut cargo_lock_sha256 = None::<String>;
    let mut mode = None;
    let mut report_acceptance = None::<SerializedReportAcceptance>;
    let mut report_hold_reason = None::<String>;
    let mut benchmark_identity = None;
    let mut randomized_order_seed = None::<u64>;
    let mut benchmark_threads = None::<usize>;
    let mut warmup_passes = None::<usize>;
    let mut required_sample_ns = None::<u64>;
    let mut cache_thrash_bytes = None::<usize>;
    let mut target_triple = None::<String>;
    let mut target_arch = None::<String>;
    let mut target_os = None::<String>;
    let mut target_env = None::<String>;
    let mut rustc_version = None::<String>;
    let mut processor_identifier = None::<String>;
    let mut available_parallelism = None::<usize>;
    let mut logical_processor_count = None::<usize>;
    let mut detected_feature_labels = None::<Vec<String>>;
    let mut runtime_backend = None::<String>;
    let mut power_policy = None::<String>;
    let mut release_profile = None::<bool>;
    let mut thread_affinity_pinned = None::<bool>;
    let mut pinned_logical_core = None::<usize>;
    let mut artifacts = BTreeMap::new();
    let mut measurements = BTreeMap::new();
    let mut serialized_additive_findings = BTreeMap::new();
    let mut serialized_axis_alias_checks = BTreeMap::new();
    let mut active_section = None::<ActiveReportSection>;
    for (index, line) in report_text.lines().enumerate() {
        let line_number = index + 1;
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            flush_active_report_section(
                &mut active_section,
                &mut artifacts,
                &mut measurements,
                &mut serialized_additive_findings,
                &mut serialized_axis_alias_checks,
                line_number,
            )?;
            active_section = parse_report_section_header(line)?;
            continue;
        }
        if let Some(section) = active_section.as_mut() {
            parse_active_report_section_line(section, line, line_number)?;
            continue;
        }
        let (key, value) = report_key_value(line, line_number)?;
        match key {
            "schema" if value != LLM_KERNEL_BAKEOFF_SCHEMA_VERSION => {
                return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                    field: "schema",
                    value: value.to_owned(),
                })
            }
            "schema" => schema_seen = true,
            "tool_version" => set_optional_field(
                &mut tool_version,
                decode_report_value("tool_version", value, line_number)?,
                "tool_version",
                line_number,
            )?,
            "source_build_identity" => set_optional_field(
                &mut source_build_identity,
                parse_report_sha256("source_build_identity", value)?,
                "source_build_identity",
                line_number,
            )?,
            "executable_sha256" => set_optional_field(
                &mut executable_sha256,
                parse_report_sha256("executable_sha256", value)?,
                "executable_sha256",
                line_number,
            )?,
            "build_configuration" => set_optional_field(
                &mut build_configuration,
                decode_report_value("build_configuration", value, line_number)?,
                "build_configuration",
                line_number,
            )?,
            "cargo_lock_sha256" => set_optional_field(
                &mut cargo_lock_sha256,
                parse_report_sha256("cargo_lock_sha256", value)?,
                "cargo_lock_sha256",
                line_number,
            )?,
            "mode" => set_optional_field(
                &mut mode,
                match value {
                    "accepted-full-matrix" => KernelBakeoffMode::AcceptedFullMatrix,
                    "quick-diagnostic" => KernelBakeoffMode::QuickDiagnostic,
                    _ => {
                        return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                            field: "mode",
                            value: value.to_owned(),
                        })
                    }
                },
                "mode",
                line_number,
            )?,
            "report_acceptance" => set_optional_field(
                &mut report_acceptance,
                SerializedReportAcceptance::from_label(value)?,
                "report_acceptance",
                line_number,
            )?,
            "report_hold_reason" => set_optional_field(
                &mut report_hold_reason,
                decode_report_value("report_hold_reason", value, line_number)?,
                "report_hold_reason",
                line_number,
            )?,
            "benchmark_identity" => set_optional_field(
                &mut benchmark_identity,
                parse_report_sha256("benchmark_identity", value)?,
                "benchmark_identity",
                line_number,
            )?,
            "randomized_order_seed" => set_optional_field(
                &mut randomized_order_seed,
                parse_report_hex_u64("randomized_order_seed", value)?,
                "randomized_order_seed",
                line_number,
            )?,
            "benchmark_threads" => set_optional_field(
                &mut benchmark_threads,
                parse_report_usize("benchmark_threads", value)?,
                "benchmark_threads",
                line_number,
            )?,
            "warmup_passes" => set_optional_field(
                &mut warmup_passes,
                parse_report_usize("warmup_passes", value)?,
                "warmup_passes",
                line_number,
            )?,
            "required_sample_ns" => set_optional_field(
                &mut required_sample_ns,
                parse_report_u64("required_sample_ns", value)?,
                "required_sample_ns",
                line_number,
            )?,
            "cache_thrash_bytes" => set_optional_field(
                &mut cache_thrash_bytes,
                parse_report_usize("cache_thrash_bytes", value)?,
                "cache_thrash_bytes",
                line_number,
            )?,
            "target_triple" => set_optional_field(
                &mut target_triple,
                decode_report_value("target_triple", value, line_number)?,
                "target_triple",
                line_number,
            )?,
            "target_arch" => set_optional_field(
                &mut target_arch,
                decode_report_value("target_arch", value, line_number)?,
                "target_arch",
                line_number,
            )?,
            "target_os" => set_optional_field(
                &mut target_os,
                decode_report_value("target_os", value, line_number)?,
                "target_os",
                line_number,
            )?,
            "target_env" => set_optional_field(
                &mut target_env,
                decode_report_value("target_env", value, line_number)?,
                "target_env",
                line_number,
            )?,
            "rustc_version" => set_optional_field(
                &mut rustc_version,
                decode_report_value("rustc_version", value, line_number)?,
                "rustc_version",
                line_number,
            )?,
            "processor_identifier" => set_optional_field(
                &mut processor_identifier,
                decode_report_value("processor_identifier", value, line_number)?,
                "processor_identifier",
                line_number,
            )?,
            "available_parallelism" => set_optional_field(
                &mut available_parallelism,
                parse_report_usize("available_parallelism", value)?,
                "available_parallelism",
                line_number,
            )?,
            "logical_processor_count" => set_optional_field(
                &mut logical_processor_count,
                parse_report_usize("logical_processor_count", value)?,
                "logical_processor_count",
                line_number,
            )?,
            "detected_features" => set_optional_field(
                &mut detected_feature_labels,
                decode_report_value("detected_features", value, line_number)?
                    .split(',')
                    .filter(|label| !label.is_empty())
                    .map(str::to_owned)
                    .collect(),
                "detected_features",
                line_number,
            )?,
            "runtime_backend" => set_optional_field(
                &mut runtime_backend,
                decode_report_value("runtime_backend", value, line_number)?,
                "runtime_backend",
                line_number,
            )?,
            "power_policy" => set_optional_field(
                &mut power_policy,
                decode_report_value("power_policy", value, line_number)?,
                "power_policy",
                line_number,
            )?,
            "release_profile" => set_optional_field(
                &mut release_profile,
                parse_report_bool("release_profile", value)?,
                "release_profile",
                line_number,
            )?,
            "thread_affinity_pinned" => set_optional_field(
                &mut thread_affinity_pinned,
                parse_report_bool("thread_affinity_pinned", value)?,
                "thread_affinity_pinned",
                line_number,
            )?,
            "pinned_logical_core" => set_optional_field(
                &mut pinned_logical_core,
                parse_report_usize("pinned_logical_core", value)?,
                "pinned_logical_core",
                line_number,
            )?,
            _ => {}
        }
    }
    flush_active_report_section(
        &mut active_section,
        &mut artifacts,
        &mut measurements,
        &mut serialized_additive_findings,
        &mut serialized_axis_alias_checks,
        0,
    )?;
    if !schema_seen {
        return Err(LlmKernelBakeoffError::MissingSerializedReportField(
            "schema",
        ));
    }
    let mode = mode.ok_or(LlmKernelBakeoffError::MissingSerializedReportField("mode"))?;
    let required_sample_ns = required_sample_ns.ok_or(
        LlmKernelBakeoffError::MissingSerializedReportField("required_sample_ns"),
    )?;
    validate_report_measurements(mode, required_sample_ns, &measurements)?;
    let additive_findings =
        validate_serialized_additive_findings(&measurements, &serialized_additive_findings)?;
    let axis_alias_checks =
        validate_serialized_axis_alias_checks(&measurements, &serialized_axis_alias_checks)?;
    Ok(ReportReproductionSummary {
        tool_version: tool_version.ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
            "tool_version",
        ))?,
        source_build_identity: source_build_identity.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("source_build_identity"),
        )?,
        executable_sha256: executable_sha256.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("executable_sha256"),
        )?,
        build_configuration: build_configuration.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("build_configuration"),
        )?,
        cargo_lock_sha256: cargo_lock_sha256.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("cargo_lock_sha256"),
        )?,
        mode,
        report_acceptance: report_acceptance.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("report_acceptance"),
        )?,
        report_hold_reason,
        benchmark_identity: benchmark_identity.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("benchmark_identity"),
        )?,
        randomized_order_seed: randomized_order_seed.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("randomized_order_seed"),
        )?,
        benchmark_threads: benchmark_threads.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("benchmark_threads"),
        )?,
        warmup_passes: warmup_passes.ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
            "warmup_passes",
        ))?,
        required_sample_ns,
        cache_thrash_bytes: cache_thrash_bytes.ok_or(
            LlmKernelBakeoffError::MissingSerializedReportField("cache_thrash_bytes"),
        )?,
        host: HostIdentitySummary {
            target_triple: target_triple.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("target_triple"),
            )?,
            target_arch: target_arch.ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
                "target_arch",
            ))?,
            target_os: target_os.ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
                "target_os",
            ))?,
            target_env: target_env.ok_or(LlmKernelBakeoffError::MissingSerializedReportField(
                "target_env",
            ))?,
            rustc_version: rustc_version.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("rustc_version"),
            )?,
            processor_identifier: processor_identifier.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("processor_identifier"),
            )?,
            available_parallelism: available_parallelism.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("available_parallelism"),
            )?,
            logical_processor_count: logical_processor_count.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("logical_processor_count"),
            )?,
            detected_feature_labels: detected_feature_labels.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("detected_features"),
            )?,
            runtime_backend: runtime_backend.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("runtime_backend"),
            )?,
            power_policy: power_policy.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("power_policy"),
            )?,
            release_profile: release_profile.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("release_profile"),
            )?,
            thread_affinity_pinned: thread_affinity_pinned.ok_or(
                LlmKernelBakeoffError::MissingSerializedReportField("thread_affinity_pinned"),
            )?,
            pinned_logical_core,
        },
        artifacts,
        measurements,
        additive_findings,
        axis_alias_checks,
    })
}

fn compare_report_reproduction_summary(
    report: &KernelBakeoffReport,
    reference_summary: &ReportReproductionSummary,
) -> Option<String> {
    if !report.mode.allows_admission() {
        return Some(
            "second-process reproduction applies only to accepted-full-matrix reports".to_owned(),
        );
    }
    let current_summary = match build_report_reproduction_summary(report) {
        Ok(summary) => summary,
        Err(error) => {
            return Some(format!(
                "current report could not be reconstructed for reproduction: {error}"
            ))
        }
    };
    if let Some(reason) = validate_reference_summary(reference_summary) {
        return Some(reason);
    }
    if reference_summary.mode != current_summary.mode {
        return Some(format!(
            "reference report mode {} does not match current mode {}",
            reference_summary.mode.label(),
            current_summary.mode.label()
        ));
    }
    if reference_summary.tool_version != current_summary.tool_version {
        return Some(format!(
            "tool version mismatch: current={} reference={}",
            current_summary.tool_version, reference_summary.tool_version
        ));
    }
    if reference_summary.source_build_identity != current_summary.source_build_identity {
        return Some(format!(
            "source build identity mismatch: current={} reference={}",
            current_summary.source_build_identity, reference_summary.source_build_identity
        ));
    }
    if reference_summary.executable_sha256 != current_summary.executable_sha256 {
        return Some(format!(
            "executable SHA-256 mismatch: current={} reference={}",
            current_summary.executable_sha256, reference_summary.executable_sha256
        ));
    }
    if reference_summary.build_configuration != current_summary.build_configuration {
        return Some(
            "build configuration mismatch between current and reference reports".to_owned(),
        );
    }
    if reference_summary.cargo_lock_sha256 != current_summary.cargo_lock_sha256 {
        return Some(format!(
            "Cargo.lock SHA-256 mismatch: current={} reference={}",
            current_summary.cargo_lock_sha256, reference_summary.cargo_lock_sha256
        ));
    }
    if reference_summary.randomized_order_seed != current_summary.randomized_order_seed {
        return Some(format!(
            "randomized order seed mismatch: current={:#018x} reference={:#018x}",
            current_summary.randomized_order_seed, reference_summary.randomized_order_seed
        ));
    }
    if reference_summary.benchmark_threads != current_summary.benchmark_threads
        || reference_summary.warmup_passes != current_summary.warmup_passes
        || reference_summary.required_sample_ns != current_summary.required_sample_ns
        || reference_summary.cache_thrash_bytes != current_summary.cache_thrash_bytes
    {
        return Some("benchmark parameter mismatch between reports".to_owned());
    }
    if let Some(reason) =
        compare_host_identity_summaries(&current_summary.host, &reference_summary.host)
    {
        return Some(reason);
    }
    if let Some(reason) =
        compare_artifact_identity_maps(&current_summary.artifacts, &reference_summary.artifacts)
    {
        return Some(reason);
    }
    if let Some(reason) = compare_measurement_identity_maps(
        &current_summary.measurements,
        &reference_summary.measurements,
    ) {
        return Some(reason);
    }
    if let Some(reason) = compare_additive_finding_maps(
        &current_summary.additive_findings,
        &reference_summary.additive_findings,
    ) {
        return Some(reason);
    }
    if let Some(reason) = compare_axis_alias_maps(
        &current_summary.axis_alias_checks,
        &reference_summary.axis_alias_checks,
    ) {
        return Some(reason);
    }
    if reference_summary.benchmark_identity != current_summary.benchmark_identity {
        return Some(format!(
            "benchmark identity mismatch: current={} reference={}",
            current_summary.benchmark_identity, reference_summary.benchmark_identity
        ));
    }
    None
}

fn build_report_reproduction_summary(
    report: &KernelBakeoffReport,
) -> Result<ReportReproductionSummary, LlmKernelBakeoffError> {
    let artifacts = report
        .artifacts
        .iter()
        .map(|artifact| {
            let summary = ArtifactIdentitySummary {
                artifact_id: artifact.artifact_id,
                bytes: artifact.bytes,
                sha256: artifact.sha256.clone(),
            };
            (summary.key(), summary)
        })
        .collect::<BTreeMap<_, _>>();
    let measurements = report
        .measurements
        .iter()
        .map(|measurement| {
            (
                MeasurementIdentitySummary::from_measurement(measurement).key(),
                measurement.clone(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    validate_report_measurements(report.mode, report.required_sample_ns, &measurements)?;
    let additive_findings = recompute_additive_finding_summaries(&measurements)?;
    let axis_alias_checks = recompute_axis_alias_summaries(&measurements)?;
    Ok(ReportReproductionSummary {
        tool_version: report.tool_version.to_owned(),
        source_build_identity: report.source_build_identity.clone(),
        executable_sha256: report.executable_sha256.clone(),
        build_configuration: report.build_configuration.clone(),
        cargo_lock_sha256: report.cargo_lock_sha256.clone(),
        mode: report.mode,
        report_acceptance: match &report.acceptance {
            KernelBakeoffAcceptance::Accepted => SerializedReportAcceptance::Accepted,
            KernelBakeoffAcceptance::Held { .. } => SerializedReportAcceptance::Held,
        },
        report_hold_reason: match &report.acceptance {
            KernelBakeoffAcceptance::Accepted => None,
            KernelBakeoffAcceptance::Held { reason } => Some(reason.clone()),
        },
        benchmark_identity: report.benchmark_identity.clone(),
        randomized_order_seed: report.randomized_order_seed,
        benchmark_threads: report.benchmark_threads,
        warmup_passes: report.warmup_passes,
        required_sample_ns: report.required_sample_ns,
        cache_thrash_bytes: report.cache_thrash_bytes,
        host: HostIdentitySummary {
            target_triple: report.host.target_triple.clone(),
            target_arch: report.host.target_arch.clone(),
            target_os: report.host.target_os.clone(),
            target_env: report.host.target_env.clone(),
            rustc_version: report.host.rustc_version.clone(),
            processor_identifier: report.host.processor_identifier.clone(),
            available_parallelism: report.host.available_parallelism,
            logical_processor_count: report.host.logical_processor_count,
            detected_feature_labels: report.host.detected_feature_labels.clone(),
            runtime_backend: report.host.runtime_backend.label().to_owned(),
            power_policy: report.host.power_policy.clone(),
            release_profile: report.host.release_profile,
            thread_affinity_pinned: report.host.thread_affinity_pinned,
            pinned_logical_core: report.host.pinned_logical_core,
        },
        artifacts,
        measurements,
        additive_findings,
        axis_alias_checks,
    })
}

fn recompute_additive_finding_summaries(
    measurements: &BTreeMap<String, KernelMeasurement>,
) -> Result<BTreeMap<String, AdditiveFindingSummary>, LlmKernelBakeoffError> {
    let measurements = measurements.values().cloned().collect::<Vec<_>>();
    Ok(compute_additive_findings(&measurements)?
        .into_iter()
        .map(|finding| {
            let summary = AdditiveFindingSummary::from_finding(&finding);
            (summary.key(), summary)
        })
        .collect())
}

fn recompute_axis_alias_summaries(
    measurements: &BTreeMap<String, KernelMeasurement>,
) -> Result<BTreeMap<String, AxisAliasSummary>, LlmKernelBakeoffError> {
    let measurements = measurements.values().cloned().collect::<Vec<_>>();
    Ok(compute_axis_alias_checks(&measurements)?
        .into_iter()
        .map(|check| {
            let summary = AxisAliasSummary::from_check(&check);
            (summary.key(), summary)
        })
        .collect())
}

fn validate_report_measurements(
    mode: KernelBakeoffMode,
    required_sample_ns: u64,
    measurements: &BTreeMap<String, KernelMeasurement>,
) -> Result<(), LlmKernelBakeoffError> {
    for measurement in measurements.values() {
        validate_report_measurement(mode, required_sample_ns, measurement)?;
    }
    Ok(())
}

fn validate_report_measurement(
    mode: KernelBakeoffMode,
    required_sample_ns: u64,
    measurement: &KernelMeasurement,
) -> Result<(), LlmKernelBakeoffError> {
    let label = format!(
        "{}|{}|{}",
        measurement.descriptor.label(),
        measurement.timing_mode.label(),
        measurement.cache_lane.label()
    );
    if measurement.sample_count != mode.sample_count() {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} sample count {} does not match mode sample count {}",
            measurement.sample_count,
            mode.sample_count()
        )));
    }
    if measurement.iterations_per_sample == 0 {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} iterations per sample must be positive"
        )));
    }
    validate_measurement_u64_summary_count(
        &label,
        "preparation_ns",
        &measurement.preparation_ns,
        measurement.sample_count,
    )?;
    validate_measurement_u64_summary_count(
        &label,
        "execution_ns",
        &measurement.execution_ns,
        measurement.sample_count,
    )?;
    validate_measurement_u64_summary_count(
        &label,
        "total_latency_ns",
        &measurement.total_latency_ns,
        measurement.sample_count,
    )?;
    validate_measurement_f64_summary_count(
        &label,
        "vectors_per_second",
        &measurement.vectors_per_second,
        measurement.sample_count,
    )?;
    validate_measurement_f64_summary_count(
        &label,
        "source_weights_per_second",
        &measurement.source_weights_per_second,
        measurement.sample_count,
    )?;
    validate_measurement_f64_summary_count(
        &label,
        "effective_bytes_per_second",
        &measurement.effective_bytes_per_second,
        measurement.sample_count,
    )?;
    validate_positive_u64_summary(&label, "execution_ns", &measurement.execution_ns)?;
    validate_positive_u64_summary(&label, "total_latency_ns", &measurement.total_latency_ns)?;
    validate_positive_f64_summary(
        &label,
        "vectors_per_second",
        &measurement.vectors_per_second,
    )?;
    validate_positive_f64_summary(
        &label,
        "source_weights_per_second",
        &measurement.source_weights_per_second,
    )?;
    validate_positive_f64_summary(
        &label,
        "effective_bytes_per_second",
        &measurement.effective_bytes_per_second,
    )?;

    let expected_output_bytes = measurement
        .descriptor
        .tensor
        .rows()
        .checked_mul(std::mem::size_of::<f32>())
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "measurement output bytes",
        ))?;
    if measurement.output_bytes != expected_output_bytes {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} output bytes {} did not match expected {}",
            measurement.output_bytes, expected_output_bytes
        )));
    }

    validate_measurement_reaches_sample_target(&label, measurement, required_sample_ns)?;

    let source_weight_scale = f64::from(
        u32::try_from(
            measurement.descriptor.tensor.rows() * measurement.descriptor.tensor.columns(),
        )
        .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("source weights to u32"))?,
    );
    validate_scaled_f64_summary(
        &label,
        "source_weights_per_second",
        &measurement.vectors_per_second,
        source_weight_scale,
        &measurement.source_weights_per_second,
    )?;
    validate_scaled_f64_summary(
        &label,
        "effective_bytes_per_second",
        &measurement.vectors_per_second,
        f64::from(
            u32::try_from(measurement.resident_input_bytes)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("resident bytes to u32"))?,
        ),
        &measurement.effective_bytes_per_second,
    )?;

    if let Some(break_even) = measurement.materialization_break_even_calls {
        if !break_even.is_sign_positive() || break_even.is_nan() {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "measurement {label} materialization break-even must be positive or infinite"
            )));
        }
    }

    Ok(())
}

fn validate_measurement_u64_summary_count(
    label: &str,
    summary_label: &str,
    summary: &DistributionSummaryU64,
    expected_sample_count: usize,
) -> Result<(), LlmKernelBakeoffError> {
    if summary.sample_count != expected_sample_count {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} {summary_label} sample count {} did not match measurement sample count {}",
            summary.sample_count, expected_sample_count
        )));
    }
    Ok(())
}

fn validate_measurement_f64_summary_count(
    label: &str,
    summary_label: &str,
    summary: &DistributionSummaryF64,
    expected_sample_count: usize,
) -> Result<(), LlmKernelBakeoffError> {
    if summary.sample_count != expected_sample_count {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} {summary_label} sample count {} did not match measurement sample count {}",
            summary.sample_count, expected_sample_count
        )));
    }
    Ok(())
}

fn validate_positive_u64_summary(
    label: &str,
    summary_label: &str,
    summary: &DistributionSummaryU64,
) -> Result<(), LlmKernelBakeoffError> {
    if [summary.median, summary.p5, summary.p95, summary.minimum]
        .into_iter()
        .any(|value| value == 0)
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} {summary_label} must contain strictly positive elapsed times"
        )));
    }
    Ok(())
}

fn validate_positive_f64_summary(
    label: &str,
    summary_label: &str,
    summary: &DistributionSummaryF64,
) -> Result<(), LlmKernelBakeoffError> {
    if [summary.median, summary.p5, summary.p95, summary.minimum]
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.0)
        || !summary.mad.is_finite()
        || summary.mad < 0.0
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} {summary_label} must contain finite positive values"
        )));
    }
    Ok(())
}

fn validate_measurement_reaches_sample_target(
    label: &str,
    measurement: &KernelMeasurement,
    required_sample_ns: u64,
) -> Result<(), LlmKernelBakeoffError> {
    if measurement.cache_lane == KernelCacheLane::ColdCache {
        if measurement.iterations_per_sample != 1 {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "measurement {label} cold-cache samples must contain exactly one execution"
            )));
        }
        return Ok(());
    }
    let reconstructed_sample_elapsed_ns = u128::from(measurement.total_latency_ns.median)
        .checked_mul(
            u128::try_from(measurement.iterations_per_sample)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("iterations to u128"))?,
        )
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "measurement sample elapsed",
        ))?;
    if reconstructed_sample_elapsed_ns < u128::from(required_sample_ns) {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "measurement {label} median normalized sample elapsed {reconstructed_sample_elapsed_ns} ns stayed below required sample target {required_sample_ns} ns"
        )));
    }
    Ok(())
}

fn validate_scaled_f64_summary(
    label: &str,
    summary_label: &str,
    base: &DistributionSummaryF64,
    scale: f64,
    actual: &DistributionSummaryF64,
) -> Result<(), LlmKernelBakeoffError> {
    for (field, base_value, actual_value) in [
        ("median", base.median, actual.median),
        ("p5", base.p5, actual.p5),
        ("p95", base.p95, actual.p95),
        ("minimum", base.minimum, actual.minimum),
        ("mad", base.mad, actual.mad),
    ] {
        let expected_value = base_value * scale;
        let tolerance = expected_value.abs().max(actual_value.abs()).max(1.0) * 1.0e-9;
        if (expected_value - actual_value).abs() > tolerance {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "measurement {label} {summary_label}_{field} was inconsistent with vectors_per_second and fixed work"
            )));
        }
    }
    Ok(())
}

fn validate_serialized_additive_findings(
    measurements: &BTreeMap<String, KernelMeasurement>,
    serialized_findings: &BTreeMap<String, SerializedAdditiveFindingSummary>,
) -> Result<BTreeMap<String, AdditiveFindingSummary>, LlmKernelBakeoffError> {
    let measurements = measurements.values().cloned().collect::<Vec<_>>();
    let recomputed = compute_additive_findings(&measurements)?
        .into_iter()
        .map(|finding| {
            (
                AdditiveFindingSummary::from_finding(&finding).key(),
                finding,
            )
        })
        .collect::<BTreeMap<_, _>>();
    for (key, finding) in &recomputed {
        let Some(serialized) = serialized_findings.get(key) else {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "serialized report is missing additive finding {key}"
            )));
        };
        if serialized.nondominated_against_controls != finding.nondominated_against_controls {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "serialized additive nondominance mismatch for {}",
                finding.candidate.label()
            )));
        }
        for comparison in &finding.comparisons {
            let Some(serialized_comparison) =
                serialized.comparisons.get(&comparison.control.kernel)
            else {
                return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                    "serialized report is missing {} comparison against {}",
                    finding.candidate.label(),
                    comparison.control.kernel.label()
                )));
            };
            if serialized_comparison.control != comparison.control.kernel {
                return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                    "serialized additive control mismatch for {} against {}",
                    finding.candidate.label(),
                    comparison.control.kernel.label()
                )));
            }
            let serialized_noise = format!("{:.12e}", serialized_comparison.noise_fraction);
            let recomputed_noise = format!("{:.12e}", comparison.noise_fraction);
            if serialized_noise != recomputed_noise {
                return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                    "serialized additive comparison noise mismatch for {} against {}",
                    finding.candidate.label(),
                    comparison.control.kernel.label()
                )));
            }
            let recomputed_direction = ComparisonDirection::from_flags(
                comparison.candidate_dominates_control,
                comparison.control_dominates_candidate,
            )
            .expect("comparison directions are constructed consistently");
            if serialized_comparison.direction != recomputed_direction {
                return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                    "serialized additive comparison direction mismatch for {} against {}",
                    finding.candidate.label(),
                    comparison.control.kernel.label()
                )));
            }
        }
        if let Some(extra_control) = serialized.comparisons.keys().find(|control| {
            !finding
                .comparisons
                .iter()
                .any(|comparison| comparison.control.kernel == **control)
        }) {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "serialized report contains an extra {} comparison against {}",
                finding.candidate.label(),
                extra_control.label()
            )));
        }
    }
    if let Some(extra_key) = serialized_findings
        .keys()
        .find(|key| !recomputed.contains_key(*key))
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "serialized report contains additive finding {extra_key} absent from the recomputed measurements"
        )));
    }
    Ok(recomputed
        .into_values()
        .map(|finding| {
            let summary = AdditiveFindingSummary::from_finding(&finding);
            (summary.key(), summary)
        })
        .collect())
}

fn validate_serialized_axis_alias_checks(
    measurements: &BTreeMap<String, KernelMeasurement>,
    serialized_checks: &BTreeMap<String, AxisAliasSummary>,
) -> Result<BTreeMap<String, AxisAliasSummary>, LlmKernelBakeoffError> {
    let recomputed = recompute_axis_alias_summaries(measurements)?;
    for (key, check) in &recomputed {
        let Some(serialized) = serialized_checks.get(key) else {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "serialized report is missing axis alias check {key}"
            )));
        };
        if serialized != check {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "serialized axis alias evidence mismatch for {}",
                check.axis_descriptor.label()
            )));
        }
    }
    if let Some(extra_key) = serialized_checks
        .keys()
        .find(|key| !recomputed.contains_key(*key))
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "serialized report contains extra axis alias check {extra_key}"
        )));
    }
    Ok(recomputed)
}

fn validate_reference_summary(summary: &ReportReproductionSummary) -> Option<String> {
    if !summary.mode.allows_admission() {
        return Some(
            "second-process reproduction applies only to accepted-full-matrix reports".to_owned(),
        );
    }
    if !summary.host.release_profile {
        return Some("reference report was not built in release profile".to_owned());
    }
    if summary.host.runtime_backend == "scalar" {
        return Some("reference report used a scalar runtime backend".to_owned());
    }
    if matches!(summary.report_acceptance, SerializedReportAcceptance::Held)
        && summary.report_hold_reason.as_deref() != Some(SECOND_PROCESS_HOLD_REASON)
    {
        return Some(format!(
            "reference report is held for {:?}",
            summary.report_hold_reason
        ));
    }
    if summary
        .axis_alias_checks
        .values()
        .any(|check| !axis_alias_summary_passes(check))
    {
        return Some("reference report contains a failed axis alias gate".to_owned());
    }
    if summary
        .additive_findings
        .values()
        .all(|finding| !finding.nondominated_against_controls)
    {
        return Some(
            "reference report contains no additive candidate that remained nondominated".to_owned(),
        );
    }
    None
}

fn compare_host_identity_summaries(
    current: &HostIdentitySummary,
    reference: &HostIdentitySummary,
) -> Option<String> {
    if current != reference {
        return Some("host environment mismatch between current and reference reports".to_owned());
    }
    None
}

fn compare_artifact_identity_maps(
    current: &BTreeMap<String, ArtifactIdentitySummary>,
    reference: &BTreeMap<String, ArtifactIdentitySummary>,
) -> Option<String> {
    for (key, current_artifact) in current {
        let Some(reference_artifact) = reference.get(key) else {
            return Some(format!("reference report is missing artifact {key}"));
        };
        if current_artifact != reference_artifact {
            return Some(format!("artifact identity mismatch for {key}"));
        }
    }
    if let Some(extra_key) = reference.keys().find(|key| !current.contains_key(*key)) {
        return Some(format!(
            "reference report contains extra artifact {extra_key}"
        ));
    }
    None
}

fn compare_measurement_identity_maps(
    current: &BTreeMap<String, KernelMeasurement>,
    reference: &BTreeMap<String, KernelMeasurement>,
) -> Option<String> {
    for (key, current_measurement) in current {
        let Some(reference_measurement) = reference.get(key) else {
            return Some(format!("reference report is missing measurement {key}"));
        };
        if MeasurementIdentitySummary::from_measurement(current_measurement)
            != MeasurementIdentitySummary::from_measurement(reference_measurement)
        {
            return Some(format!("measurement identity mismatch for {key}"));
        }
    }
    if let Some(extra_key) = reference.keys().find(|key| !current.contains_key(*key)) {
        return Some(format!(
            "reference report contains extra measurement {extra_key}"
        ));
    }
    None
}

fn compare_axis_alias_maps(
    current: &BTreeMap<String, AxisAliasSummary>,
    reference: &BTreeMap<String, AxisAliasSummary>,
) -> Option<String> {
    for (key, current_check) in current {
        let Some(reference_check) = reference.get(key) else {
            return Some(format!(
                "reference report is missing axis alias check {key}"
            ));
        };
        if current_check != reference_check {
            return Some(format!("axis alias mismatch for {key}"));
        }
    }
    if let Some(extra_key) = reference.keys().find(|key| !current.contains_key(*key)) {
        return Some(format!(
            "reference report contains extra axis alias check {extra_key}"
        ));
    }
    None
}

fn axis_alias_summary_passes(summary: &AxisAliasSummary) -> bool {
    summary.shared_implementation
        && summary.digests_match
        && summary.resident_input_bytes_match
        && summary.peak_temporary_bytes_match
        && summary.latency_tie_within_noise
        && summary.throughput_tie_within_noise
}

fn compare_additive_finding_maps(
    current: &BTreeMap<String, AdditiveFindingSummary>,
    reference: &BTreeMap<String, AdditiveFindingSummary>,
) -> Option<String> {
    for (key, current_finding) in current {
        let Some(reference_finding) = reference.get(key) else {
            return Some(format!(
                "reference report is missing additive finding {key}"
            ));
        };
        if current_finding.nondominated_against_controls
            != reference_finding.nondominated_against_controls
        {
            return Some(format!(
                "additive nondominance mismatch for {}: current={} reference={}",
                current_finding.candidate.label(),
                current_finding.nondominated_against_controls,
                reference_finding.nondominated_against_controls
            ));
        }
        if let Some(reason) = compare_comparison_directions(
            &current_finding.candidate,
            &current_finding.comparison_directions,
            &reference_finding.comparison_directions,
        ) {
            return Some(reason);
        }
    }
    if let Some(extra_key) = reference.keys().find(|key| !current.contains_key(*key)) {
        return Some(format!(
            "reference report contains additive finding {extra_key} absent from the current report"
        ));
    }
    None
}

fn compare_comparison_directions(
    candidate: &KernelCaseDescriptor,
    current: &BTreeMap<KernelId, ComparisonDirection>,
    reference: &BTreeMap<KernelId, ComparisonDirection>,
) -> Option<String> {
    for (control, current_direction) in current {
        let Some(reference_direction) = reference.get(control) else {
            return Some(format!(
                "reference report is missing {} comparison against {}",
                candidate.label(),
                control.label()
            ));
        };
        if current_direction != reference_direction {
            return Some(format!(
                "comparison direction mismatch for {} against {}: current={} reference={}",
                candidate.label(),
                control.label(),
                current_direction.label(),
                reference_direction.label()
            ));
        }
    }
    if let Some(extra_control) = reference
        .keys()
        .find(|control| !current.contains_key(*control))
    {
        return Some(format!(
            "reference report contains an extra {} comparison against {}",
            candidate.label(),
            extra_control.label()
        ));
    }
    None
}

fn parse_report_section_header(
    line: &str,
) -> Result<Option<ActiveReportSection>, LlmKernelBakeoffError> {
    if let Some(builder) = parse_artifact_header(line)? {
        return Ok(Some(ActiveReportSection::Artifact(builder)));
    }
    if let Some(builder) = parse_measurement_header(line)? {
        return Ok(Some(ActiveReportSection::Measurement(Box::new(builder))));
    }
    if let Some(builder) = parse_additive_header(line)? {
        return Ok(Some(ActiveReportSection::Additive(builder)));
    }
    if let Some(builder) = parse_axis_alias_header(line)? {
        return Ok(Some(ActiveReportSection::AxisAlias(builder)));
    }
    Ok(None)
}

fn flush_active_report_section(
    active_section: &mut Option<ActiveReportSection>,
    artifacts: &mut BTreeMap<String, ArtifactIdentitySummary>,
    measurements: &mut BTreeMap<String, KernelMeasurement>,
    additive_findings: &mut BTreeMap<String, SerializedAdditiveFindingSummary>,
    axis_alias_checks: &mut BTreeMap<String, AxisAliasSummary>,
    line_number: usize,
) -> Result<(), LlmKernelBakeoffError> {
    let Some(section) = active_section.take() else {
        return Ok(());
    };
    match section {
        ActiveReportSection::Artifact(active) => {
            let artifact = active.finish().map_err(|error| match error {
                LlmKernelBakeoffError::MissingSerializedReportField(field) => {
                    LlmKernelBakeoffError::MalformedSerializedReport {
                        line_number,
                        detail: format!("artifact is missing field {field}"),
                    }
                }
                other => other,
            })?;
            let key = artifact.key();
            if artifacts.insert(key.clone(), artifact).is_some() {
                return Err(LlmKernelBakeoffError::MalformedSerializedReport {
                    line_number,
                    detail: format!("duplicate artifact {key}"),
                });
            }
        }
        ActiveReportSection::Measurement(active) => {
            let measurement = active.finish(line_number)?;
            let key = MeasurementIdentitySummary::from_measurement(&measurement).key();
            if measurements.insert(key.clone(), measurement).is_some() {
                return Err(LlmKernelBakeoffError::MalformedSerializedReport {
                    line_number,
                    detail: format!("duplicate measurement {key}"),
                });
            }
        }
        ActiveReportSection::Additive(active) => {
            let finding = active.finish().map_err(|error| match error {
                LlmKernelBakeoffError::MissingSerializedReportField(field) => {
                    LlmKernelBakeoffError::MalformedSerializedReport {
                        line_number,
                        detail: format!("additive finding is missing field {field}"),
                    }
                }
                other => other,
            })?;
            let key = finding.key();
            if additive_findings.insert(key.clone(), finding).is_some() {
                return Err(LlmKernelBakeoffError::MalformedSerializedReport {
                    line_number,
                    detail: format!("duplicate additive finding {key}"),
                });
            }
        }
        ActiveReportSection::AxisAlias(active) => {
            let summary = active.finish().map_err(|error| match error {
                LlmKernelBakeoffError::MissingSerializedReportField(field) => {
                    LlmKernelBakeoffError::MalformedSerializedReport {
                        line_number,
                        detail: format!("axis alias is missing field {field}"),
                    }
                }
                other => other,
            })?;
            let key = summary.key();
            if axis_alias_checks.insert(key.clone(), summary).is_some() {
                return Err(LlmKernelBakeoffError::MalformedSerializedReport {
                    line_number,
                    detail: format!("duplicate axis alias {key}"),
                });
            }
        }
    }
    Ok(())
}

fn parse_active_report_section_line(
    section: &mut ActiveReportSection,
    line: &str,
    line_number: usize,
) -> Result<(), LlmKernelBakeoffError> {
    match section {
        ActiveReportSection::Artifact(active) => {
            let (key, value) = report_key_value(line, line_number)?;
            match key {
                "bytes" => set_optional_field(
                    &mut active.bytes,
                    parse_report_usize("bytes", value)?,
                    "bytes",
                    line_number,
                )?,
                "sha256" => set_optional_field(
                    &mut active.sha256,
                    parse_report_sha256("sha256", value)?,
                    "sha256",
                    line_number,
                )?,
                _ => {}
            }
        }
        ActiveReportSection::Measurement(active) => {
            let (key, value) = report_key_value(line, line_number)?;
            match key {
                "timing_mode" => set_optional_field(
                    &mut active.timing_mode,
                    KernelTimingMode::from_label(value)?,
                    "timing_mode",
                    line_number,
                )?,
                "cache_lane" => set_optional_field(
                    &mut active.cache_lane,
                    KernelCacheLane::from_label(value)?,
                    "cache_lane",
                    line_number,
                )?,
                "sample_count" => set_optional_field(
                    &mut active.sample_count,
                    parse_report_usize("sample_count", value)?,
                    "sample_count",
                    line_number,
                )?,
                "iterations_per_sample" => set_optional_field(
                    &mut active.iterations_per_sample,
                    parse_report_usize("iterations_per_sample", value)?,
                    "iterations_per_sample",
                    line_number,
                )?,
                "resident_input_bytes" => set_optional_field(
                    &mut active.resident_input_bytes,
                    parse_report_usize("resident_input_bytes", value)?,
                    "resident_input_bytes",
                    line_number,
                )?,
                "peak_temporary_bytes" => set_optional_field(
                    &mut active.peak_temporary_bytes,
                    parse_report_usize("peak_temporary_bytes", value)?,
                    "peak_temporary_bytes",
                    line_number,
                )?,
                "output_bytes" => set_optional_field(
                    &mut active.output_bytes,
                    parse_report_usize("output_bytes", value)?,
                    "output_bytes",
                    line_number,
                )?,
                "warmup_output_digest" => set_optional_field(
                    &mut active.warmup_output_digest,
                    parse_report_sha256("warmup_output_digest", value)?,
                    "warmup_output_digest",
                    line_number,
                )?,
                "retained_output_digest" => set_optional_field(
                    &mut active.retained_output_digest,
                    parse_report_sha256("retained_output_digest", value)?,
                    "retained_output_digest",
                    line_number,
                )?,
                "correctness_tolerance_abs" => set_optional_field(
                    &mut active.correctness_tolerance_abs,
                    parse_report_f32("correctness_tolerance_abs", value)?,
                    "correctness_tolerance_abs",
                    line_number,
                )?,
                "correctness_tolerance_rel" => set_optional_field(
                    &mut active.correctness_tolerance_rel,
                    parse_report_f32("correctness_tolerance_rel", value)?,
                    "correctness_tolerance_rel",
                    line_number,
                )?,
                "alias_of" => {
                    active.alias_of = Some(KernelId::from_label(value)?);
                }
                "runtime_backend" => {
                    let runtime_backend =
                        decode_report_value("runtime_backend", value, line_number)?;
                    set_optional_field(
                        &mut active.runtime_backend,
                        parse_runtime_backend_label(&runtime_backend)?,
                        "runtime_backend",
                        line_number,
                    )?;
                }
                "materialization_break_even_calls" => set_optional_field(
                    &mut active.materialization_break_even_calls,
                    parse_report_f64("materialization_break_even_calls", value)?,
                    "materialization_break_even_calls",
                    line_number,
                )?,
                _ if key.starts_with("preparation_ns_") => {
                    let suffix = key.trim_start_matches("preparation_ns_");
                    active.preparation_ns.set(
                        "preparation_ns",
                        suffix,
                        parse_report_u64("measurement_summary_u64", value)?,
                        line_number,
                    )?;
                }
                _ if key.starts_with("execution_ns_") => {
                    let suffix = key.trim_start_matches("execution_ns_");
                    active.execution_ns.set(
                        "execution_ns",
                        suffix,
                        parse_report_u64("measurement_summary_u64", value)?,
                        line_number,
                    )?;
                }
                _ if key.starts_with("total_latency_ns_") => {
                    let suffix = key.trim_start_matches("total_latency_ns_");
                    active.total_latency_ns.set(
                        "total_latency_ns",
                        suffix,
                        parse_report_u64("measurement_summary_u64", value)?,
                        line_number,
                    )?;
                }
                _ if key.starts_with("vectors_per_second_") => {
                    let suffix = key.trim_start_matches("vectors_per_second_");
                    active.vectors_per_second.set(
                        "vectors_per_second",
                        suffix,
                        parse_report_f64("measurement_summary_f64", value)?,
                        line_number,
                    )?;
                }
                _ if key.starts_with("source_weights_per_second_") => {
                    let suffix = key.trim_start_matches("source_weights_per_second_");
                    active.source_weights_per_second.set(
                        "source_weights_per_second",
                        suffix,
                        parse_report_f64("measurement_summary_f64", value)?,
                        line_number,
                    )?;
                }
                _ if key.starts_with("effective_bytes_per_second_") => {
                    let suffix = key.trim_start_matches("effective_bytes_per_second_");
                    active.effective_bytes_per_second.set(
                        "effective_bytes_per_second",
                        suffix,
                        parse_report_f64("measurement_summary_f64", value)?,
                        line_number,
                    )?;
                }
                _ => {}
            }
        }
        ActiveReportSection::Additive(active) => {
            if line.starts_with("comparison:") {
                parse_additive_comparison_line(active, line, line_number)?;
            } else {
                let (key, value) = report_key_value(line, line_number)?;
                match key {
                    "timing_mode" => set_optional_field(
                        &mut active.timing_mode,
                        KernelTimingMode::from_label(value)?,
                        "timing_mode",
                        line_number,
                    )?,
                    "cache_lane" => set_optional_field(
                        &mut active.cache_lane,
                        KernelCacheLane::from_label(value)?,
                        "cache_lane",
                        line_number,
                    )?,
                    "nondominated_against_controls" => set_optional_field(
                        &mut active.nondominated_against_controls,
                        parse_report_bool("nondominated_against_controls", value)?,
                        "nondominated_against_controls",
                        line_number,
                    )?,
                    _ => {}
                }
            }
        }
        ActiveReportSection::AxisAlias(active) => {
            let (key, value) = report_key_value(line, line_number)?;
            match key {
                "timing_mode" => set_optional_field(
                    &mut active.timing_mode,
                    KernelTimingMode::from_label(value)?,
                    "timing_mode",
                    line_number,
                )?,
                "cache_lane" => set_optional_field(
                    &mut active.cache_lane,
                    KernelCacheLane::from_label(value)?,
                    "cache_lane",
                    line_number,
                )?,
                "shared_implementation" => set_optional_field(
                    &mut active.shared_implementation,
                    parse_report_bool("shared_implementation", value)?,
                    "shared_implementation",
                    line_number,
                )?,
                "digests_match" => set_optional_field(
                    &mut active.digests_match,
                    parse_report_bool("digests_match", value)?,
                    "digests_match",
                    line_number,
                )?,
                "resident_input_bytes_match" => set_optional_field(
                    &mut active.resident_input_bytes_match,
                    parse_report_bool("resident_input_bytes_match", value)?,
                    "resident_input_bytes_match",
                    line_number,
                )?,
                "peak_temporary_bytes_match" => set_optional_field(
                    &mut active.peak_temporary_bytes_match,
                    parse_report_bool("peak_temporary_bytes_match", value)?,
                    "peak_temporary_bytes_match",
                    line_number,
                )?,
                "latency_tie_within_noise" => set_optional_field(
                    &mut active.latency_tie_within_noise,
                    parse_report_bool("latency_tie_within_noise", value)?,
                    "latency_tie_within_noise",
                    line_number,
                )?,
                "throughput_tie_within_noise" => set_optional_field(
                    &mut active.throughput_tie_within_noise,
                    parse_report_bool("throughput_tie_within_noise", value)?,
                    "throughput_tie_within_noise",
                    line_number,
                )?,
                _ => {}
            }
        }
    }
    Ok(())
}

fn parse_artifact_header(
    line: &str,
) -> Result<Option<ArtifactIdentitySummaryBuilder>, LlmKernelBakeoffError> {
    let Some(label) = line
        .strip_prefix("[artifact=")
        .and_then(|value| value.strip_suffix(']'))
    else {
        return Ok(None);
    };
    Ok(Some(ArtifactIdentitySummaryBuilder::new(
        Sqk1ArtifactId::from_file_name(label)?,
    )))
}

fn parse_measurement_header(
    line: &str,
) -> Result<Option<MeasurementSummaryBuilder>, LlmKernelBakeoffError> {
    let Some(label) = line
        .strip_prefix("[measurement=")
        .and_then(|value| value.strip_suffix(']'))
    else {
        return Ok(None);
    };
    Ok(Some(MeasurementSummaryBuilder::new(
        KernelCaseDescriptor::from_label(label)?,
    )))
}

fn parse_axis_alias_header(
    line: &str,
) -> Result<Option<AxisAliasSummaryBuilder>, LlmKernelBakeoffError> {
    let Some(label) = line
        .strip_prefix("[axis-alias=")
        .and_then(|value| value.strip_suffix(']'))
    else {
        return Ok(None);
    };
    Ok(Some(AxisAliasSummaryBuilder::new(
        KernelCaseDescriptor::from_label(label)?,
    )?))
}

fn parse_additive_header(
    line: &str,
) -> Result<Option<SerializedAdditiveFindingSummaryBuilder>, LlmKernelBakeoffError> {
    let Some(label) = line
        .strip_prefix("[additive-finding=")
        .and_then(|value| value.strip_suffix(']'))
    else {
        return Ok(None);
    };
    Ok(Some(SerializedAdditiveFindingSummaryBuilder::new(
        KernelCaseDescriptor::from_label(label)?,
    )))
}

fn parse_additive_comparison_line(
    additive: &mut SerializedAdditiveFindingSummaryBuilder,
    line: &str,
    line_number: usize,
) -> Result<(), LlmKernelBakeoffError> {
    let mut parts = line.split(':');
    let Some("comparison") = parts.next() else {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line must start with comparison:".to_owned(),
        });
    };
    let candidate_kernel = KernelId::from_label(parts.next().ok_or_else(|| {
        LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line is missing the candidate kernel".to_owned(),
        }
    })?)?;
    if candidate_kernel != additive.candidate.kernel {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: format!(
                "comparison candidate {} does not match finding candidate {}",
                candidate_kernel.label(),
                additive.candidate.kernel.label()
            ),
        });
    }
    let control_kernel = KernelId::from_label(parts.next().ok_or_else(|| {
        LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line is missing the control kernel".to_owned(),
        }
    })?)?;
    let noise = parts
        .next()
        .ok_or_else(|| LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line is missing the noise field".to_owned(),
        })?;
    let candidate_dominates =
        parts
            .next()
            .ok_or_else(|| LlmKernelBakeoffError::MalformedSerializedReport {
                line_number,
                detail: "comparison line is missing the candidate_dominates field".to_owned(),
            })?;
    let control_dominates =
        parts
            .next()
            .ok_or_else(|| LlmKernelBakeoffError::MalformedSerializedReport {
                line_number,
                detail: "comparison line is missing the control_dominates field".to_owned(),
            })?;
    if parts.next().is_some() {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line has trailing fields".to_owned(),
        });
    }
    let (noise_key, noise_text) = report_key_value(noise, line_number)?;
    if noise_key != "noise" {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line must encode noise=...".to_owned(),
        });
    }
    let (candidate_key, candidate_dominates_text) =
        report_key_value(candidate_dominates, line_number)?;
    if candidate_key != "candidate_dominates" {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line must encode candidate_dominates=...".to_owned(),
        });
    }
    let (control_key, control_dominates_text) = report_key_value(control_dominates, line_number)?;
    if control_key != "control_dominates" {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "comparison line must encode control_dominates=...".to_owned(),
        });
    }
    let noise_fraction = parse_report_f64("comparison.noise", noise_text)?;
    let direction = ComparisonDirection::from_flags(
        parse_report_bool("candidate_dominates", candidate_dominates_text)?,
        parse_report_bool("control_dominates", control_dominates_text)?,
    )?;
    if additive
        .comparisons
        .insert(
            control_kernel,
            SerializedAdditiveComparison {
                control: control_kernel,
                noise_fraction,
                direction,
            },
        )
        .is_some()
    {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: format!(
                "duplicate additive comparison against {}",
                control_kernel.label()
            ),
        });
    }
    Ok(())
}

fn report_key_value(line: &str, line_number: usize) -> Result<(&str, &str), LlmKernelBakeoffError> {
    line.split_once('=')
        .ok_or_else(|| LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: "expected key=value".to_owned(),
        })
}

fn parse_report_bool(field: &'static str, value: &str) -> Result<bool, LlmKernelBakeoffError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(LlmKernelBakeoffError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        }),
    }
}

fn parse_report_usize(field: &'static str, value: &str) -> Result<usize, LlmKernelBakeoffError> {
    value
        .parse::<usize>()
        .map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        })
}

fn parse_report_u64(field: &'static str, value: &str) -> Result<u64, LlmKernelBakeoffError> {
    value
        .parse::<u64>()
        .map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        })
}

fn parse_report_f32(field: &'static str, value: &str) -> Result<f32, LlmKernelBakeoffError> {
    value
        .parse::<f32>()
        .map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        })
}

fn parse_report_f64(field: &'static str, value: &str) -> Result<f64, LlmKernelBakeoffError> {
    value
        .parse::<f64>()
        .map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        })
}

fn parse_report_hex_u64(field: &'static str, value: &str) -> Result<u64, LlmKernelBakeoffError> {
    let text = value.strip_prefix("0x").unwrap_or(value);
    u64::from_str_radix(text, 16).map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
        field,
        value: value.to_owned(),
    })
}

fn parse_report_sha256(field: &'static str, value: &str) -> Result<String, LlmKernelBakeoffError> {
    decode_sha256_hex(value).map_err(|_| LlmKernelBakeoffError::InvalidSerializedReportField {
        field,
        value: value.to_owned(),
    })?;
    Ok(value.to_owned())
}

fn parse_runtime_backend_label(value: &str) -> Result<KernelSimdBackend, LlmKernelBakeoffError> {
    if value.is_empty() {
        return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
            field: "runtime_backend",
            value: value.to_owned(),
        });
    }
    Ok(if value == "scalar" {
        KernelSimdBackend::Scalar
    } else {
        KernelSimdBackend::SafeVectorized {
            runtime_label: value.to_owned(),
        }
    })
}

fn decode_report_value(
    field: &'static str,
    value: &str,
    _line_number: usize,
) -> Result<String, LlmKernelBakeoffError> {
    let mut decoded = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            decoded.push(ch);
            continue;
        }
        let escaped =
            chars
                .next()
                .ok_or_else(|| LlmKernelBakeoffError::InvalidSerializedReportField {
                    field,
                    value: value.to_owned(),
                })?;
        match escaped {
            '\\' => decoded.push('\\'),
            'n' => decoded.push('\n'),
            'r' => decoded.push('\r'),
            ']' => decoded.push(']'),
            _ => {
                return Err(LlmKernelBakeoffError::InvalidSerializedReportField {
                    field,
                    value: value.to_owned(),
                });
            }
        }
    }
    Ok(decoded)
}

fn set_optional_field<T>(
    slot: &mut Option<T>,
    value: T,
    field: &'static str,
    line_number: usize,
) -> Result<(), LlmKernelBakeoffError> {
    if slot.replace(value).is_some() {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: format!("duplicate field {field}"),
        });
    }
    Ok(())
}

fn set_optional_field_dynamic<T>(
    slot: &mut Option<T>,
    value: T,
    field: &str,
    line_number: usize,
) -> Result<(), LlmKernelBakeoffError> {
    if slot.replace(value).is_some() {
        return Err(LlmKernelBakeoffError::MalformedSerializedReport {
            line_number,
            detail: format!("duplicate field {field}"),
        });
    }
    Ok(())
}

fn missing_section_field(section: &str, field: &str, line_number: usize) -> LlmKernelBakeoffError {
    LlmKernelBakeoffError::MalformedSerializedReport {
        line_number,
        detail: format!("{section} is missing field {field}"),
    }
}

struct BenchmarkWorkItem {
    artifact_index: usize,
    record_index: usize,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
}

impl BenchmarkWorkItem {
    fn descriptor(
        &self,
        artifact: &Sqk1Artifact,
        record: &Sqk1ArtifactRecord,
    ) -> KernelCaseDescriptor {
        KernelCaseDescriptor {
            artifact_id: artifact.artifact_id,
            tensor: record.tensor,
            representation: record.case.representation,
            kernel: self.kernel,
        }
    }
}

enum PreparedKernelState {
    None,
    DenseWeights(Vec<f32>),
    Bitplanes(BitplaneState),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KernelPreparationOwnership {
    None,
    DenseWeights,
    Bitplanes,
}

impl KernelPreparationOwnership {
    const fn for_kernel(kernel: KernelId) -> Self {
        match kernel {
            KernelId::F32Owner | KernelId::MaterializeThenF32 => Self::DenseWeights,
            KernelId::PackedBitplaneAdd | KernelId::AxisAdd | KernelId::Interaction => {
                Self::Bitplanes
            }
            KernelId::Int2Lut | KernelId::U4Lut | KernelId::AddLut => Self::None,
        }
    }

    fn prepare(
        self,
        case: &QuantizedKernelCase,
    ) -> Result<PreparedKernelState, LlmKernelBakeoffError> {
        match self {
            Self::None => Ok(PreparedKernelState::None),
            Self::DenseWeights => Ok(PreparedKernelState::DenseWeights(
                case.materialize_dense_weights()?,
            )),
            Self::Bitplanes => Ok(PreparedKernelState::Bitplanes(prepare_bitplanes(case)?)),
        }
    }

    fn prepared_state_bytes(
        self,
        case: &QuantizedKernelCase,
    ) -> Result<usize, LlmKernelBakeoffError> {
        match self {
            Self::None => Ok(0),
            Self::DenseWeights => case.dense_weight_bytes(),
            Self::Bitplanes => case.bitplane_state_bytes(),
        }
    }

    const fn is_unprepared_direct_control(self) -> bool {
        matches!(self, Self::None)
    }

    fn steady_state_resident_input_bytes(
        self,
        case: &QuantizedKernelCase,
    ) -> Result<usize, LlmKernelBakeoffError> {
        match self {
            Self::None => Ok(case.canonical_input_bytes()),
            Self::DenseWeights => case
                .activation_bytes()
                .checked_add(case.dense_weight_bytes()?)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "steady-state resident input bytes",
                )),
            Self::Bitplanes => {
                let bitplane_bytes = case.bitplane_state_bytes()?;
                case.activation_bytes()
                    .checked_add(case.metadata_bytes())
                    .and_then(|subtotal| subtotal.checked_add(bitplane_bytes))
                    .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                        "steady-state resident input bytes",
                    ))
            }
        }
    }
}

struct BitplaneState {
    x_bits: Vec<u8>,
    y_bits: Vec<u8>,
}

fn expected_model_sha256_bytes() -> Result<[u8; 32], LlmKernelBakeoffError> {
    let spec = model_weights_spec()?;
    let bytes = decode_sha256_hex(spec.expected_sha256)?;
    let mut digest = [0_u8; 32];
    digest.copy_from_slice(&bytes);
    Ok(digest)
}

fn model_weights_spec() -> Result<ArtifactSpec, LlmKernelBakeoffError> {
    evaluation_artifact_manifest()
        .into_iter()
        .find(|spec| spec.relative_path.ends_with("model.safetensors"))
        .ok_or_else(|| {
            LlmKernelBakeoffError::BenchmarkRejected(
                "model.safetensors is absent from the frozen artifact manifest".to_owned(),
            )
        })
}

fn config_spec() -> Result<ArtifactSpec, LlmKernelBakeoffError> {
    evaluation_artifact_manifest()
        .into_iter()
        .find(|spec| spec.relative_path.ends_with("config.json"))
        .ok_or_else(|| {
            LlmKernelBakeoffError::BenchmarkRejected(
                "config.json is absent from the frozen artifact manifest".to_owned(),
            )
        })
}

fn read_verified_artifact(
    repo_root: &Path,
    suffix: &str,
) -> Result<Vec<u8>, LlmKernelBakeoffError> {
    let spec = if suffix == "model.safetensors" {
        model_weights_spec()?
    } else if suffix == "config.json" {
        config_spec()?
    } else {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
            "unsupported artifact suffix {suffix}"
        )));
    };
    let path = repo_root.join(spec.relative_path);
    let bytes = fs::read(&path).map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    let _verified = verify_artifact_bytes(spec, &bytes)?;
    Ok(bytes)
}

fn frozen_kernel_tensor_specs(
    config: &FrozenLlamaConfig,
) -> Result<Vec<crate::ProjectionTensorSpec>, LlmKernelBakeoffError> {
    let specs = projection_tensor_specs(config)?;
    let frozen = Sqk1TensorTag::ALL
        .into_iter()
        .map(|tensor| {
            specs
                .iter()
                .find(|spec| spec.name == tensor.tensor_name())
                .cloned()
                .ok_or_else(|| {
                    LlmKernelBakeoffError::MissingTensor(tensor.tensor_name().to_owned())
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(frozen)
}

fn load_frozen_tensor_values(
    tensors: &SafeTensors<'_>,
    tensor: Sqk1TensorTag,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    let view = tensors
        .tensor(tensor.tensor_name())
        .map_err(|_| LlmKernelBakeoffError::MissingTensor(tensor.tensor_name().to_owned()))?;
    if view.dtype() != Dtype::BF16 {
        return Err(LlmKernelBakeoffError::InvalidTensorDtype {
            name: tensor.tensor_name().to_owned(),
            actual: format!("{:?}", view.dtype()),
        });
    }
    let expected_shape = vec![tensor.rows(), tensor.columns()];
    let actual_shape = view.shape().to_vec();
    if actual_shape != expected_shape {
        return Err(LlmKernelBakeoffError::InvalidTensorShape {
            name: tensor.tensor_name().to_owned(),
            expected: expected_shape,
            actual: actual_shape,
        });
    }
    let expected_bytes = tensor
        .rows()
        .checked_mul(tensor.columns())
        .and_then(|count| count.checked_mul(std::mem::size_of::<u16>()))
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "tensor byte length",
        ))?;
    if view.data().len() != expected_bytes {
        return Err(LlmKernelBakeoffError::InvalidTensorDataLength {
            name: tensor.tensor_name().to_owned(),
            expected: expected_bytes,
            actual: view.data().len(),
        });
    }
    let mut values = Vec::with_capacity(tensor.rows() * tensor.columns());
    for chunk in view.data().chunks_exact(2) {
        let bits = u16::from_le_bytes([chunk[0], chunk[1]]);
        values.push(bf16::from_bits(bits).to_f32());
    }
    Ok(values)
}

fn quantize_tensor_case(
    values: &[f32],
    rows: usize,
    columns: usize,
    group_size: usize,
    representation: Sqk1RepresentationTag,
) -> Result<(Vec<u8>, Vec<f32>), LlmKernelBakeoffError> {
    if !columns.is_multiple_of(group_size) {
        return Err(LlmKernelBakeoffError::InvalidKernelCase(
            "tensor columns must be divisible by the group size".to_owned(),
        ));
    }
    if values.len()
        != rows
            .checked_mul(columns)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "tensor value count",
            ))?
    {
        return Err(LlmKernelBakeoffError::InvalidKernelCase(
            "tensor values length disagrees with the frozen shape".to_owned(),
        ));
    }
    let group_count =
        rows.checked_mul(columns / group_size)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "quantized group count",
            ))?;
    let mut ordinals = Vec::with_capacity(values.len());
    let mut metadata = Vec::with_capacity(group_count * representation.metadata_values_per_group());
    for row in 0..rows {
        let row_start = row
            .checked_mul(columns)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("row start"))?;
        let row_end = row_start
            .checked_add(columns)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("row end"))?;
        for group in values[row_start..row_end].chunks_exact(group_size) {
            match representation {
                Sqk1RepresentationTag::UniformInt2 => {
                    let quantized = quantize_uniform_affine_group(group, 4)?;
                    ordinals.extend(quantized.ordinals);
                    metadata.push(quantized.minimum);
                    metadata.push(quantized.scale);
                }
                Sqk1RepresentationTag::UnrestrictedFourLevel => {
                    let quantized = quantize_unrestricted_four_level_group(group)?;
                    ordinals.extend(quantized.ordinals);
                    metadata.extend_from_slice(&quantized.levels);
                }
                Sqk1RepresentationTag::AdditiveFourLevel => {
                    let quantized = quantize_optimal_additive_group(group)?;
                    ordinals.extend(quantized.ordinals);
                    metadata.push(quantized.midpoint);
                    metadata.push(quantized.outer_offset);
                    metadata.push(quantized.inner_offset);
                }
            }
        }
    }
    Ok((ordinals, metadata))
}

fn persist_generated_artifact(
    repo_root: &Path,
    generated: &GeneratedSqk1Artifact,
) -> Result<(), LlmKernelBakeoffError> {
    let path = repo_root.join(&generated.report.relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    let rewrite = match fs::read(&path) {
        Ok(existing) => existing != generated.bytes,
        Err(_) => true,
    };
    if rewrite {
        fs::write(path, &generated.bytes)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    Ok(())
}

fn cargo_lock_sha256(repo_root: &Path) -> Result<String, LlmKernelBakeoffError> {
    let path = repo_root.join("Cargo.lock");
    let bytes = fs::read(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            LlmKernelBakeoffError::BenchmarkRejected(
                "Cargo.lock must exist on disk for benchmark provenance".to_owned(),
            )
        } else {
            LlmKernelBakeoffError::Io(error.to_string())
        }
    })?;
    Ok(sha256_hex(&bytes))
}

fn current_executable_sha256() -> Result<String, LlmKernelBakeoffError> {
    let path =
        std::env::current_exe().map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    let bytes = fs::read(&path).map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    Ok(sha256_hex(&bytes))
}

fn normalized_build_configuration() -> String {
    let mut lines = Vec::new();
    push_build_configuration_entry(
        &mut lines,
        "compile_profile",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    );
    push_build_configuration_entry(
        &mut lines,
        "cfg_debug_assertions",
        if cfg!(debug_assertions) {
            "true"
        } else {
            "false"
        },
    );
    push_build_configuration_entry(
        &mut lines,
        "cfg_test",
        if cfg!(test) { "true" } else { "false" },
    );
    push_build_configuration_env(&mut lines, "PROFILE", option_env!("PROFILE"));
    push_build_configuration_env(&mut lines, "DEBUG", option_env!("DEBUG"));
    push_build_configuration_env(&mut lines, "OPT_LEVEL", option_env!("OPT_LEVEL"));
    push_build_configuration_env(&mut lines, "RUSTFLAGS", option_env!("RUSTFLAGS"));
    push_build_configuration_env(
        &mut lines,
        "CARGO_ENCODED_RUSTFLAGS",
        option_env!("CARGO_ENCODED_RUSTFLAGS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS",
        option_env!("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_OPT_LEVEL",
        option_env!("CARGO_PROFILE_RELEASE_OPT_LEVEL"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_DEBUG",
        option_env!("CARGO_PROFILE_RELEASE_DEBUG"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS",
        option_env!("CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS",
        option_env!("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_LTO",
        option_env!("CARGO_PROFILE_RELEASE_LTO"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_PANIC",
        option_env!("CARGO_PROFILE_RELEASE_PANIC"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_INCREMENTAL",
        option_env!("CARGO_PROFILE_RELEASE_INCREMENTAL"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_CODEGEN_UNITS",
        option_env!("CARGO_PROFILE_RELEASE_CODEGEN_UNITS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_RPATH",
        option_env!("CARGO_PROFILE_RELEASE_RPATH"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_STRIP",
        option_env!("CARGO_PROFILE_RELEASE_STRIP"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO",
        option_env!("CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_ARCH",
        option_env!("CARGO_CFG_TARGET_ARCH"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_ENV",
        option_env!("CARGO_CFG_TARGET_ENV"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_FEATURE",
        option_env!("CARGO_CFG_TARGET_FEATURE"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_OS",
        option_env!("CARGO_CFG_TARGET_OS"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_POINTER_WIDTH",
        option_env!("CARGO_CFG_TARGET_POINTER_WIDTH"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_CFG_TARGET_VENDOR",
        option_env!("CARGO_CFG_TARGET_VENDOR"),
    );
    push_build_configuration_env(
        &mut lines,
        "CARGO_BUILD_TARGET",
        option_env!("CARGO_BUILD_TARGET"),
    );
    push_build_configuration_env(&mut lines, "TARGET", option_env!("TARGET"));
    lines.join("\n")
}

fn push_build_configuration_entry(lines: &mut Vec<String>, key: &str, value: &str) {
    lines.push(format!("{key}={value}"));
}

fn push_build_configuration_env(lines: &mut Vec<String>, key: &str, value: Option<&'static str>) {
    push_build_configuration_entry(lines, key, value.unwrap_or(""));
}

fn source_build_identity(repo_root: &Path) -> Result<String, LlmKernelBakeoffError> {
    let mut files = vec![repo_root.join("Cargo.toml")];
    collect_source_identity_files(&repo_root.join("src"), &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for path in files {
        let relative = path
            .strip_prefix(repo_root)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        let relative_text = relative.to_string_lossy().replace('/', "\\");
        hasher.update(relative_text.as_bytes());
        hasher.update([0_u8]);
        hasher
            .update(fs::read(&path).map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?);
        hasher.update([0_u8]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn collect_source_identity_files(
    directory: &Path,
    files: &mut Vec<std::path::PathBuf>,
) -> Result<(), LlmKernelBakeoffError> {
    for entry in
        fs::read_dir(directory).map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?
    {
        let entry = entry.map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        let file_type = entry
            .file_type()
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        if file_type.is_dir() {
            collect_source_identity_files(&entry.path(), files)?;
        } else if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "rs")
        {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn gather_host_environment() -> Result<HostEnvironment, LlmKernelBakeoffError> {
    let target_arch = std::env::consts::ARCH.to_owned();
    let target_os = std::env::consts::OS.to_owned();
    let target_env = if cfg!(target_env = "msvc") {
        "msvc".to_owned()
    } else {
        "unknown".to_owned()
    };
    let target_triple = format!("{target_arch}-pc-{target_os}-{target_env}");
    if target_triple != "x86_64-pc-windows-msvc" {
        return Err(LlmKernelBakeoffError::UnsupportedHostTarget(target_triple));
    }
    let rustc_version =
        command_output_text("rustc", &["-Vv"]).unwrap_or_else(|_| "unavailable".to_owned());
    let processor_identifier =
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".to_owned());
    let available_parallelism = std::thread::available_parallelism()
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?
        .get();
    let core_ids = core_affinity::get_core_ids().unwrap_or_default();
    let logical_processor_count = core_ids.len().max(available_parallelism);
    let power_policy = command_output_text("powercfg", &["/GETACTIVESCHEME"])
        .unwrap_or_else(|_| "unavailable".to_owned());
    Ok(HostEnvironment {
        target_triple: "x86_64-pc-windows-msvc".to_owned(),
        target_arch,
        target_os,
        target_env,
        rustc_version,
        processor_identifier,
        available_parallelism,
        logical_processor_count,
        detected_feature_labels: detected_feature_labels(),
        runtime_backend: detect_runtime_backend(),
        power_policy,
        release_profile: !cfg!(debug_assertions),
        thread_affinity_pinned: false,
        pinned_logical_core: None,
    })
}

fn pin_benchmark_thread(host: &mut HostEnvironment) {
    if let Some(core) = core_affinity::get_core_ids().and_then(|ids| ids.into_iter().next()) {
        if core_affinity::set_for_current(core) {
            host.thread_affinity_pinned = true;
            host.pinned_logical_core = Some(core.id);
        }
    }
}

fn detected_feature_labels() -> Vec<String> {
    let mut labels = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("sse4.2") {
            labels.push("sse4.2".to_owned());
        }
        if std::arch::is_x86_feature_detected!("avx") {
            labels.push("avx".to_owned());
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            labels.push("avx2".to_owned());
        }
        if std::arch::is_x86_feature_detected!("fma") {
            labels.push("fma".to_owned());
        }
        if std::arch::is_x86_feature_detected!("bmi1") {
            labels.push("bmi1".to_owned());
        }
        if std::arch::is_x86_feature_detected!("bmi2") {
            labels.push("bmi2".to_owned());
        }
        if std::arch::is_x86_feature_detected!("lzcnt") {
            labels.push("lzcnt".to_owned());
        }
    }
    labels
}

fn detect_runtime_backend() -> KernelSimdBackend {
    #[cfg(target_arch = "x86_64")]
    {
        let arch = PulpArch::new();
        let label = format!("{arch:?}");
        if matches!(arch, PulpArch::Scalar) {
            KernelSimdBackend::Scalar
        } else {
            KernelSimdBackend::SafeVectorized {
                runtime_label: label,
            }
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        KernelSimdBackend::Scalar
    }
}

fn validate_safe_vector_backend() -> Result<KernelSimdBackend, LlmKernelBakeoffError> {
    #[cfg(target_arch = "x86_64")]
    {
        if !std::arch::is_x86_feature_detected!("avx2") {
            return Err(LlmKernelBakeoffError::MissingAvx2);
        }
        let backend = detect_runtime_backend();
        if !backend.is_vectorized() {
            return Err(LlmKernelBakeoffError::MissingSafeVectorBackend);
        }
        Ok(backend)
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        Err(LlmKernelBakeoffError::UnsupportedHostTarget(
            std::env::consts::ARCH.to_owned(),
        ))
    }
}

fn build_benchmark_work_items(
    mode: KernelBakeoffMode,
    artifacts: &[Sqk1Artifact],
) -> Vec<BenchmarkWorkItem> {
    let mut items = Vec::new();
    for (artifact_index, artifact) in artifacts.iter().enumerate() {
        if matches!(mode, KernelBakeoffMode::QuickDiagnostic)
            && artifact.artifact_id.lane != Sqk1Lane::Actual
        {
            continue;
        }
        for (record_index, record) in artifact.records.iter().enumerate() {
            if matches!(mode, KernelBakeoffMode::QuickDiagnostic)
                && record.tensor != QUICK_ONLY_TENSOR
            {
                continue;
            }
            for kernel in applicable_kernels(record.case.representation) {
                let timing_modes = if matches!(mode, KernelBakeoffMode::QuickDiagnostic) {
                    vec![KernelTimingMode::SteadyState]
                } else {
                    vec![KernelTimingMode::OneShot, KernelTimingMode::SteadyState]
                };
                let cache_lanes = if matches!(mode, KernelBakeoffMode::QuickDiagnostic) {
                    vec![KernelCacheLane::WarmCache]
                } else {
                    vec![KernelCacheLane::WarmCache, KernelCacheLane::ColdCache]
                };
                for timing_mode in timing_modes {
                    for cache_lane in &cache_lanes {
                        items.push(BenchmarkWorkItem {
                            artifact_index,
                            record_index,
                            kernel,
                            timing_mode,
                            cache_lane: *cache_lane,
                        });
                    }
                }
            }
        }
    }
    items
}

fn applicable_kernels(representation: Sqk1RepresentationTag) -> Vec<KernelId> {
    match representation {
        Sqk1RepresentationTag::UniformInt2 => vec![
            KernelId::F32Owner,
            KernelId::Int2Lut,
            KernelId::MaterializeThenF32,
        ],
        Sqk1RepresentationTag::UnrestrictedFourLevel => vec![
            KernelId::F32Owner,
            KernelId::U4Lut,
            KernelId::Interaction,
            KernelId::MaterializeThenF32,
        ],
        Sqk1RepresentationTag::AdditiveFourLevel => vec![
            KernelId::F32Owner,
            KernelId::AddLut,
            KernelId::PackedBitplaneAdd,
            KernelId::Interaction,
            KernelId::MaterializeThenF32,
        ],
    }
}

fn append_axis_alias_measurements(measurements: &mut Vec<KernelMeasurement>) {
    let aliases = measurements
        .iter()
        .filter(|measurement| measurement.descriptor.kernel == KernelId::PackedBitplaneAdd)
        .cloned()
        .map(|mut measurement| {
            measurement.descriptor.kernel = KernelId::AxisAdd;
            measurement.alias_of = Some(KernelId::PackedBitplaneAdd);
            measurement
        })
        .collect::<Vec<_>>();
    measurements.extend(aliases);
}

fn shuffle_work_items(items: &mut [BenchmarkWorkItem], mut state: u64) {
    for index in (1..items.len()).rev() {
        state = next_random(state);
        let swap_index =
            usize::try_from(state % u64::try_from(index + 1).unwrap_or(1)).unwrap_or(0);
        items.swap(index, swap_index);
    }
}

fn next_random(mut state: u64) -> u64 {
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    state.wrapping_mul(ACTIVATION_MULTIPLIER)
}

fn measure_kernel(
    descriptor: KernelCaseDescriptor,
    case: &QuantizedKernelCase,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    mode: KernelBakeoffMode,
) -> Result<KernelMeasurement, LlmKernelBakeoffError> {
    let reference = reference_owner_output(case)?;
    let reference_digest = digest_f32s_hex(&reference);
    let tolerance_abs = output_tolerance(case.columns, 0.0);
    let tolerance_rel = output_tolerance(case.columns, 1.0);

    let warmup_execution = execute_sample(case, descriptor.kernel, timing_mode, cache_lane, 1)?;
    verify_kernel_output_with_reference(case, &reference, &warmup_execution.output)?;
    let warmup_output_digest = digest_f32s_hex(&warmup_execution.output);
    if warmup_output_digest.is_empty() || reference_digest.is_empty() {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "warmup digest must not be empty".to_owned(),
        ));
    }

    let iterations_per_sample = calibrate_iterations(
        case,
        descriptor.kernel,
        timing_mode,
        cache_lane,
        mode.target_sample_ns(),
    )?;
    let mut preparation_samples = Vec::with_capacity(mode.sample_count());
    let mut execution_samples = Vec::with_capacity(mode.sample_count());
    let mut total_latency_samples = Vec::with_capacity(mode.sample_count());
    let mut vector_throughputs = Vec::with_capacity(mode.sample_count());
    let mut weight_throughputs = Vec::with_capacity(mode.sample_count());
    let mut byte_throughputs = Vec::with_capacity(mode.sample_count());
    let mut retained_output_digest = String::new();
    let weight_count_f64 = case.weight_count()? as f64;
    let resident_input_bytes = resident_input_bytes(case, descriptor.kernel, timing_mode)?;
    let peak_temporary_bytes = peak_temporary_bytes(case, descriptor.kernel, timing_mode)?;
    let alias_of = descriptor.kernel.alias_of();

    for _ in 0..mode.sample_count() {
        let sample = execute_sample(
            case,
            descriptor.kernel,
            timing_mode,
            cache_lane,
            iterations_per_sample,
        )?;
        verify_kernel_output_with_reference(case, &reference, &sample.output)?;
        retained_output_digest = digest_f32s_hex(&sample.output);
        preparation_samples.push(normalize_ns_per_call(
            sample.preparation_ns,
            iterations_per_sample,
        )?);
        execution_samples.push(normalize_ns_per_call(
            sample.execution_ns,
            iterations_per_sample,
        )?);
        total_latency_samples.push(normalize_ns_per_call(
            sample.total_ns,
            iterations_per_sample,
        )?);
        vector_throughputs.push(
            f64::from(
                u32::try_from(iterations_per_sample)
                    .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("iterations to u32"))?,
            ) * 1.0e9
                / sample.total_ns.max(1) as f64,
        );
        weight_throughputs.push(
            (f64::from(
                u32::try_from(iterations_per_sample)
                    .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("iterations to u32"))?,
            ) * weight_count_f64
                * 1.0e9)
                / sample.total_ns.max(1) as f64,
        );
        byte_throughputs.push(
            (f64::from(
                u32::try_from(iterations_per_sample)
                    .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("iterations to u32"))?,
            ) * resident_input_bytes as f64
                * 1.0e9)
                / sample.total_ns.max(1) as f64,
        );
    }

    Ok(KernelMeasurement {
        descriptor,
        timing_mode,
        cache_lane,
        sample_count: mode.sample_count(),
        iterations_per_sample,
        resident_input_bytes,
        peak_temporary_bytes,
        output_bytes: case.rows * std::mem::size_of::<f32>(),
        warmup_output_digest,
        retained_output_digest,
        preparation_ns: summarize_u64(&preparation_samples)?,
        execution_ns: summarize_u64(&execution_samples)?,
        total_latency_ns: summarize_u64(&total_latency_samples)?,
        vectors_per_second: summarize_f64(&vector_throughputs)?,
        source_weights_per_second: summarize_f64(&weight_throughputs)?,
        effective_bytes_per_second: summarize_f64(&byte_throughputs)?,
        correctness_tolerance_abs: tolerance_abs,
        correctness_tolerance_rel: tolerance_rel,
        alias_of,
        backend: validate_safe_vector_backend()?,
        materialization_break_even_calls: None,
    })
}

struct SampleExecution {
    output: Vec<f32>,
    preparation_ns: u64,
    execution_ns: u64,
    total_ns: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SampleExecutionPlan {
    prepare_resident_state: bool,
    prepare_each_iteration: bool,
    thrash_before_prepare: bool,
    thrash_before_execute: bool,
}

impl SampleExecutionPlan {
    const fn for_modes(timing_mode: KernelTimingMode, cache_lane: KernelCacheLane) -> Self {
        match (timing_mode, cache_lane) {
            (KernelTimingMode::OneShot, KernelCacheLane::WarmCache) => Self {
                prepare_resident_state: false,
                prepare_each_iteration: true,
                thrash_before_prepare: false,
                thrash_before_execute: false,
            },
            (KernelTimingMode::OneShot, KernelCacheLane::ColdCache) => Self {
                prepare_resident_state: false,
                prepare_each_iteration: true,
                thrash_before_prepare: true,
                thrash_before_execute: false,
            },
            (KernelTimingMode::SteadyState, KernelCacheLane::WarmCache) => Self {
                prepare_resident_state: true,
                prepare_each_iteration: false,
                thrash_before_prepare: false,
                thrash_before_execute: false,
            },
            (KernelTimingMode::SteadyState, KernelCacheLane::ColdCache) => Self {
                prepare_resident_state: true,
                prepare_each_iteration: false,
                thrash_before_prepare: false,
                thrash_before_execute: true,
            },
        }
    }

    #[cfg(test)]
    fn sequence_events(self) -> Vec<SampleExecutionEvent> {
        let mut events = Vec::new();
        if self.prepare_resident_state {
            events.push(SampleExecutionEvent::PrepareResidentState);
        }
        if self.thrash_before_prepare {
            events.push(SampleExecutionEvent::ThrashCache);
        }
        if self.prepare_each_iteration {
            events.push(SampleExecutionEvent::PrepareTimedState);
        }
        if self.thrash_before_execute {
            events.push(SampleExecutionEvent::ThrashCache);
        }
        events.push(SampleExecutionEvent::ExecutePreparedState);
        events
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SampleExecutionEvent {
    PrepareResidentState,
    ThrashCache,
    PrepareTimedState,
    ExecutePreparedState,
}

fn calibrate_iterations(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    target_sample_ns: u64,
) -> Result<usize, LlmKernelBakeoffError> {
    if cache_lane == KernelCacheLane::ColdCache {
        return Ok(1);
    }
    let calibration_target_ns = target_sample_ns
        .checked_mul(WARM_CALIBRATION_HEADROOM_NUMERATOR)
        .and_then(|value| value.checked_div(WARM_CALIBRATION_HEADROOM_DENOMINATOR))
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "warm calibration target",
        ))?;
    let mut iterations = 1_usize;
    loop {
        let sample = execute_sample(case, kernel, timing_mode, cache_lane, iterations)?;
        if sample.total_ns >= calibration_target_ns {
            return Ok(iterations);
        }
        iterations =
            next_calibration_iterations(sample.total_ns, calibration_target_ns, iterations)?;
    }
}

fn execute_sample(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
    cache_lane: KernelCacheLane,
    iterations: usize,
) -> Result<SampleExecution, LlmKernelBakeoffError> {
    let plan = SampleExecutionPlan::for_modes(timing_mode, cache_lane);
    let steady_prepared = if plan.prepare_resident_state {
        Some(prepare_kernel_state(case, kernel)?)
    } else {
        None
    };
    let mut last_output = Vec::new();
    let mut preparation_total = 0_u128;
    let mut execution_total = 0_u128;
    let mut observable = 0_u64;
    for _ in 0..iterations {
        if plan.thrash_before_prepare {
            thrash_cache();
        }
        let prepared_storage;
        let prepared = if plan.prepare_each_iteration {
            let prepare_started = Instant::now();
            prepared_storage = prepare_kernel_state(case, kernel)?;
            preparation_total = preparation_total
                .checked_add(prepare_started.elapsed().as_nanos())
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "preparation timing",
                ))?;
            &prepared_storage
        } else {
            steady_prepared.as_ref().ok_or_else(|| {
                LlmKernelBakeoffError::BenchmarkRejected(
                    "steady-state execution is missing prepared state".to_owned(),
                )
            })?
        };
        if plan.thrash_before_execute {
            thrash_cache();
        }
        let execution_started = Instant::now();
        last_output = execute_with_prepared_state(case, kernel, prepared)?;
        execution_total = execution_total
            .checked_add(execution_started.elapsed().as_nanos())
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "execution timing",
            ))?;
        observable = observable
            .wrapping_add(u64::from(last_output.len() as u32))
            .wrapping_add(u64::from(last_output.first().unwrap_or(&0.0).to_bits()))
            .wrapping_add(u64::from(last_output.last().unwrap_or(&0.0).to_bits()));
    }
    black_box(observable);
    let preparation_ns = duration_ns(preparation_total)?;
    let execution_ns = duration_ns(execution_total)?;
    let total_ns = preparation_ns.checked_add(execution_ns).ok_or(
        LlmKernelBakeoffError::ArithmeticOverflow("total sample timing"),
    )?;
    Ok(SampleExecution {
        output: last_output,
        preparation_ns,
        execution_ns,
        total_ns,
    })
}

fn is_matched_additive_control(candidate: &KernelMeasurement, control: &KernelMeasurement) -> bool {
    if control.timing_mode != candidate.timing_mode
        || control.cache_lane != candidate.cache_lane
        || control.descriptor.artifact_id != candidate.descriptor.artifact_id
        || control.descriptor.tensor != candidate.descriptor.tensor
        || control.descriptor.kernel == candidate.descriptor.kernel
    {
        return false;
    }
    match control.descriptor.kernel {
        KernelId::Int2Lut => {
            control.descriptor.representation == Sqk1RepresentationTag::UniformInt2
        }
        KernelId::U4Lut => {
            control.descriptor.representation == Sqk1RepresentationTag::UnrestrictedFourLevel
        }
        KernelId::Interaction => {
            control.descriptor.representation == candidate.descriptor.representation
        }
        KernelId::PackedBitplaneAdd | KernelId::F32Owner => {
            control.descriptor.representation == Sqk1RepresentationTag::AdditiveFourLevel
        }
        _ => false,
    }
}

fn execute_with_prepared_state(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    prepared: &PreparedKernelState,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    ensure_kernel_supported(case.representation, kernel)?;
    let arch = PulpArch::new();
    arch.dispatch(KernelDispatch {
        case,
        kernel,
        prepared,
    })
}

struct KernelDispatch<'a> {
    case: &'a QuantizedKernelCase,
    kernel: KernelId,
    prepared: &'a PreparedKernelState,
}

impl WithSimd for KernelDispatch<'_> {
    type Output = Result<Vec<f32>, LlmKernelBakeoffError>;

    fn with_simd<S: Simd>(self, simd: S) -> Self::Output {
        match self.kernel {
            KernelId::F32Owner | KernelId::MaterializeThenF32 => {
                let dense = match self.prepared {
                    PreparedKernelState::DenseWeights(weights) => weights.as_slice(),
                    PreparedKernelState::None | PreparedKernelState::Bitplanes(_) => {
                        return Err(LlmKernelBakeoffError::BenchmarkRejected(
                            "dense kernels require materialized weights".to_owned(),
                        ))
                    }
                };
                dense_matvec_with_simd(
                    simd,
                    dense,
                    self.case.rows,
                    self.case.columns,
                    &self.case.activations,
                )
            }
            KernelId::Int2Lut | KernelId::U4Lut | KernelId::AddLut => {
                lut_matvec_with_simd(simd, self.case)
            }
            KernelId::PackedBitplaneAdd | KernelId::AxisAdd => {
                let planes = match self.prepared {
                    PreparedKernelState::Bitplanes(bitplanes) => bitplanes,
                    PreparedKernelState::None | PreparedKernelState::DenseWeights(_) => {
                        return Err(LlmKernelBakeoffError::BenchmarkRejected(
                            "bitplane kernels require bitplane state".to_owned(),
                        ))
                    }
                };
                additive_bitplane_matvec_with_simd(simd, self.case, planes)
            }
            KernelId::Interaction => {
                let planes = match self.prepared {
                    PreparedKernelState::Bitplanes(bitplanes) => bitplanes,
                    PreparedKernelState::None | PreparedKernelState::DenseWeights(_) => {
                        return Err(LlmKernelBakeoffError::BenchmarkRejected(
                            "interaction kernels require bitplane state".to_owned(),
                        ))
                    }
                };
                interaction_matvec_with_simd(simd, self.case, planes)
            }
        }
    }
}

fn ensure_kernel_supported(
    representation: Sqk1RepresentationTag,
    kernel: KernelId,
) -> Result<(), LlmKernelBakeoffError> {
    let supported = match representation {
        Sqk1RepresentationTag::UniformInt2 => matches!(
            kernel,
            KernelId::F32Owner | KernelId::Int2Lut | KernelId::MaterializeThenF32
        ),
        Sqk1RepresentationTag::UnrestrictedFourLevel => matches!(
            kernel,
            KernelId::F32Owner
                | KernelId::U4Lut
                | KernelId::Interaction
                | KernelId::MaterializeThenF32
        ),
        Sqk1RepresentationTag::AdditiveFourLevel => matches!(
            kernel,
            KernelId::F32Owner
                | KernelId::AddLut
                | KernelId::PackedBitplaneAdd
                | KernelId::AxisAdd
                | KernelId::Interaction
                | KernelId::MaterializeThenF32
        ),
    };
    if supported {
        Ok(())
    } else {
        Err(LlmKernelBakeoffError::UnsupportedKernel {
            kernel,
            representation,
        })
    }
}

fn prepare_bitplanes(case: &QuantizedKernelCase) -> Result<BitplaneState, LlmKernelBakeoffError> {
    let bit_count = case.weight_count()?;
    let plane_bytes = bit_count.div_ceil(8);
    let mut x_bits = vec![0_u8; plane_bytes];
    let mut y_bits = vec![0_u8; plane_bytes];
    for index in 0..bit_count {
        let ordinal = packed_two_bit_ordinal(&case.packed_ordinals, index);
        if ordinal & 1 != 0 {
            x_bits[index / 8] |= 1 << (index % 8);
        }
        if ordinal & 2 != 0 {
            y_bits[index / 8] |= 1 << (index % 8);
        }
    }
    Ok(BitplaneState { x_bits, y_bits })
}

#[allow(clippy::needless_range_loop)]
fn dense_matvec_with_simd<S: Simd>(
    simd: S,
    weights: &[f32],
    rows: usize,
    columns: usize,
    activations: &[f32],
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    let expected = rows
        .checked_mul(columns)
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "dense matvec size",
        ))?;
    if weights.len() != expected || activations.len() != columns {
        return Err(LlmKernelBakeoffError::InvalidKernelCase(
            "dense kernel inputs disagree with the matrix shape".to_owned(),
        ));
    }
    let mut output = vec![0.0_f32; rows];
    for row in 0..rows {
        let row_start = row
            .checked_mul(columns)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("dense row start"))?;
        output[row] =
            simd_dot_with_simd(simd, &weights[row_start..row_start + columns], activations);
    }
    Ok(output)
}

#[allow(clippy::needless_range_loop)]
fn lut_matvec_with_simd<S: Simd>(
    simd: S,
    case: &QuantizedKernelCase,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    let mut output = vec![0.0_f32; case.rows];
    let groups_per_row = case.groups_per_row()?;
    let mut weights = [0.0_f32; 64];
    let packed_group_bytes = case.group_size.div_ceil(4);
    let packed_row_bytes = case.columns.div_ceil(4);
    for row in 0..case.rows {
        let row_packed_start =
            row.checked_mul(packed_row_bytes)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "row packed start",
                ))?;
        let mut row_sum = 0.0_f32;
        for group in 0..groups_per_row {
            let group_index = row
                .checked_mul(groups_per_row)
                .and_then(|value| value.checked_add(group))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group index"))?;
            let group_packed_start = row_packed_start
                .checked_add(group * packed_group_bytes)
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "group packed start",
                ))?;
            let levels = case.levels_for_group(group_index)?;
            let group_packed_end = group_packed_start.checked_add(packed_group_bytes).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("group packed end"),
            )?;
            decode_packed_group_weights(
                levels,
                &case.packed_ordinals[group_packed_start..group_packed_end],
                case.group_size,
                &mut weights[..case.group_size],
            );
            let activation_start = group.checked_mul(case.group_size).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("activation start"),
            )?;
            row_sum += simd_dot_with_simd(
                simd,
                &weights[..case.group_size],
                &case.activations[activation_start..activation_start + case.group_size],
            );
        }
        output[row] = row_sum;
    }
    Ok(output)
}

#[allow(clippy::needless_range_loop)]
fn additive_bitplane_matvec_with_simd<S: Simd>(
    simd: S,
    case: &QuantizedKernelCase,
    bitplanes: &BitplaneState,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    let mut output = vec![0.0_f32; case.rows];
    let groups_per_row = case.groups_per_row()?;
    let mut x_mask = [0.0_f32; 64];
    let mut y_mask = [0.0_f32; 64];
    let row_bitplane_bytes = case.columns.div_ceil(8);
    for row in 0..case.rows {
        let row_bit_offset = row.checked_mul(row_bitplane_bytes).ok_or(
            LlmKernelBakeoffError::ArithmeticOverflow("bitplane row offset"),
        )?;
        let mut row_sum = 0.0_f32;
        for group in 0..groups_per_row {
            let group_index = row
                .checked_mul(groups_per_row)
                .and_then(|value| value.checked_add(group))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group index"))?;
            let group_bit_offset = row_bit_offset
                .checked_add(group * case.group_size.div_ceil(8))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "group bit offset",
                ))?;
            expand_mask(
                &bitplanes.x_bits[group_bit_offset..group_bit_offset + case.group_size.div_ceil(8)],
                case.group_size,
                &mut x_mask[..case.group_size],
            );
            expand_mask(
                &bitplanes.y_bits[group_bit_offset..group_bit_offset + case.group_size.div_ceil(8)],
                case.group_size,
                &mut y_mask[..case.group_size],
            );
            let [base, x_delta, y_delta] = case.additive_coefficients(group_index)?;
            let activation_start = group.checked_mul(case.group_size).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("activation start"),
            )?;
            let activation_group =
                &case.activations[activation_start..activation_start + case.group_size];
            let sum_all = simd_sum_with_simd(simd, activation_group);
            let sum_x = simd_dot_with_simd(simd, &x_mask[..case.group_size], activation_group);
            let sum_y = simd_dot_with_simd(simd, &y_mask[..case.group_size], activation_group);
            row_sum += base.mul_add(sum_all, x_delta.mul_add(sum_x, y_delta * sum_y));
        }
        output[row] = row_sum;
    }
    Ok(output)
}

#[allow(clippy::needless_range_loop)]
fn interaction_matvec_with_simd<S: Simd>(
    simd: S,
    case: &QuantizedKernelCase,
    bitplanes: &BitplaneState,
) -> Result<Vec<f32>, LlmKernelBakeoffError> {
    let mut output = vec![0.0_f32; case.rows];
    let groups_per_row = case.groups_per_row()?;
    let mut x_mask = [0.0_f32; 64];
    let mut y_mask = [0.0_f32; 64];
    let mut xy_mask = [0.0_f32; 64];
    let row_bitplane_bytes = case.columns.div_ceil(8);
    for row in 0..case.rows {
        let row_bit_offset = row.checked_mul(row_bitplane_bytes).ok_or(
            LlmKernelBakeoffError::ArithmeticOverflow("bitplane row offset"),
        )?;
        let mut row_sum = 0.0_f32;
        for group in 0..groups_per_row {
            let group_index = row
                .checked_mul(groups_per_row)
                .and_then(|value| value.checked_add(group))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("group index"))?;
            let group_bit_offset = row_bit_offset
                .checked_add(group * case.group_size.div_ceil(8))
                .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                    "group bit offset",
                ))?;
            expand_mask(
                &bitplanes.x_bits[group_bit_offset..group_bit_offset + case.group_size.div_ceil(8)],
                case.group_size,
                &mut x_mask[..case.group_size],
            );
            expand_mask(
                &bitplanes.y_bits[group_bit_offset..group_bit_offset + case.group_size.div_ceil(8)],
                case.group_size,
                &mut y_mask[..case.group_size],
            );
            for element in 0..case.group_size {
                xy_mask[element] = x_mask[element] * y_mask[element];
            }
            let [base, x_delta, y_delta, xy_delta] = case.interaction_coefficients(group_index)?;
            let activation_start = group.checked_mul(case.group_size).ok_or(
                LlmKernelBakeoffError::ArithmeticOverflow("activation start"),
            )?;
            let activation_group =
                &case.activations[activation_start..activation_start + case.group_size];
            let sum_all = simd_sum_with_simd(simd, activation_group);
            let sum_x = simd_dot_with_simd(simd, &x_mask[..case.group_size], activation_group);
            let sum_y = simd_dot_with_simd(simd, &y_mask[..case.group_size], activation_group);
            let sum_xy = simd_dot_with_simd(simd, &xy_mask[..case.group_size], activation_group);
            row_sum += base.mul_add(
                sum_all,
                x_delta.mul_add(sum_x, y_delta.mul_add(sum_y, xy_delta * sum_xy)),
            );
        }
        output[row] = row_sum;
    }
    Ok(output)
}

fn simd_dot_with_simd<S: Simd>(simd: S, lhs: &[f32], rhs: &[f32]) -> f32 {
    debug_assert_eq!(lhs.len(), rhs.len());
    let (lhs_head, lhs_tail) = S::as_simd_f32s(lhs);
    let (rhs_head, rhs_tail) = S::as_simd_f32s(rhs);
    let mut acc = simd.splat_f32s(0.0);
    for (&left, &right) in lhs_head.iter().zip(rhs_head) {
        acc = simd.add_f32s(acc, simd.mul_f32s(left, right));
    }
    let mut total = simd.reduce_sum_f32s(acc);
    for (&left, &right) in lhs_tail.iter().zip(rhs_tail) {
        total += left * right;
    }
    total
}

fn simd_sum_with_simd<S: Simd>(simd: S, values: &[f32]) -> f32 {
    let (head, tail) = S::as_simd_f32s(values);
    let mut acc = simd.splat_f32s(0.0);
    for &value in head {
        acc = simd.add_f32s(acc, value);
    }
    let mut total = simd.reduce_sum_f32s(acc);
    for &value in tail {
        total += value;
    }
    total
}

fn decode_packed_group_weights(
    levels: [f32; 4],
    packed: &[u8],
    group_size: usize,
    target: &mut [f32],
) {
    for (element, weight) in target.iter_mut().enumerate().take(group_size) {
        let ordinal = packed_two_bit_ordinal(packed, element);
        *weight = levels[usize::from(ordinal)];
    }
}

fn expand_mask(source: &[u8], bit_count: usize, target: &mut [f32]) {
    for (index, value) in target[..bit_count].iter_mut().enumerate() {
        *value = if source[index / 8] & (1 << (index % 8)) != 0 {
            1.0
        } else {
            0.0
        };
    }
}

fn verify_kernel_output(
    case: &QuantizedKernelCase,
    output: &[f32],
) -> Result<(), LlmKernelBakeoffError> {
    let reference = reference_owner_output(case)?;
    verify_kernel_output_with_reference(case, &reference, output)
}

fn verify_kernel_output_with_reference(
    case: &QuantizedKernelCase,
    reference: &[f32],
    output: &[f32],
) -> Result<(), LlmKernelBakeoffError> {
    if reference.len() != output.len() {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "kernel output length disagrees with the reference owner".to_owned(),
        ));
    }
    let abs_tolerance = output_tolerance(case.columns, 0.0);
    let rel_tolerance = output_tolerance(case.columns, 1.0);
    for (&expected, &actual) in reference.iter().zip(output) {
        let allowed = abs_tolerance + rel_tolerance * expected.abs().max(1.0);
        if (expected - actual).abs() > allowed {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "kernel output {actual:.12e} exceeded the owner tolerance {allowed:.12e} around {expected:.12e}"
            )));
        }
    }
    Ok(())
}

fn output_tolerance(columns: usize, owner_magnitude: f32) -> f32 {
    OUTPUT_TOLERANCE_MULTIPLIER * columns as f32 * f32::EPSILON * owner_magnitude.max(1.0)
}

fn resident_input_bytes(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
) -> Result<usize, LlmKernelBakeoffError> {
    let ownership = KernelPreparationOwnership::for_kernel(kernel);
    match timing_mode {
        KernelTimingMode::OneShot => Ok(case.canonical_input_bytes()),
        KernelTimingMode::SteadyState => ownership.steady_state_resident_input_bytes(case),
    }
}

const LUT_DECODE_SCRATCH_BYTES: usize = std::mem::size_of::<[f32; 64]>();
const ADDITIVE_BITPLANE_SCRATCH_BYTES: usize = LUT_DECODE_SCRATCH_BYTES * 2;
const INTERACTION_SCRATCH_BYTES: usize = LUT_DECODE_SCRATCH_BYTES * 3;

const fn execution_scratch_bytes(kernel: KernelId) -> usize {
    match kernel {
        KernelId::Int2Lut | KernelId::U4Lut | KernelId::AddLut => LUT_DECODE_SCRATCH_BYTES,
        KernelId::PackedBitplaneAdd | KernelId::AxisAdd => ADDITIVE_BITPLANE_SCRATCH_BYTES,
        KernelId::Interaction => INTERACTION_SCRATCH_BYTES,
        KernelId::F32Owner | KernelId::MaterializeThenF32 => 0,
    }
}

fn peak_temporary_bytes(
    case: &QuantizedKernelCase,
    kernel: KernelId,
    timing_mode: KernelTimingMode,
) -> Result<usize, LlmKernelBakeoffError> {
    let ownership = KernelPreparationOwnership::for_kernel(kernel);
    match timing_mode {
        KernelTimingMode::OneShot => ownership
            .prepared_state_bytes(case)?
            .checked_add(execution_scratch_bytes(kernel))
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "peak temporary bytes",
            )),
        KernelTimingMode::SteadyState => Ok(execution_scratch_bytes(kernel)),
    }
}

fn artifact_records_payload_bytes(records: &[Sqk1ArtifactRecord]) -> usize {
    records
        .iter()
        .map(|record| record.case.canonical_input_bytes())
        .sum()
}

fn artifact_generation_peak_bytes(
    stable_bytes: usize,
    completed_record_bytes: usize,
    in_flight_case_bytes: usize,
    scratch_bytes: usize,
) -> Result<usize, LlmKernelBakeoffError> {
    stable_bytes
        .checked_add(completed_record_bytes)
        .and_then(|subtotal| subtotal.checked_add(in_flight_case_bytes))
        .and_then(|subtotal| subtotal.checked_add(scratch_bytes))
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "artifact generation peak bytes",
        ))
}

fn axis_alias_check_passes(check: &AxisAliasCheck) -> bool {
    check.shared_implementation
        && check.digests_match
        && check.resident_input_bytes_match
        && check.peak_temporary_bytes_match
        && check.latency_tie_within_noise
        && check.throughput_tie_within_noise
}

fn zero_cost_noise_fraction(
    left: &DistributionSummaryU64,
    right: &DistributionSummaryU64,
) -> Result<f64, LlmKernelBakeoffError> {
    if left.median == 0 || right.median == 0 {
        return Ok(0.0);
    }
    kernel_noise_fraction(left, right)
}

fn summaries_tie_within_noise_u64(
    left: &DistributionSummaryU64,
    right: &DistributionSummaryU64,
) -> Result<bool, LlmKernelBakeoffError> {
    let noise = kernel_noise_fraction(left, right)?;
    Ok((left.median as f64) <= right.median as f64 * (1.0 + noise)
        && (right.median as f64) <= left.median as f64 * (1.0 + noise))
}

fn summaries_tie_within_noise_f64(
    left: &DistributionSummaryF64,
    right: &DistributionSummaryF64,
) -> Result<bool, LlmKernelBakeoffError> {
    let noise = kernel_noise_fraction_f64(left, right)?;
    Ok(left.median >= right.median * (1.0 - noise) && right.median >= left.median * (1.0 - noise))
}

fn normalize_ns_per_call(
    total_ns: u64,
    iterations_per_sample: usize,
) -> Result<u64, LlmKernelBakeoffError> {
    let iterations = u128::try_from(iterations_per_sample)
        .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("iterations to u128"))?;
    if iterations == 0 {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "iterations per sample must be positive".to_owned(),
        ));
    }
    duration_ns(
        (u128::from(total_ns) + (iterations / 2))
            .checked_div(iterations)
            .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
                "normalized per-call duration",
            ))?,
    )
}

fn next_calibration_iterations(
    total_ns: u64,
    target_sample_ns: u64,
    iterations: usize,
) -> Result<usize, LlmKernelBakeoffError> {
    let growth = if total_ns == 0 {
        2_u64
    } else {
        u64::max(2, target_sample_ns.div_ceil(total_ns))
    };
    iterations
        .checked_mul(
            usize::try_from(growth)
                .map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("growth to usize"))?,
        )
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow(
            "iterations per sample",
        ))
}

fn thrash_cache() {
    let mut buffer = vec![0_u8; CACHE_THRASH_BYTES];
    let mut state = 0_u8;
    for byte in &mut buffer {
        state = state.wrapping_add(*byte).wrapping_add(1);
        *byte = state;
    }
    black_box(buffer);
}

fn summarize_u64(values: &[u64]) -> Result<DistributionSummaryU64, LlmKernelBakeoffError> {
    if values.is_empty() {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "summary requires at least one sample".to_owned(),
        ));
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let median = percentile_u64(&sorted, 50)?;
    let deviations = sorted
        .iter()
        .map(|&value| value.abs_diff(median))
        .collect::<Vec<_>>();
    let mut deviations_sorted = deviations;
    deviations_sorted.sort_unstable();
    Ok(DistributionSummaryU64 {
        sample_count: sorted.len(),
        median,
        p5: percentile_u64(&sorted, 5)?,
        p95: percentile_u64(&sorted, 95)?,
        minimum: *sorted.first().ok_or_else(|| {
            LlmKernelBakeoffError::BenchmarkRejected("u64 summary contains no values".to_owned())
        })?,
        mad: percentile_u64(&deviations_sorted, 50)?,
    })
}

fn summarize_f64(values: &[f64]) -> Result<DistributionSummaryF64, LlmKernelBakeoffError> {
    if values.is_empty()
        || values
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "floating summaries require finite positive values".to_owned(),
        ));
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = percentile_f64(&sorted, 50)?;
    let mut deviations = sorted
        .iter()
        .map(|value| (value - median).abs())
        .collect::<Vec<_>>();
    deviations.sort_by(f64::total_cmp);
    Ok(DistributionSummaryF64 {
        sample_count: sorted.len(),
        median,
        p5: percentile_f64(&sorted, 5)?,
        p95: percentile_f64(&sorted, 95)?,
        minimum: *sorted.first().ok_or_else(|| {
            LlmKernelBakeoffError::BenchmarkRejected("f64 summary contains no values".to_owned())
        })?,
        mad: percentile_f64(&deviations, 50)?,
    })
}

fn percentile_u64(sorted: &[u64], percentile: usize) -> Result<u64, LlmKernelBakeoffError> {
    let index = nearest_rank_index(sorted.len(), percentile)?;
    sorted.get(index).copied().ok_or_else(|| {
        LlmKernelBakeoffError::BenchmarkRejected("u64 percentile out of range".to_owned())
    })
}

fn percentile_f64(sorted: &[f64], percentile: usize) -> Result<f64, LlmKernelBakeoffError> {
    let index = nearest_rank_index(sorted.len(), percentile)?;
    sorted.get(index).copied().ok_or_else(|| {
        LlmKernelBakeoffError::BenchmarkRejected("f64 percentile out of range".to_owned())
    })
}

fn nearest_rank_index(length: usize, percentile: usize) -> Result<usize, LlmKernelBakeoffError> {
    if length == 0 || percentile == 0 || percentile > 100 {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "nearest-rank percentiles require 1..=100 over a nonempty sample".to_owned(),
        ));
    }
    let rank = percentile
        .checked_mul(length)
        .and_then(|value| value.checked_add(99))
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("percentile rank"))?
        / 100;
    rank.checked_sub(1).ok_or_else(|| {
        LlmKernelBakeoffError::BenchmarkRejected("percentile rank underflowed".to_owned())
    })
}

fn compute_additive_findings(
    measurements: &[KernelMeasurement],
) -> Result<Vec<MatchedAdditiveFinding>, LlmKernelBakeoffError> {
    let mut findings = Vec::new();
    for measurement in measurements.iter().filter(|measurement| {
        matches!(
            measurement.descriptor.kernel,
            KernelId::AddLut | KernelId::PackedBitplaneAdd
        )
    }) {
        let candidate = &measurement.descriptor;
        let controls = measurements
            .iter()
            .filter(|other| is_matched_additive_control(measurement, other))
            .cloned()
            .collect::<Vec<_>>();
        let comparisons = controls
            .into_iter()
            .map(|control| compare_kernel_measurements(measurement, &control))
            .collect::<Result<Vec<_>, _>>()?;
        let nondominated = comparisons
            .iter()
            .all(|comparison| !comparison.control_dominates_candidate);
        findings.push(MatchedAdditiveFinding {
            candidate: candidate.clone(),
            timing_mode: measurement.timing_mode,
            cache_lane: measurement.cache_lane,
            nondominated_against_controls: nondominated,
            comparisons,
        });
    }
    Ok(findings)
}

fn compute_axis_alias_checks(
    measurements: &[KernelMeasurement],
) -> Result<Vec<AxisAliasCheck>, LlmKernelBakeoffError> {
    let axis_measurements = measurements
        .iter()
        .filter(|measurement| measurement.descriptor.kernel == KernelId::AxisAdd)
        .collect::<Vec<_>>();
    let packed_measurements = measurements
        .iter()
        .filter(|measurement| measurement.descriptor.kernel == KernelId::PackedBitplaneAdd)
        .collect::<Vec<_>>();
    if axis_measurements.len() != packed_measurements.len() {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "AXIS-ADD and PACKED-BITPLANE-ADD must appear in matched pairs".to_owned(),
        ));
    }
    let mut checks = Vec::new();
    for axis in axis_measurements {
        let Some(packed) = measurements.iter().find(|measurement| {
            measurement.descriptor.artifact_id == axis.descriptor.artifact_id
                && measurement.descriptor.tensor == axis.descriptor.tensor
                && measurement.timing_mode == axis.timing_mode
                && measurement.cache_lane == axis.cache_lane
                && measurement.descriptor.kernel == KernelId::PackedBitplaneAdd
        }) else {
            return Err(LlmKernelBakeoffError::BenchmarkRejected(format!(
                "missing PACKED-BITPLANE-ADD alias pair for {}",
                axis.descriptor.label()
            )));
        };
        checks.push(AxisAliasCheck {
            packed_descriptor: packed.descriptor.clone(),
            axis_descriptor: axis.descriptor.clone(),
            timing_mode: axis.timing_mode,
            cache_lane: axis.cache_lane,
            shared_implementation: axis.alias_of == Some(KernelId::PackedBitplaneAdd),
            digests_match: axis.retained_output_digest == packed.retained_output_digest,
            resident_input_bytes_match: axis.resident_input_bytes == packed.resident_input_bytes,
            peak_temporary_bytes_match: axis.peak_temporary_bytes == packed.peak_temporary_bytes,
            latency_tie_within_noise: summaries_tie_within_noise_u64(
                &axis.total_latency_ns,
                &packed.total_latency_ns,
            )?,
            throughput_tie_within_noise: summaries_tie_within_noise_f64(
                &axis.vectors_per_second,
                &packed.vectors_per_second,
            )?,
        });
    }
    Ok(checks)
}

pub fn compare_kernel_measurements(
    candidate: &KernelMeasurement,
    control: &KernelMeasurement,
) -> Result<KernelComparison, LlmKernelBakeoffError> {
    let noise_fraction =
        kernel_noise_fraction(&candidate.total_latency_ns, &control.total_latency_ns)?;
    let candidate_dominates_control = kernel_measurement_dominates(candidate, control)?;
    let control_dominates_candidate = kernel_measurement_dominates(control, candidate)?;
    Ok(KernelComparison {
        candidate: candidate.descriptor.clone(),
        control: control.descriptor.clone(),
        timing_mode: candidate.timing_mode,
        cache_lane: candidate.cache_lane,
        noise_fraction,
        candidate_dominates_control,
        control_dominates_candidate,
    })
}

pub fn kernel_measurement_dominates(
    left: &KernelMeasurement,
    right: &KernelMeasurement,
) -> Result<bool, LlmKernelBakeoffError> {
    let latency_noise = kernel_noise_fraction(&left.total_latency_ns, &right.total_latency_ns)?;
    let throughput_noise =
        kernel_noise_fraction_f64(&left.vectors_per_second, &right.vectors_per_second)?;
    let prep_noise = zero_cost_noise_fraction(&left.preparation_ns, &right.preparation_ns)?;

    let latency_no_worse = left.total_latency_ns.median as f64
        <= right.total_latency_ns.median as f64 * (1.0 + latency_noise);
    let latency_strict = (left.total_latency_ns.median as f64)
        < right.total_latency_ns.median as f64 * (1.0 - latency_noise);
    let throughput_no_worse = left.vectors_per_second.median
        >= right.vectors_per_second.median * (1.0 - throughput_noise);
    let throughput_strict =
        left.vectors_per_second.median > right.vectors_per_second.median * (1.0 + throughput_noise);
    let prep_no_worse = left.preparation_ns.median as f64
        <= right.preparation_ns.median as f64 * (1.0 + prep_noise);
    let prep_strict = (left.preparation_ns.median as f64)
        < right.preparation_ns.median as f64 * (1.0 - prep_noise);
    let resident_no_worse = left.resident_input_bytes <= right.resident_input_bytes;
    let resident_strict = left.resident_input_bytes < right.resident_input_bytes;
    let temp_no_worse = left.peak_temporary_bytes <= right.peak_temporary_bytes;
    let temp_strict = left.peak_temporary_bytes < right.peak_temporary_bytes;

    Ok(latency_no_worse
        && throughput_no_worse
        && prep_no_worse
        && resident_no_worse
        && temp_no_worse
        && (latency_strict || throughput_strict || prep_strict || resident_strict || temp_strict))
}

pub fn kernel_noise_fraction(
    left: &DistributionSummaryU64,
    right: &DistributionSummaryU64,
) -> Result<f64, LlmKernelBakeoffError> {
    if left.median == 0 || right.median == 0 {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "zero or nonfinite medians reject the report".to_owned(),
        ));
    }
    Ok((left.mad as f64 / left.median as f64 + right.mad as f64 / right.median as f64).max(0.01))
}

pub fn kernel_noise_fraction_f64(
    left: &DistributionSummaryF64,
    right: &DistributionSummaryF64,
) -> Result<f64, LlmKernelBakeoffError> {
    if left.median <= 0.0
        || right.median <= 0.0
        || !left.median.is_finite()
        || !right.median.is_finite()
    {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "zero or nonfinite medians reject the report".to_owned(),
        ));
    }
    Ok(((left.mad / left.median) + (right.mad / right.median)).max(0.01))
}

fn apply_materialization_break_even(measurements: &mut [KernelMeasurement]) {
    let snapshot = measurements.to_vec();
    for measurement in measurements
        .iter_mut()
        .filter(|measurement| measurement.descriptor.kernel == KernelId::MaterializeThenF32)
    {
        let one_shot = snapshot.iter().find(|other| {
            other.descriptor == measurement.descriptor
                && other.timing_mode == KernelTimingMode::OneShot
                && other.cache_lane == measurement.cache_lane
        });
        let steady = snapshot.iter().find(|other| {
            other.descriptor == measurement.descriptor
                && other.timing_mode == KernelTimingMode::SteadyState
                && other.cache_lane == measurement.cache_lane
        });
        let direct = snapshot
            .iter()
            .filter(|other| {
                other.descriptor.artifact_id == measurement.descriptor.artifact_id
                    && other.descriptor.tensor == measurement.descriptor.tensor
                    && other.descriptor.representation == measurement.descriptor.representation
                    && other.timing_mode == KernelTimingMode::SteadyState
                    && other.cache_lane == measurement.cache_lane
                    && KernelPreparationOwnership::for_kernel(other.descriptor.kernel)
                        .is_unprepared_direct_control()
            })
            .min_by_key(|candidate| candidate.total_latency_ns.median);
        if let (Some(one_shot), Some(steady), Some(direct)) = (one_shot, steady, direct) {
            measurement.materialization_break_even_calls = Some(materialization_break_even_calls(
                one_shot.preparation_ns.median as f64,
                steady.total_latency_ns.median as f64,
                direct.total_latency_ns.median as f64,
            ));
        }
    }
}

fn materialization_break_even_calls(
    preparation_ns: f64,
    materialized_latency_ns: f64,
    direct_latency_ns: f64,
) -> f64 {
    if direct_latency_ns <= materialized_latency_ns {
        f64::INFINITY
    } else {
        preparation_ns / (direct_latency_ns - materialized_latency_ns)
    }
}

#[derive(Clone, Copy)]
struct BenchmarkIdentityInputs<'a> {
    tool_version: &'a str,
    source_build_identity: &'a str,
    executable_sha256: &'a str,
    build_configuration: &'a str,
    cargo_lock_sha256: &'a str,
}

fn benchmark_identity(
    mode: KernelBakeoffMode,
    host: &HostEnvironment,
    artifacts: &[ArtifactGenerationReport],
    measurements: &[KernelMeasurement],
    inputs: BenchmarkIdentityInputs<'_>,
) -> Result<String, LlmKernelBakeoffError> {
    let BenchmarkIdentityInputs {
        tool_version,
        source_build_identity,
        executable_sha256,
        build_configuration,
        cargo_lock_sha256,
    } = inputs;
    let mut fingerprint = String::new();
    writeln!(fingerprint, "schema={LLM_KERNEL_BAKEOFF_SCHEMA_VERSION}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "tool_version={tool_version}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "source_build_identity={source_build_identity}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "executable_sha256={executable_sha256}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        fingerprint,
        "build_configuration={}",
        encode_value(build_configuration)
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "cargo_lock_sha256={cargo_lock_sha256}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "mode={}", mode.label())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "release_profile={}", host.release_profile)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "target={}", host.target_triple)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "rustc={}", host.rustc_version)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "cpu={}", host.processor_identifier)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        fingerprint,
        "features={}",
        host.detected_feature_labels.join(",")
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "backend={}", host.runtime_backend.label())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "power_policy={}", host.power_policy)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(
        fingerprint,
        "thread_affinity_pinned={}",
        host.thread_affinity_pinned
    )
    .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    if let Some(core) = host.pinned_logical_core {
        writeln!(fingerprint, "pinned_logical_core={core}")
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    writeln!(fingerprint, "sample_count={}", mode.sample_count())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "target_sample_ns={}", mode.target_sample_ns())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "random_seed={:#018x}", mode.random_seed())
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "warmup_passes=1")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "benchmark_threads=1")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(fingerprint, "cache_thrash_bytes={CACHE_THRASH_BYTES}")
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    for artifact in artifacts {
        writeln!(
            fingerprint,
            "artifact={} {} {}",
            artifact.artifact_id.file_name(),
            artifact.bytes,
            artifact.sha256
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    for measurement in measurements {
        writeln!(
            fingerprint,
            "case={}|{}|{}|{}|{}",
            measurement.descriptor.label(),
            measurement.timing_mode.label(),
            measurement.cache_lane.label(),
            measurement.sample_count,
            measurement.backend.label()
        )
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    }
    Ok(sha256_hex(fingerprint.as_bytes()))
}

fn write_summary_u64(
    output: &mut String,
    label: &str,
    summary: &DistributionSummaryU64,
) -> Result<(), LlmKernelBakeoffError> {
    writeln!(output, "{label}_median={}", summary.median)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_p5={}", summary.p5)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_p95={}", summary.p95)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_minimum={}", summary.minimum)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_mad={}", summary.mad)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    Ok(())
}

fn write_summary_f64(
    output: &mut String,
    label: &str,
    summary: &DistributionSummaryF64,
) -> Result<(), LlmKernelBakeoffError> {
    writeln!(output, "{label}_median={:.12e}", summary.median)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_p5={:.12e}", summary.p5)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_p95={:.12e}", summary.p95)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_minimum={:.12e}", summary.minimum)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    writeln!(output, "{label}_mad={:.12e}", summary.mad)
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    Ok(())
}

fn take_bytes<'a>(
    bytes: &'a [u8],
    start: usize,
    length: usize,
    context: &'static str,
) -> Result<&'a [u8], LlmKernelBakeoffError> {
    let end = start
        .checked_add(length)
        .ok_or(LlmKernelBakeoffError::ArithmeticOverflow("slice end"))?;
    bytes
        .get(start..end)
        .ok_or(LlmKernelBakeoffError::Sqk1UnexpectedEof(context))
}

fn read_u16_le(
    bytes: &[u8],
    start: usize,
    context: &'static str,
) -> Result<u16, LlmKernelBakeoffError> {
    let mut raw = [0_u8; 2];
    raw.copy_from_slice(take_bytes(bytes, start, 2, context)?);
    Ok(u16::from_le_bytes(raw))
}

fn read_u32_le(
    bytes: &[u8],
    start: usize,
    context: &'static str,
) -> Result<u32, LlmKernelBakeoffError> {
    let mut raw = [0_u8; 4];
    raw.copy_from_slice(take_bytes(bytes, start, 4, context)?);
    Ok(u32::from_le_bytes(raw))
}

fn read_u64_le(
    bytes: &[u8],
    start: usize,
    context: &'static str,
) -> Result<u64, LlmKernelBakeoffError> {
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(take_bytes(bytes, start, 8, context)?);
    Ok(u64::from_le_bytes(raw))
}

fn digest_f32s_hex(values: &[f32]) -> String {
    let mut hasher = Sha256::new();
    for &value in values {
        hasher.update(value.to_bits().to_le_bytes());
    }
    format!("{:x}", hasher.finalize())
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().fold(
        String::with_capacity(bytes.len() * 2),
        |mut output, byte| {
            let _ = write!(output, "{byte:02x}");
            output
        },
    )
}

fn decode_sha256_hex(text: &str) -> Result<Vec<u8>, LlmKernelBakeoffError> {
    if text.len() != 64 {
        return Err(LlmKernelBakeoffError::BenchmarkRejected(
            "SHA-256 text must contain exactly 64 hexadecimal characters".to_owned(),
        ));
    }
    let mut bytes = Vec::with_capacity(32);
    for index in (0..text.len()).step_by(2) {
        let byte = u8::from_str_radix(&text[index..index + 2], 16)
            .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

fn encode_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace(']', "\\]")
}

fn command_output_text(program: &str, args: &[&str]) -> Result<String, LlmKernelBakeoffError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| LlmKernelBakeoffError::Io(error.to_string()))?;
    if !output.status.success() {
        return Err(LlmKernelBakeoffError::Io(format!(
            "{program} exited with {}",
            output.status
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn duration_ns(nanos: u128) -> Result<u64, LlmKernelBakeoffError> {
    u64::try_from(nanos).map_err(|_| LlmKernelBakeoffError::ArithmeticOverflow("timing to u64"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_case(
        representation: Sqk1RepresentationTag,
        rows: usize,
        columns: usize,
        group_size: usize,
    ) -> QuantizedKernelCase {
        let weight_count = rows * columns;
        let ordinals = (0..weight_count)
            .map(|index| [0_u8, 1, 2, 3][index % 4])
            .collect::<Vec<_>>();
        let packed_ordinals = pack_two_bit_ordinals(&ordinals).expect("pack ordinals");
        let groups_per_row = columns / group_size;
        let group_count = rows * groups_per_row;
        let mut metadata = Vec::new();
        for group_index in 0..group_count {
            match representation {
                Sqk1RepresentationTag::UniformInt2 => {
                    metadata.extend_from_slice(&[-1.0 + group_index as f32 * 0.1, 0.75]);
                }
                Sqk1RepresentationTag::UnrestrictedFourLevel => {
                    metadata.extend_from_slice(&[-3.0, -1.0, 1.5, 4.0]);
                }
                Sqk1RepresentationTag::AdditiveFourLevel => {
                    metadata.extend_from_slice(&[1.0 + group_index as f32 * 0.05, 2.0, 0.5]);
                }
            }
        }
        let activations = (0..columns)
            .map(|index| (index as f32 - (columns / 2) as f32) / columns as f32)
            .collect::<Vec<_>>();
        QuantizedKernelCase {
            representation,
            rows,
            columns,
            group_size,
            packed_ordinals,
            metadata,
            activations,
        }
    }

    fn fake_summary_u64(median: u64, mad: u64) -> DistributionSummaryU64 {
        DistributionSummaryU64 {
            sample_count: 30,
            median,
            p5: median,
            p95: median,
            minimum: median,
            mad,
        }
    }

    fn fake_summary_f64(median: f64, mad: f64) -> DistributionSummaryF64 {
        DistributionSummaryF64 {
            sample_count: 30,
            median,
            p5: median,
            p95: median,
            minimum: median,
            mad,
        }
    }

    fn fake_measurement(
        kernel: KernelId,
        representation: Sqk1RepresentationTag,
        timing_mode: KernelTimingMode,
        cache_lane: KernelCacheLane,
        total_latency_ns: u64,
        preparation_ns: u64,
        vectors_per_second: f64,
    ) -> KernelMeasurement {
        let tensor = Sqk1TensorTag::SelfAttnQProj;
        let weight_count = f64::from(
            u32::try_from(tensor.rows() * tensor.columns()).expect("weight count fits in u32"),
        );
        let resident_input_bytes = 128_usize;
        KernelMeasurement {
            descriptor: KernelCaseDescriptor {
                artifact_id: Sqk1ArtifactId::new(Sqk1Lane::Actual, 32).expect("artifact id"),
                tensor,
                representation,
                kernel,
            },
            timing_mode,
            cache_lane,
            sample_count: 30,
            iterations_per_sample: 8,
            resident_input_bytes,
            peak_temporary_bytes: 0,
            output_bytes: 576 * std::mem::size_of::<f32>(),
            warmup_output_digest:
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
            retained_output_digest:
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
            preparation_ns: fake_summary_u64(preparation_ns, 0),
            execution_ns: fake_summary_u64(total_latency_ns.saturating_sub(preparation_ns), 0),
            total_latency_ns: fake_summary_u64(total_latency_ns, 0),
            vectors_per_second: fake_summary_f64(vectors_per_second, 0.0),
            source_weights_per_second: fake_summary_f64(vectors_per_second * weight_count, 0.0),
            effective_bytes_per_second: fake_summary_f64(
                vectors_per_second
                    * f64::from(
                        u32::try_from(resident_input_bytes).expect("resident bytes fit in u32"),
                    ),
                0.0,
            ),
            correctness_tolerance_abs: 1.0e-3,
            correctness_tolerance_rel: 1.0e-3,
            alias_of: kernel.alias_of(),
            backend: KernelSimdBackend::SafeVectorized {
                runtime_label: "V3".to_owned(),
            },
            materialization_break_even_calls: None,
        }
    }

    fn fake_host() -> HostEnvironment {
        HostEnvironment {
            target_triple: "x86_64-pc-windows-msvc".to_owned(),
            target_arch: "x86_64".to_owned(),
            target_os: "windows".to_owned(),
            target_env: "msvc".to_owned(),
            rustc_version: "rustc test".to_owned(),
            processor_identifier: "test cpu".to_owned(),
            available_parallelism: 1,
            logical_processor_count: 1,
            detected_feature_labels: vec!["avx2".to_owned(), "fma".to_owned()],
            runtime_backend: KernelSimdBackend::SafeVectorized {
                runtime_label: "V3".to_owned(),
            },
            power_policy: "High performance".to_owned(),
            release_profile: true,
            thread_affinity_pinned: true,
            pinned_logical_core: Some(0),
        }
    }

    fn measurement_map(measurements: &[KernelMeasurement]) -> BTreeMap<String, KernelMeasurement> {
        measurements
            .iter()
            .cloned()
            .map(|measurement| {
                (
                    MeasurementIdentitySummary::from_measurement(&measurement).key(),
                    measurement,
                )
            })
            .collect()
    }

    #[test]
    fn normalize_per_call_ns_divides_batch_totals() {
        assert_eq!(normalize_ns_per_call(401, 4).expect("normalize"), 100);
        assert_eq!(normalize_ns_per_call(402, 4).expect("normalize"), 101);
    }

    #[test]
    fn calibration_iterations_grow_past_the_removed_cap() {
        assert!(
            next_calibration_iterations(50_000, ACCEPTED_TARGET_SAMPLE_NS, 1_024)
                .expect("iterations")
                > 1_024
        );
    }

    #[test]
    fn warm_calibration_headroom_exceeds_the_admission_target() {
        let calibration_target = ACCEPTED_TARGET_SAMPLE_NS
            .checked_mul(WARM_CALIBRATION_HEADROOM_NUMERATOR)
            .and_then(|value| value.checked_div(WARM_CALIBRATION_HEADROOM_DENOMINATOR))
            .expect("calibration target");
        assert_eq!(calibration_target, 125_000_000);
        assert!(calibration_target > ACCEPTED_TARGET_SAMPLE_NS);
    }

    #[test]
    fn cold_cache_measurements_require_one_execution_per_sample() {
        let mut measurement = fake_measurement(
            KernelId::PackedBitplaneAdd,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::SteadyState,
            KernelCacheLane::ColdCache,
            40,
            0,
            1_000.0,
        );
        measurement.iterations_per_sample = 1;
        validate_measurement_reaches_sample_target("cold", &measurement, ACCEPTED_TARGET_SAMPLE_NS)
            .expect("single cold execution");

        measurement.iterations_per_sample = 2;
        assert!(matches!(
            validate_measurement_reaches_sample_target(
                "cold",
                &measurement,
                ACCEPTED_TARGET_SAMPLE_NS
            ),
            Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
                if reason.contains("exactly one execution")
        ));
    }

    #[test]
    fn benchmark_identity_ignores_dynamic_iterations_per_sample() {
        let host = fake_host();
        let mut baseline = fake_measurement(
            KernelId::AddLut,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::OneShot,
            KernelCacheLane::WarmCache,
            15_000_000,
            2_000_000,
            66.666_666_666_666_67,
        );
        baseline.sample_count = KernelBakeoffMode::AcceptedFullMatrix.sample_count();
        let mut varied = baseline.clone();
        varied.iterations_per_sample = 11;

        let inputs = BenchmarkIdentityInputs {
            tool_version: "test",
            source_build_identity:
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            executable_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            build_configuration: "compile_profile=release",
            cargo_lock_sha256: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        };

        let baseline_identity = benchmark_identity(
            KernelBakeoffMode::AcceptedFullMatrix,
            &host,
            &[],
            &[baseline],
            inputs,
        )
        .expect("baseline identity");
        let varied_identity = benchmark_identity(
            KernelBakeoffMode::AcceptedFullMatrix,
            &host,
            &[],
            &[varied],
            inputs,
        )
        .expect("varied identity");

        assert_eq!(baseline_identity, varied_identity);
    }

    #[test]
    fn sample_execution_plans_model_cache_event_order() {
        assert_eq!(
            SampleExecutionPlan::for_modes(KernelTimingMode::OneShot, KernelCacheLane::WarmCache)
                .sequence_events(),
            vec![
                SampleExecutionEvent::PrepareTimedState,
                SampleExecutionEvent::ExecutePreparedState,
            ]
        );
        assert_eq!(
            SampleExecutionPlan::for_modes(KernelTimingMode::OneShot, KernelCacheLane::ColdCache)
                .sequence_events(),
            vec![
                SampleExecutionEvent::ThrashCache,
                SampleExecutionEvent::PrepareTimedState,
                SampleExecutionEvent::ExecutePreparedState,
            ]
        );
        assert_eq!(
            SampleExecutionPlan::for_modes(
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache
            )
            .sequence_events(),
            vec![
                SampleExecutionEvent::PrepareResidentState,
                SampleExecutionEvent::ExecutePreparedState,
            ]
        );
        assert_eq!(
            SampleExecutionPlan::for_modes(
                KernelTimingMode::SteadyState,
                KernelCacheLane::ColdCache
            )
            .sequence_events(),
            vec![
                SampleExecutionEvent::PrepareResidentState,
                SampleExecutionEvent::ThrashCache,
                SampleExecutionEvent::ExecutePreparedState,
            ]
        );
    }

    #[test]
    fn interaction_controls_recompute_and_can_hold_additive_admission() {
        let measurements = vec![
            fake_measurement(
                KernelId::AddLut,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                60,
                0,
                1_000.0,
            ),
            fake_measurement(
                KernelId::PackedBitplaneAdd,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                58,
                0,
                1_050.0,
            ),
            fake_measurement(
                KernelId::Interaction,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                40,
                0,
                1_500.0,
            ),
        ];

        let findings = compute_additive_findings(&measurements).expect("findings");
        assert_eq!(findings.len(), 2);
        assert!(findings.iter().all(|finding| {
            finding
                .comparisons
                .iter()
                .any(|comparison| comparison.control.kernel == KernelId::Interaction)
        }));
        assert!(findings
            .iter()
            .all(|finding| !finding.nondominated_against_controls));

        let summaries =
            recompute_additive_finding_summaries(&measurement_map(&measurements)).expect("summary");
        assert!(summaries.values().all(|summary| summary
            .comparison_directions
            .contains_key(&KernelId::Interaction)));

        assert!(matches!(
            determine_report_acceptance(
                KernelBakeoffMode::AcceptedFullMatrix,
                &fake_host(),
                &findings,
                &[],
                true
            ),
            KernelBakeoffAcceptance::Held { reason }
                if reason.contains("no additive kernel remained nondominated")
        ));
    }

    #[test]
    fn interaction_controls_still_allow_admission_when_one_additive_candidate_survives() {
        let measurements = vec![
            fake_measurement(
                KernelId::AddLut,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                60,
                0,
                1_000.0,
            ),
            fake_measurement(
                KernelId::PackedBitplaneAdd,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                38,
                0,
                1_700.0,
            ),
            fake_measurement(
                KernelId::Interaction,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                40,
                0,
                1_500.0,
            ),
        ];

        let findings = compute_additive_findings(&measurements).expect("findings");
        assert!(findings.iter().any(|finding| {
            finding.candidate.kernel == KernelId::PackedBitplaneAdd
                && finding.nondominated_against_controls
                && finding
                    .comparisons
                    .iter()
                    .any(|comparison| comparison.control.kernel == KernelId::Interaction)
        }));
        assert_eq!(
            determine_report_acceptance(
                KernelBakeoffMode::AcceptedFullMatrix,
                &fake_host(),
                &findings,
                &[],
                true
            ),
            KernelBakeoffAcceptance::Accepted
        );
    }

    #[test]
    fn materialization_break_even_uses_direct_latency_advantage() {
        let mut measurements = vec![
            fake_measurement(
                KernelId::MaterializeThenF32,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::OneShot,
                KernelCacheLane::WarmCache,
                120,
                90,
                1_000.0,
            ),
            fake_measurement(
                KernelId::MaterializeThenF32,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                30,
                0,
                2_000.0,
            ),
            fake_measurement(
                KernelId::AddLut,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                60,
                0,
                1_500.0,
            ),
            fake_measurement(
                KernelId::PackedBitplaneAdd,
                Sqk1RepresentationTag::AdditiveFourLevel,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                40,
                0,
                1_750.0,
            ),
        ];
        apply_materialization_break_even(&mut measurements);
        let break_even = measurements
            .iter()
            .find(|measurement| {
                measurement.descriptor.kernel == KernelId::MaterializeThenF32
                    && measurement.timing_mode == KernelTimingMode::SteadyState
            })
            .and_then(|measurement| measurement.materialization_break_even_calls)
            .expect("break-even");
        assert!((break_even - 3.0).abs() < 1.0e-12);

        let mut no_gain = vec![
            fake_measurement(
                KernelId::MaterializeThenF32,
                Sqk1RepresentationTag::UniformInt2,
                KernelTimingMode::OneShot,
                KernelCacheLane::WarmCache,
                80,
                40,
                1_000.0,
            ),
            fake_measurement(
                KernelId::MaterializeThenF32,
                Sqk1RepresentationTag::UniformInt2,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                50,
                0,
                1_200.0,
            ),
            fake_measurement(
                KernelId::Int2Lut,
                Sqk1RepresentationTag::UniformInt2,
                KernelTimingMode::SteadyState,
                KernelCacheLane::WarmCache,
                45,
                0,
                1_300.0,
            ),
        ];
        apply_materialization_break_even(&mut no_gain);
        assert!(no_gain
            .iter()
            .find(|measurement| measurement.timing_mode == KernelTimingMode::SteadyState)
            .and_then(|measurement| measurement.materialization_break_even_calls)
            .expect("break-even")
            .is_infinite());
    }

    #[test]
    fn axis_alias_checks_require_latency_and_throughput_ties() {
        let packed = fake_measurement(
            KernelId::PackedBitplaneAdd,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::SteadyState,
            KernelCacheLane::WarmCache,
            40,
            0,
            1_000.0,
        );
        let mut axis = fake_measurement(
            KernelId::AxisAdd,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::SteadyState,
            KernelCacheLane::WarmCache,
            60,
            0,
            800.0,
        );
        axis.alias_of = Some(KernelId::PackedBitplaneAdd);

        let checks = compute_axis_alias_checks(&[packed, axis]).expect("axis checks");
        assert_eq!(checks.len(), 1);
        assert!(!checks[0].latency_tie_within_noise);
        assert!(!checks[0].throughput_tie_within_noise);
        assert!(!axis_alias_check_passes(&checks[0]));
    }

    #[test]
    fn axis_alias_reuses_the_packed_owner_samples() {
        let packed = fake_measurement(
            KernelId::PackedBitplaneAdd,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::SteadyState,
            KernelCacheLane::WarmCache,
            40,
            0,
            1_000.0,
        );
        let mut measurements = vec![packed.clone()];

        append_axis_alias_measurements(&mut measurements);

        assert_eq!(measurements.len(), 2);
        let axis = &measurements[1];
        assert_eq!(axis.descriptor.kernel, KernelId::AxisAdd);
        assert_eq!(axis.alias_of, Some(KernelId::PackedBitplaneAdd));
        assert_eq!(axis.total_latency_ns, packed.total_latency_ns);
        assert_eq!(axis.vectors_per_second, packed.vectors_per_second);
        assert_eq!(axis.retained_output_digest, packed.retained_output_digest);
        assert_eq!(axis.resident_input_bytes, packed.resident_input_bytes);
        assert_eq!(axis.peak_temporary_bytes, packed.peak_temporary_bytes);
    }

    #[test]
    fn dominance_uses_exact_resident_and_temporary_bytes() {
        let mut candidate = fake_measurement(
            KernelId::AddLut,
            Sqk1RepresentationTag::AdditiveFourLevel,
            KernelTimingMode::SteadyState,
            KernelCacheLane::WarmCache,
            40,
            0,
            1_000.0,
        );
        let mut control = candidate.clone();
        candidate.resident_input_bytes = 96;
        candidate.peak_temporary_bytes = 32;
        control.resident_input_bytes = 128;
        control.peak_temporary_bytes = 64;

        assert!(
            kernel_measurement_dominates(&candidate, &control).expect("dominance"),
            "lower exact resident and temporary bytes should dominate when timing ties"
        );
        assert!(
            !kernel_measurement_dominates(&control, &candidate).expect("dominance"),
            "higher exact resident and temporary bytes should block reverse dominance"
        );
    }

    #[test]
    fn kernel_scratch_accounting_matches_current_stack_allocations() {
        let decode_scratch = std::mem::size_of::<[f32; 64]>();
        assert_eq!(execution_scratch_bytes(KernelId::Int2Lut), decode_scratch);
        assert_eq!(execution_scratch_bytes(KernelId::U4Lut), decode_scratch);
        assert_eq!(execution_scratch_bytes(KernelId::AddLut), decode_scratch);
        assert_eq!(
            execution_scratch_bytes(KernelId::PackedBitplaneAdd),
            decode_scratch * 2
        );
        assert_eq!(
            execution_scratch_bytes(KernelId::AxisAdd),
            decode_scratch * 2
        );
        assert_eq!(
            execution_scratch_bytes(KernelId::Interaction),
            decode_scratch * 3
        );
        assert_eq!(execution_scratch_bytes(KernelId::F32Owner), 0);
        assert_eq!(execution_scratch_bytes(KernelId::MaterializeThenF32), 0);
    }

    #[test]
    fn artifact_generation_peak_counts_stable_buffers_and_scratch() {
        assert_eq!(
            artifact_generation_peak_bytes(269_000_000, 1_024, 2_048, 4_096).expect("peak"),
            269_007_168
        );
        let case = synthetic_case(Sqk1RepresentationTag::AdditiveFourLevel, 2, 32, 32);
        assert_eq!(
            artifact_records_payload_bytes(&[Sqk1ArtifactRecord {
                tensor: Sqk1TensorTag::SelfAttnQProj,
                case,
            }]),
            168
        );
    }
}
