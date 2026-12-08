//! Offline whole-model quality evaluation for pinned `SmolLM2` artifacts.

use crate::{
    fit_four_levels, fit_optimal_additive_levels, project_additive_codebook, AdditiveFitFace,
    LlmTensorFitError,
};
use bytes::Bytes;
use candle::{safetensors, DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::llama2_c;
use half::bf16;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::RowAccessor;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};
use tokenizers::Tokenizer;

pub const WHOLE_MODEL_QUALITY_SCHEMA_VERSION: &str = "squarebit-llm-whole-model-quality-v1";
pub const BLOCK_TOKEN_COUNT: usize = 2_048;
pub const SCORED_TOKENS_PER_BLOCK: usize = BLOCK_TOKEN_COUNT - 1;
pub const MODEL_REPOSITORY: &str = "HuggingFaceTB/SmolLM2-135M";
pub const MODEL_REVISION: &str = "93efa2f097d58c2a74874c7e644dbc9b0cee75a2";
pub const CORPUS_REPOSITORY: &str = "Salesforce/wikitext";
pub const CORPUS_REVISION: &str = "b08601e04326c79dfdd32d625aee71d232d685c3";
pub const CORPUS_CONFIGURATION: &str = "wikitext-2-raw-v1";
pub const CORPUS_SPLIT: &str = "test";
pub const FROZEN_WIKITEXT_ROW_COUNT: usize = 4_358;
pub const FROZEN_LAYER_COUNT: usize = 30;
pub const FROZEN_QUANTIZED_TENSOR_COUNT: usize = 210;
pub const GROUP_SIZES: [usize; 2] = [32, 64];
pub const PROJECTION_SUFFIXES: [&str; 7] = [
    "self_attn.q_proj.weight",
    "self_attn.k_proj.weight",
    "self_attn.v_proj.weight",
    "self_attn.o_proj.weight",
    "mlp.gate_proj.weight",
    "mlp.up_proj.weight",
    "mlp.down_proj.weight",
];

const MODEL_ROOT: &str = "target/research/smollm2-135m";
const CORPUS_ROOT: &str = "target/research/wikitext-2-raw-v1";
const MODEL_WEIGHTS_PATH: &str = "target/research/smollm2-135m/model.safetensors";
const MODEL_CONFIG_PATH: &str = "target/research/smollm2-135m/config.json";
const MODEL_TOKENIZER_PATH: &str = "target/research/smollm2-135m/tokenizer.json";
const CORPUS_PATH: &str = "target/research/wikitext-2-raw-v1/test-00000-of-00001.parquet";
const OWNER_COMPARISON_MEAN_NLL_TOLERANCE: f64 = 1.0e-7;
const OWNER_COMPARISON_LOGIT_TOLERANCE: f64 = 1.0e-5;
const INT4_SANITY_TOLERANCE_MULTIPLIER: f64 = 1.0e-9;
const DOMINANCE_EPSILON: f64 = 1.0e-12;
const F32_RECONSTRUCTION_TOLERANCE_MULTIPLIER: f64 = 32.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArtifactSpec {
    pub relative_path: &'static str,
    pub expected_bytes: usize,
    pub expected_sha256: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedArtifact {
    pub relative_path: String,
    pub bytes: usize,
    pub sha256: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WholeModelEvaluationMode {
    AcceptedFullCorpus,
    DiagnosticBoundedBlocks { max_complete_blocks: usize },
}

impl WholeModelEvaluationMode {
    #[must_use]
    pub const fn accepts_full_report(self) -> bool {
        matches!(self, Self::AcceptedFullCorpus)
    }

    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::AcceptedFullCorpus => "accepted-full-corpus".to_owned(),
            Self::DiagnosticBoundedBlocks {
                max_complete_blocks,
            } => {
                format!("diagnostic-max-blocks-{max_complete_blocks}")
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct FrozenLlamaConfig {
    pub hidden_size: usize,
    pub intermediate_size: usize,
    pub vocab_size: usize,
    pub num_hidden_layers: usize,
    pub num_attention_heads: usize,
    pub num_key_value_heads: usize,
    pub rms_norm_eps: f64,
    pub rope_theta: f32,
    pub max_position_embeddings: usize,
    pub tie_word_embeddings: bool,
    pub model_type: String,
    pub torch_dtype: String,
}

impl FrozenLlamaConfig {
    /// Parses one Llama-family configuration JSON blob.
    ///
    /// # Errors
    ///
    /// Returns an error when the JSON cannot be parsed.
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, LlmWholeModelQualityError> {
        serde_json::from_slice(bytes)
            .map_err(|error| LlmWholeModelQualityError::InvalidConfig(error.to_string()))
    }

    /// Validates the structural constraints required by the owner path.
    ///
    /// # Errors
    ///
    /// Returns an error when the configuration is structurally unsupported.
    pub fn validate_owner_path(&self) -> Result<(), LlmWholeModelQualityError> {
        if self.model_type != "llama" {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "model_type must be llama".to_owned(),
            ));
        }
        if self.hidden_size == 0
            || self.intermediate_size == 0
            || self.vocab_size == 0
            || self.num_hidden_layers == 0
            || self.num_attention_heads == 0
            || self.num_key_value_heads == 0
            || self.max_position_embeddings == 0
        {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "model dimensions must be positive".to_owned(),
            ));
        }
        if !self.hidden_size.is_multiple_of(self.num_attention_heads) {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "hidden_size must be divisible by num_attention_heads".to_owned(),
            ));
        }
        if !self
            .num_attention_heads
            .is_multiple_of(self.num_key_value_heads)
        {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "num_attention_heads must be divisible by num_key_value_heads".to_owned(),
            ));
        }
        if !self.rope_theta.is_finite() || self.rope_theta <= 0.0 {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "rope_theta must be finite and positive".to_owned(),
            ));
        }
        Ok(())
    }

    /// Validates the exact frozen `SmolLM2` K5 configuration.
    ///
    /// # Errors
    ///
    /// Returns an error when the configuration differs from the frozen artifact.
    pub fn validate_pinned_spec(&self) -> Result<(), LlmWholeModelQualityError> {
        self.validate_owner_path()?;
        let expected = Self {
            hidden_size: 576,
            intermediate_size: 1_536,
            vocab_size: 49_152,
            num_hidden_layers: 30,
            num_attention_heads: 9,
            num_key_value_heads: 3,
            rms_norm_eps: 1.0e-5,
            rope_theta: 100_000.0,
            max_position_embeddings: 8_192,
            tie_word_embeddings: true,
            model_type: "llama".to_owned(),
            torch_dtype: "bfloat16".to_owned(),
        };
        if self != &expected {
            return Err(LlmWholeModelQualityError::UnsupportedModelConfig(
                "config.json does not match the frozen SmolLM2 whole-model spec".to_owned(),
            ));
        }
        Ok(())
    }

    #[must_use]
    pub const fn head_dim(&self) -> usize {
        self.hidden_size / self.num_attention_heads
    }

    #[must_use]
    pub const fn kv_hidden_size(&self) -> usize {
        self.head_dim() * self.num_key_value_heads
    }

    #[must_use]
    pub const fn to_llama2_c_config(&self) -> llama2_c::Config {
        llama2_c::Config {
            dim: self.hidden_size,
            hidden_dim: self.intermediate_size,
            n_layers: self.num_hidden_layers,
            n_heads: self.num_attention_heads,
            n_kv_heads: self.num_key_value_heads,
            vocab_size: self.vocab_size,
            seq_len: self.max_position_embeddings,
            norm_eps: self.rms_norm_eps,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectionTensorSpec {
    pub name: String,
    pub rows: usize,
    pub columns: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenBlock {
    pub block_index: usize,
    pub tokens: Vec<u32>,
}

impl TokenBlock {
    #[must_use]
    pub fn scored_token_count(&self) -> usize {
        self.tokens.len().saturating_sub(1)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenBlockManifest {
    pub block_token_count: usize,
    pub total_token_count: usize,
    pub complete_blocks: Vec<TokenBlock>,
    pub dropped_tail_token_count: usize,
}

impl TokenBlockManifest {
    /// Returns the exact number of scored target tokens.
    ///
    /// # Errors
    ///
    /// Returns an error when the count overflows `u64`.
    pub fn scored_token_count(&self) -> Result<u64, LlmWholeModelQualityError> {
        let per_block = self.block_token_count.checked_sub(1).ok_or(
            LlmWholeModelQualityError::ArithmeticOverflow("scored tokens per block"),
        )?;
        let total = self.complete_blocks.len().checked_mul(per_block).ok_or(
            LlmWholeModelQualityError::ArithmeticOverflow("total scored token count"),
        )?;
        u64::try_from(total)
            .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("total scored token count"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniformAffineGroupQuantization {
    pub minimum: f32,
    pub scale: f32,
    pub levels: Vec<f32>,
    pub ordinals: Vec<u8>,
    pub reconstructed: Vec<f32>,
    pub squared_error: f64,
    pub energy: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FourLevelGroupQuantization {
    pub levels: [f32; 4],
    pub ordinals: Vec<u8>,
    pub reconstructed: Vec<f32>,
    pub squared_error: f64,
    pub energy: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AdditiveGroupQuantization {
    pub levels: [f32; 4],
    pub midpoint: f32,
    pub outer_offset: f32,
    pub inner_offset: f32,
    pub ordinals: Vec<u8>,
    pub reconstructed: Vec<f32>,
    pub squared_error: f64,
    pub energy: f64,
    pub unrestricted_sse: f64,
    pub projected_sse: f64,
    pub face: AdditiveFitFace,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairedPositionMetrics {
    pub baseline_nll: f64,
    pub candidate_nll: f64,
    pub js_divergence: f64,
    pub baseline_argmax: usize,
    pub candidate_argmax: usize,
    pub top_token_match: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SerializedBitAccounting {
    pub index_bits: u64,
    pub metadata_bits: u64,
    pub retained_bf16_bits: u64,
    pub total_bits: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockMetrics {
    pub block_index: usize,
    pub summed_nll: f64,
    pub top_token_agreement_count: u64,
    pub scored_token_count: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelMetrics {
    pub summed_nll: f64,
    pub token_count: u64,
    pub mean_nll: f64,
    pub perplexity: f64,
    pub mean_js_divergence: f64,
    pub max_js_divergence: f64,
    pub top_token_agreement_count: u64,
    pub top_token_agreement_fraction: f64,
    pub per_block: Vec<BlockMetrics>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ModelVariantKind {
    Bf16Owner,
    AdapterPassthrough,
    UniformInt2,
    UnrestrictedFourLevel,
    OptimalAdditiveFourLevel,
    UniformInt4,
}

impl ModelVariantKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bf16Owner => "bf16-owner",
            Self::AdapterPassthrough => "bf16-adapter",
            Self::UniformInt2 => "uniform-int2",
            Self::UnrestrictedFourLevel => "unrestricted-four-level",
            Self::OptimalAdditiveFourLevel => "optimal-additive-four-level",
            Self::UniformInt4 => "uniform-int4",
        }
    }

    #[must_use]
    pub const fn is_quantized(self) -> bool {
        !matches!(self, Self::Bf16Owner | Self::AdapterPassthrough)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ModelVariantId {
    pub kind: ModelVariantKind,
    pub group_size: Option<usize>,
}

impl ModelVariantId {
    #[must_use]
    pub const fn bf16_owner() -> Self {
        Self {
            kind: ModelVariantKind::Bf16Owner,
            group_size: None,
        }
    }

    #[must_use]
    pub const fn adapter_passthrough() -> Self {
        Self {
            kind: ModelVariantKind::AdapterPassthrough,
            group_size: None,
        }
    }

    /// Creates one quantized evaluation variant.
    ///
    /// # Errors
    ///
    /// Returns an error when the group size is unsupported for the selected kind.
    pub fn quantized(
        kind: ModelVariantKind,
        group_size: usize,
    ) -> Result<Self, LlmWholeModelQualityError> {
        let supported = match kind {
            ModelVariantKind::UniformInt2
            | ModelVariantKind::UnrestrictedFourLevel
            | ModelVariantKind::OptimalAdditiveFourLevel => GROUP_SIZES.contains(&group_size),
            ModelVariantKind::UniformInt4 => group_size == 64,
            ModelVariantKind::Bf16Owner | ModelVariantKind::AdapterPassthrough => false,
        };
        if supported {
            Ok(Self {
                kind,
                group_size: Some(group_size),
            })
        } else {
            Err(LlmWholeModelQualityError::UnsupportedVariant(
                kind.label().to_owned(),
                group_size,
            ))
        }
    }

    #[must_use]
    pub fn label(self) -> String {
        match self.group_size {
            Some(group_size) => format!("{}-g{group_size}", self.kind.label()),
            None => self.kind.label().to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExactModelComparison {
    pub token_count: u64,
    pub left_mean_nll: f64,
    pub right_mean_nll: f64,
    pub max_logit_abs_difference: f64,
    pub argmax_match_count: u64,
}

impl ExactModelComparison {
    #[must_use]
    pub const fn argmax_match_exact(&self) -> bool {
        self.argmax_match_count == self.token_count
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VariantReport {
    pub id: ModelVariantId,
    pub quantized_tensor_count: usize,
    pub quantized_weight_count: u64,
    pub group_count: u64,
    pub reconstruction_sse: f64,
    pub bits: SerializedBitAccounting,
    pub metrics: ModelMetrics,
    pub absolute_perplexity_change: f64,
    pub relative_perplexity_change: f64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DominancePair {
    pub dominator: ModelVariantKind,
    pub dominated: ModelVariantKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupDecision {
    pub group_size: usize,
    pub additive_dominated: bool,
    pub nondominated_variants: Vec<ModelVariantKind>,
    pub dominance_pairs: Vec<DominancePair>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdditiveEligibility {
    EligibleForKernelBakeoff,
    DominatedAtBothGroupSizes,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReportAcceptance {
    Accepted,
    Held { reason: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct EvaluationCorpusManifest {
    pub joined_row_count: usize,
    pub joined_text_bytes: usize,
    pub total_token_count: usize,
    pub full_complete_block_count: usize,
    pub evaluated_complete_block_count: usize,
    pub block_token_count: usize,
    pub dropped_tail_token_count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WholeModelQualityReport {
    pub schema: &'static str,
    pub tool_version: &'static str,
    pub mode: WholeModelEvaluationMode,
    pub acceptance: ReportAcceptance,
    pub artifacts: Vec<VerifiedArtifact>,
    pub corpus: EvaluationCorpusManifest,
    pub owner_metrics: ModelMetrics,
    pub owner_repeat: ExactModelComparison,
    pub adapter_match: ExactModelComparison,
    pub variants: Vec<VariantReport>,
    pub group_decisions: Vec<GroupDecision>,
    pub additive_eligibility: AdditiveEligibility,
}

impl WholeModelQualityReport {
    /// Rejects any report that is not an accepted full-corpus result.
    ///
    /// # Errors
    ///
    /// Returns an error when the report is held or methodologically incomplete.
    pub fn assert_accepted(&self) -> Result<(), LlmWholeModelQualityError> {
        match &self.acceptance {
            ReportAcceptance::Accepted => {}
            ReportAcceptance::Held { reason } => {
                return Err(LlmWholeModelQualityError::RejectedReport(reason.clone()))
            }
        }
        if !matches!(self.mode, WholeModelEvaluationMode::AcceptedFullCorpus) {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "only accepted-full-corpus mode may produce an accepted report".to_owned(),
            ));
        }
        if self.corpus.evaluated_complete_block_count != self.corpus.full_complete_block_count {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "accepted reports must score every frozen complete block".to_owned(),
            ));
        }
        if self.corpus.joined_row_count != FROZEN_WIKITEXT_ROW_COUNT {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "accepted reports must retain the full frozen WikiText row count".to_owned(),
            ));
        }
        if self.corpus.block_token_count != BLOCK_TOKEN_COUNT {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "accepted reports must retain 2048-token blocks".to_owned(),
            ));
        }
        if (self.owner_repeat.left_mean_nll - self.owner_repeat.right_mean_nll).abs()
            > OWNER_COMPARISON_MEAN_NLL_TOLERANCE
        {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "independent owner loads exceed the mean-NLL tolerance".to_owned(),
            ));
        }
        if self.owner_repeat.max_logit_abs_difference > OWNER_COMPARISON_LOGIT_TOLERANCE {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "independent owner loads exceed the logit tolerance".to_owned(),
            ));
        }
        if !self.owner_repeat.clone().argmax_match_exact() {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "independent owner loads disagree on argmax tokens".to_owned(),
            ));
        }
        if (self.adapter_match.left_mean_nll - self.adapter_match.right_mean_nll).abs()
            > OWNER_COMPARISON_MEAN_NLL_TOLERANCE
        {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "the BF16 adapter path exceeds the mean-NLL tolerance".to_owned(),
            ));
        }
        if self.adapter_match.max_logit_abs_difference > OWNER_COMPARISON_LOGIT_TOLERANCE {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "the BF16 adapter path exceeds the logit tolerance".to_owned(),
            ));
        }
        if !self.adapter_match.clone().argmax_match_exact() {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "the BF16 adapter path disagrees on argmax tokens".to_owned(),
            ));
        }
        let expected_token_count = self.owner_metrics.token_count;
        for variant in &self.variants {
            if variant.metrics.token_count != expected_token_count {
                return Err(LlmWholeModelQualityError::RejectedReport(format!(
                    "{} scored {} tokens instead of the owner count {}",
                    variant.id.label(),
                    variant.metrics.token_count,
                    expected_token_count
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum LlmWholeModelQualityError {
    MissingArtifact(String),
    ArtifactLengthMismatch {
        path: String,
        expected: usize,
        actual: usize,
    },
    ArtifactDigestMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    InvalidConfig(String),
    InvalidTokenizer(String),
    InvalidParquet(String),
    InvalidSafeTensors(String),
    UnsupportedModelConfig(String),
    MissingTensor(String),
    UnexpectedTensorShape {
        name: String,
        expected: Vec<usize>,
        actual: Vec<usize>,
    },
    UnexpectedTensorDtype {
        name: String,
        expected: String,
        actual: String,
    },
    UnsupportedVariant(String, usize),
    InvalidGroupLevelCount(usize),
    EmptyGroup,
    NonFiniteValue(&'static str),
    TokenIdOutOfRange {
        token_id: u32,
        vocab_size: usize,
    },
    MissingTextColumn,
    InvalidBlockTokenCount,
    NoCompleteBlocks,
    RejectedReport(String),
    ArithmeticOverflow(&'static str),
    MetricOutOfRange(&'static str, f64),
    Candle(String),
    TensorFit(LlmTensorFitError),
}

impl fmt::Display for LlmWholeModelQualityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingArtifact(path) => write!(formatter, "missing required artifact {path}"),
            Self::ArtifactLengthMismatch {
                path,
                expected,
                actual,
            } => write!(
                formatter,
                "artifact {path} has length {actual}, expected {expected}"
            ),
            Self::ArtifactDigestMismatch {
                path,
                expected,
                actual,
            } => write!(
                formatter,
                "artifact {path} has SHA-256 {actual}, expected {expected}"
            ),
            Self::InvalidConfig(error) => write!(formatter, "invalid config.json: {error}"),
            Self::InvalidTokenizer(error) => write!(formatter, "invalid tokenizer.json: {error}"),
            Self::InvalidParquet(error) => write!(formatter, "invalid parquet corpus: {error}"),
            Self::InvalidSafeTensors(error) => {
                write!(formatter, "invalid model.safetensors: {error}")
            }
            Self::UnsupportedModelConfig(reason) => {
                write!(formatter, "unsupported model configuration: {reason}")
            }
            Self::MissingTensor(name) => write!(formatter, "missing tensor {name}"),
            Self::UnexpectedTensorShape {
                name,
                expected,
                actual,
            } => write!(
                formatter,
                "tensor {name} has shape {actual:?}, expected {expected:?}"
            ),
            Self::UnexpectedTensorDtype {
                name,
                expected,
                actual,
            } => write!(
                formatter,
                "tensor {name} has dtype {actual}, expected {expected}"
            ),
            Self::UnsupportedVariant(label, group_size) => {
                write!(
                    formatter,
                    "unsupported variant {label} at group size {group_size}"
                )
            }
            Self::InvalidGroupLevelCount(levels) => {
                write!(
                    formatter,
                    "uniform affine quantization needs at least two levels, got {levels}"
                )
            }
            Self::EmptyGroup => write!(formatter, "quantization group is empty"),
            Self::NonFiniteValue(context) => {
                write!(formatter, "{context} contains a nonfinite value")
            }
            Self::TokenIdOutOfRange {
                token_id,
                vocab_size,
            } => write!(formatter, "token id {token_id} is outside 0..{vocab_size}"),
            Self::MissingTextColumn => write!(formatter, "parquet row is missing the text column"),
            Self::InvalidBlockTokenCount => {
                write!(formatter, "block token count must be at least two")
            }
            Self::NoCompleteBlocks => write!(formatter, "token stream contains no complete blocks"),
            Self::RejectedReport(reason) => write!(formatter, "report was rejected: {reason}"),
            Self::ArithmeticOverflow(context) => write!(formatter, "{context} overflowed"),
            Self::MetricOutOfRange(metric, value) => {
                write!(formatter, "{metric} produced out-of-range value {value}")
            }
            Self::Candle(error) => write!(formatter, "candle error: {error}"),
            Self::TensorFit(error) => error.fmt(formatter),
        }
    }
}

impl Error for LlmWholeModelQualityError {}

impl From<LlmTensorFitError> for LlmWholeModelQualityError {
    fn from(error: LlmTensorFitError) -> Self {
        Self::TensorFit(error)
    }
}

/// Returns the pinned repository-relative artifact manifest.
#[must_use]
pub const fn evaluation_artifact_manifest() -> [ArtifactSpec; 9] {
    [
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/model.safetensors",
            expected_bytes: 269_060_552,
            expected_sha256: "80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/config.json",
            expected_bytes: 704,
            expected_sha256: "1d556eab73b69c7f11f64c557a2f9c6f440bd4c6b89bb2584a6b498c92603843",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/generation_config.json",
            expected_bytes: 111,
            expected_sha256: "2056c988e990b0d13670f63f2f3b87b3b6d07edaf7a3416998ba27dab2d8a059",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/tokenizer.json",
            expected_bytes: 2_104_556,
            expected_sha256: "9ca9acddb6525a194ec8ac7a87f24fbba7232a9a15ffa1af0c1224fcd888e47c",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/tokenizer_config.json",
            expected_bytes: 3_658,
            expected_sha256: "4bb9af56a342753d39374f4016a16574cab299fe088e896f425ce3c433f61424",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/special_tokens_map.json",
            expected_bytes: 831,
            expected_sha256: "e786b595b9a23148bf1630df78d9037a048ea671e48bfd3549a1e3c233742bb3",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/merges.txt",
            expected_bytes: 466_391,
            expected_sha256: "0b54e8aa4e53d5383e2e4bc635a56b43f9647f7b13832d5d9ecd8f82dac4f510",
        },
        ArtifactSpec {
            relative_path: "target/research/smollm2-135m/vocab.json",
            expected_bytes: 800_662,
            expected_sha256: "82b84012e3add4d01d12ba14442026e49b8cbbaead1f79ecf3d919784f82dc79",
        },
        ArtifactSpec {
            relative_path: "target/research/wikitext-2-raw-v1/test-00000-of-00001.parquet",
            expected_bytes: 732_610,
            expected_sha256: "5f1bea067869d04849c0f975a2b29c4ff47d867f484f5010ea5e861eab246d91",
        },
    ]
}

/// Verifies one artifact against the frozen byte length and SHA-256.
///
/// # Errors
///
/// Returns an error when the bytes differ from the manifest.
pub fn verify_artifact_bytes(
    spec: ArtifactSpec,
    bytes: &[u8],
) -> Result<VerifiedArtifact, LlmWholeModelQualityError> {
    if bytes.len() != spec.expected_bytes {
        return Err(LlmWholeModelQualityError::ArtifactLengthMismatch {
            path: spec.relative_path.to_owned(),
            expected: spec.expected_bytes,
            actual: bytes.len(),
        });
    }
    let actual = sha256_hex(bytes);
    if actual != spec.expected_sha256 {
        return Err(LlmWholeModelQualityError::ArtifactDigestMismatch {
            path: spec.relative_path.to_owned(),
            expected: spec.expected_sha256.to_owned(),
            actual,
        });
    }
    Ok(VerifiedArtifact {
        relative_path: spec.relative_path.to_owned(),
        bytes: spec.expected_bytes,
        sha256: spec.expected_sha256.to_owned(),
    })
}

/// Joins corpus rows with exact double line feeds.
#[must_use]
pub fn join_corpus_rows(rows: &[String]) -> String {
    rows.join("\n\n")
}

/// Reads the parquet `text` column in physical row order.
///
/// # Errors
///
/// Returns an error when the bytes are not valid Parquet or the `text` column is
/// absent.
pub fn load_text_rows_from_parquet_bytes(
    bytes: &[u8],
) -> Result<Vec<String>, LlmWholeModelQualityError> {
    let reader = SerializedFileReader::new(Bytes::copy_from_slice(bytes))
        .map_err(|error| LlmWholeModelQualityError::InvalidParquet(error.to_string()))?;
    let row_iter = reader
        .get_row_iter(None)
        .map_err(|error| LlmWholeModelQualityError::InvalidParquet(error.to_string()))?;
    let mut rows = Vec::new();
    for row in row_iter {
        let row =
            row.map_err(|error| LlmWholeModelQualityError::InvalidParquet(error.to_string()))?;
        let mut text = None;
        for (index, (name, _field)) in row.get_column_iter().enumerate() {
            if name == "text" {
                text = Some(
                    row.get_string(index)
                        .map_err(|error| {
                            LlmWholeModelQualityError::InvalidParquet(error.to_string())
                        })?
                        .clone(),
                );
                break;
            }
        }
        rows.push(text.ok_or(LlmWholeModelQualityError::MissingTextColumn)?);
    }
    Ok(rows)
}

/// Tokenizes one joined corpus string without adding special tokens.
///
/// # Errors
///
/// Returns an error when tokenization fails or a token id is outside the pinned
/// vocabulary.
pub fn tokenize_joined_text(
    tokenizer: &Tokenizer,
    text: &str,
    vocab_size: usize,
) -> Result<Vec<u32>, LlmWholeModelQualityError> {
    let encoding = tokenizer
        .encode_fast(text, false)
        .map_err(|error| LlmWholeModelQualityError::InvalidTokenizer(error.to_string()))?;
    let token_ids = encoding.get_ids().to_vec();
    for &token_id in &token_ids {
        if usize::try_from(token_id)
            .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("token id to usize"))?
            >= vocab_size
        {
            return Err(LlmWholeModelQualityError::TokenIdOutOfRange {
                token_id,
                vocab_size,
            });
        }
    }
    Ok(token_ids)
}

/// Partitions a token stream into contiguous nonoverlapping fixed-length blocks.
///
/// # Errors
///
/// Returns an error when the block size is invalid or the stream contains no
/// complete blocks.
pub fn build_token_blocks(
    token_ids: &[u32],
    block_token_count: usize,
) -> Result<TokenBlockManifest, LlmWholeModelQualityError> {
    if block_token_count < 2 {
        return Err(LlmWholeModelQualityError::InvalidBlockTokenCount);
    }
    let full_blocks = token_ids.len() / block_token_count;
    if full_blocks == 0 {
        return Err(LlmWholeModelQualityError::NoCompleteBlocks);
    }
    let complete_blocks = token_ids
        .chunks_exact(block_token_count)
        .take(full_blocks)
        .enumerate()
        .map(|(block_index, tokens)| TokenBlock {
            block_index,
            tokens: tokens.to_vec(),
        })
        .collect();
    Ok(TokenBlockManifest {
        block_token_count,
        total_token_count: token_ids.len(),
        complete_blocks,
        dropped_tail_token_count: token_ids.len() % block_token_count,
    })
}

/// Enumerates every projection matrix and its expected shape.
///
/// # Errors
///
/// Returns an error when the configuration is structurally unsupported.
pub fn projection_tensor_specs(
    config: &FrozenLlamaConfig,
) -> Result<Vec<ProjectionTensorSpec>, LlmWholeModelQualityError> {
    config.validate_owner_path()?;
    let mut specs = Vec::with_capacity(
        config
            .num_hidden_layers
            .checked_mul(PROJECTION_SUFFIXES.len())
            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow(
                "projection tensor spec count",
            ))?,
    );
    for layer in 0..config.num_hidden_layers {
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.self_attn.q_proj.weight"),
            rows: config.hidden_size,
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.self_attn.k_proj.weight"),
            rows: config.kv_hidden_size(),
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.self_attn.v_proj.weight"),
            rows: config.kv_hidden_size(),
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.self_attn.o_proj.weight"),
            rows: config.hidden_size,
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.mlp.gate_proj.weight"),
            rows: config.intermediate_size,
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.mlp.up_proj.weight"),
            rows: config.intermediate_size,
            columns: config.hidden_size,
        });
        specs.push(ProjectionTensorSpec {
            name: format!("model.layers.{layer}.mlp.down_proj.weight"),
            rows: config.hidden_size,
            columns: config.intermediate_size,
        });
    }
    Ok(specs)
}

/// Quantizes one group with the frozen affine rule and lower-ordinal ties.
///
/// # Errors
///
/// Returns an error when the group is empty, contains nonfinite values, or the
/// requested level count is invalid.
pub fn quantize_uniform_affine_group(
    values: &[f32],
    level_count: usize,
) -> Result<UniformAffineGroupQuantization, LlmWholeModelQualityError> {
    if values.is_empty() {
        return Err(LlmWholeModelQualityError::EmptyGroup);
    }
    if level_count < 2 {
        return Err(LlmWholeModelQualityError::InvalidGroupLevelCount(
            level_count,
        ));
    }
    ensure_all_finite_f32(values, "quantization group")?;
    let minimum = values
        .iter()
        .copied()
        .min_by(f32::total_cmp)
        .ok_or(LlmWholeModelQualityError::EmptyGroup)?;
    let maximum = values
        .iter()
        .copied()
        .max_by(f32::total_cmp)
        .ok_or(LlmWholeModelQualityError::EmptyGroup)?;
    let denominator = count_to_f32(level_count - 1)?;
    let scale = if minimum.total_cmp(&maximum).is_eq() {
        0.0
    } else {
        (maximum - minimum) / denominator
    };
    let levels = (0..level_count)
        .map(|ordinal| {
            let ordinal_f32 = count_to_f32(ordinal)?;
            Ok::<f32, LlmWholeModelQualityError>(minimum + scale * ordinal_f32)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (ordinals, reconstructed, squared_error, energy) = assign_nearest_levels(values, &levels)?;
    Ok(UniformAffineGroupQuantization {
        minimum,
        scale,
        levels,
        ordinals,
        reconstructed,
        squared_error,
        energy,
    })
}

/// Quantizes one group with the globally optimal unrestricted four-level fitter.
///
/// # Errors
///
/// Returns an error when fitting fails or reconstructed assignments disagree
/// with the frozen partition result.
pub fn quantize_unrestricted_four_level_group(
    values: &[f32],
) -> Result<FourLevelGroupQuantization, LlmWholeModelQualityError> {
    if values.is_empty() {
        return Err(LlmWholeModelQualityError::EmptyGroup);
    }
    ensure_all_finite_f32(values, "quantization group")?;
    let values_f64 = values.iter().copied().map(f64::from).collect::<Vec<_>>();
    let fit = fit_four_levels(&values_f64)?;
    let levels = fit.means.map(f64_to_f32);
    let (ordinals, reconstructed) = assign_partition_levels(values, fit.boundaries, levels)?;
    let squared_error = compute_sse(values, &reconstructed)?;
    let tolerance = f64::EPSILON * 512.0 * fit.energy.abs().max(1.0);
    if (squared_error - fit.squared_error).abs() > tolerance {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "unrestricted reconstruction disagrees with the frozen cluster SSE".to_owned(),
        ));
    }
    Ok(FourLevelGroupQuantization {
        levels,
        ordinals,
        reconstructed,
        squared_error,
        energy: fit.energy,
    })
}

/// Quantizes one group with the globally optimal additive four-level fitter.
///
/// # Errors
///
/// Returns an error when fitting fails or the frozen groupwise control ordering
/// is violated.
pub fn quantize_optimal_additive_group(
    values: &[f32],
) -> Result<AdditiveGroupQuantization, LlmWholeModelQualityError> {
    if values.is_empty() {
        return Err(LlmWholeModelQualityError::EmptyGroup);
    }
    ensure_all_finite_f32(values, "quantization group")?;
    let values_f64 = values.iter().copied().map(f64::from).collect::<Vec<_>>();
    let unrestricted = fit_four_levels(&values_f64)?;
    let projection = project_additive_codebook(&values_f64, &unrestricted)?;
    let additive = fit_optimal_additive_levels(&values_f64)?;
    let midpoint = f64_to_f32(additive.midpoint);
    let outer_offset = f64_to_f32(additive.outer_offset);
    let inner_offset = f64_to_f32(additive.inner_offset);
    let levels = additive_levels_from_metadata(midpoint, outer_offset, inner_offset);
    let (ordinals, reconstructed, squared_error, energy) = assign_nearest_levels(values, &levels)?;
    let unrestricted_levels = unrestricted.means.map(f64_to_f32);
    let (_, _, unrestricted_sse, _) = assign_nearest_levels(values, &unrestricted_levels)?;
    let projected_midpoint = (projection.levels[0] + projection.levels[3]) * 0.5;
    let projected_outer_offset = (projection.levels[3] - projection.levels[0]) * 0.5;
    let projected_inner_offset = (projection.levels[2] - projection.levels[1]) * 0.5;
    let projected_levels = additive_levels_from_metadata(
        f64_to_f32(projected_midpoint),
        f64_to_f32(projected_outer_offset),
        f64_to_f32(projected_inner_offset),
    );
    let (_, _, projected_sse, _) = assign_nearest_levels(values, &projected_levels)?;
    let reconstruction_tolerance = f64::from(f32::EPSILON)
        * F32_RECONSTRUCTION_TOLERANCE_MULTIPLIER
        * additive.energy.abs().max(1.0);
    if (squared_error - additive.reassigned_squared_error).abs() > reconstruction_tolerance {
        return Err(LlmWholeModelQualityError::RejectedReport(format!(
            "additive reconstruction SSE {squared_error:.12e} disagrees with nearest \
                 reassignment SSE {:.12e} beyond f32 tolerance \
                 {reconstruction_tolerance:.12e}",
            additive.reassigned_squared_error
        )));
    }
    if unrestricted_sse > squared_error + reconstruction_tolerance {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "executable unrestricted four-level SSE exceeds executable additive SSE on a frozen \
             group"
                .to_owned(),
        ));
    }
    if squared_error > projected_sse + reconstruction_tolerance {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "executable optimal additive SSE exceeds the executable projection control".to_owned(),
        ));
    }
    Ok(AdditiveGroupQuantization {
        levels,
        midpoint,
        outer_offset,
        inner_offset,
        ordinals,
        reconstructed,
        squared_error,
        energy,
        unrestricted_sse,
        projected_sse,
        face: additive.face,
    })
}

/// Computes one position's paired NLL, divergence, and argmax agreement.
///
/// # Errors
///
/// Returns an error when any row contains nonfinite values or an invalid target
/// index.
pub fn evaluate_paired_position_metrics(
    baseline_logits: &[f32],
    candidate_logits: &[f32],
    target_token_id: u32,
) -> Result<PairedPositionMetrics, LlmWholeModelQualityError> {
    if baseline_logits.len() != candidate_logits.len() {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "baseline and candidate logits have different vocabulary widths".to_owned(),
        ));
    }
    let target_index = usize::try_from(target_token_id)
        .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("target token id to usize"))?;
    if target_index >= baseline_logits.len() {
        return Err(LlmWholeModelQualityError::TokenIdOutOfRange {
            token_id: target_token_id,
            vocab_size: baseline_logits.len(),
        });
    }
    let baseline = summarize_logits(baseline_logits, target_index)?;
    let candidate = summarize_logits(candidate_logits, target_index)?;
    let js_divergence = jensen_shannon_divergence(
        baseline_logits,
        baseline.logsumexp,
        candidate_logits,
        candidate.logsumexp,
    )?;
    Ok(PairedPositionMetrics {
        baseline_nll: baseline.nll,
        candidate_nll: candidate.nll,
        js_divergence,
        baseline_argmax: baseline.argmax,
        candidate_argmax: candidate.argmax,
        top_token_match: baseline.argmax == candidate.argmax,
    })
}

/// Computes ideal payload bits for one quantized variant.
///
/// # Errors
///
/// Returns an error when the counts overflow `u64`.
pub fn serialized_bit_accounting(
    variant: ModelVariantId,
    quantized_weight_count: u64,
    group_count: u64,
    retained_bf16_weight_count: u64,
) -> Result<SerializedBitAccounting, LlmWholeModelQualityError> {
    let (index_bits_per_weight, metadata_bits_per_group) = match variant.kind {
        ModelVariantKind::UniformInt2 => (2_u64, 64_u64),
        ModelVariantKind::UnrestrictedFourLevel => (2_u64, 128_u64),
        ModelVariantKind::OptimalAdditiveFourLevel => (2_u64, 96_u64),
        ModelVariantKind::UniformInt4 => (4_u64, 64_u64),
        ModelVariantKind::Bf16Owner | ModelVariantKind::AdapterPassthrough => {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "serialized_bit_accounting only applies to quantized variants".to_owned(),
            ))
        }
    };
    let index_bits = quantized_weight_count
        .checked_mul(index_bits_per_weight)
        .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("index bits"))?;
    let metadata_bits = group_count.checked_mul(metadata_bits_per_group).ok_or(
        LlmWholeModelQualityError::ArithmeticOverflow("metadata bits"),
    )?;
    let retained_bf16_bits = retained_bf16_weight_count.checked_mul(16).ok_or(
        LlmWholeModelQualityError::ArithmeticOverflow("retained BF16 bits"),
    )?;
    let total_bits = index_bits
        .checked_add(metadata_bits)
        .and_then(|subtotal| subtotal.checked_add(retained_bf16_bits))
        .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("total bits"))?;
    Ok(SerializedBitAccounting {
        index_bits,
        metadata_bits,
        retained_bf16_bits,
        total_bits,
    })
}

/// Computes the per-group-size dominance result for the capacity-matched set.
///
/// # Errors
///
/// Returns an error when the required variants are missing.
pub fn compute_group_decisions(
    variants: &[VariantReport],
) -> Result<Vec<GroupDecision>, LlmWholeModelQualityError> {
    let mut decisions = Vec::with_capacity(GROUP_SIZES.len());
    for group_size in GROUP_SIZES {
        let group_variants = [
            report_for_variant(variants, ModelVariantKind::UniformInt2, group_size)?,
            report_for_variant(
                variants,
                ModelVariantKind::UnrestrictedFourLevel,
                group_size,
            )?,
            report_for_variant(
                variants,
                ModelVariantKind::OptimalAdditiveFourLevel,
                group_size,
            )?,
        ];
        let mut nondominated = Vec::new();
        let mut dominance_pairs = Vec::new();
        for candidate in group_variants {
            let dominated = group_variants.iter().any(|other| {
                other.id.kind != candidate.id.kind && strictly_dominates(other, candidate)
            });
            if !dominated {
                nondominated.push(candidate.id.kind);
            }
            for other in group_variants {
                if other.id.kind != candidate.id.kind && strictly_dominates(other, candidate) {
                    dominance_pairs.push(DominancePair {
                        dominator: other.id.kind,
                        dominated: candidate.id.kind,
                    });
                }
            }
        }
        let additive_dominated = dominance_pairs
            .iter()
            .any(|pair| pair.dominated == ModelVariantKind::OptimalAdditiveFourLevel);
        decisions.push(GroupDecision {
            group_size,
            additive_dominated,
            nondominated_variants: nondominated,
            dominance_pairs,
        });
    }
    Ok(decisions)
}

/// Runs the pinned whole-model evaluation from one repository root.
///
/// # Errors
///
/// Returns an error when verification, loading, quantization, or scoring fails.
#[allow(clippy::too_many_lines)]
pub fn run_whole_model_quality(
    repo_root: &Path,
    mode: WholeModelEvaluationMode,
) -> Result<WholeModelQualityReport, LlmWholeModelQualityError> {
    let artifacts = verify_pinned_artifacts(repo_root)?;
    let config = FrozenLlamaConfig::from_json_bytes(&artifacts.config_bytes)?;
    config.validate_pinned_spec()?;
    let rows = load_text_rows_from_parquet_bytes(&artifacts.corpus_bytes)?;
    if rows.len() != FROZEN_WIKITEXT_ROW_COUNT {
        return Err(LlmWholeModelQualityError::RejectedReport(format!(
            "the frozen WikiText parquet contains {} rows, expected {}",
            rows.len(),
            FROZEN_WIKITEXT_ROW_COUNT
        )));
    }
    let joined_text = join_corpus_rows(&rows);
    let tokenizer = Tokenizer::from_bytes(&artifacts.tokenizer_bytes)
        .map_err(|error| LlmWholeModelQualityError::InvalidTokenizer(error.to_string()))?;
    let token_ids = tokenize_joined_text(&tokenizer, &joined_text, config.vocab_size)?;
    let blocks = build_token_blocks(&token_ids, BLOCK_TOKEN_COUNT)?;
    let evaluated_blocks = select_evaluated_blocks(&blocks, mode)?;
    let source_tensors = load_source_tensors(&artifacts.weights_bytes)?;
    let projection_specs = projection_tensor_specs(&config)?;
    if projection_specs.len() != FROZEN_QUANTIZED_TENSOR_COUNT {
        return Err(LlmWholeModelQualityError::RejectedReport(format!(
            "projection manifest contains {} tensors, expected {}",
            projection_specs.len(),
            FROZEN_QUANTIZED_TENSOR_COUNT
        )));
    }
    validate_projection_tensors(&source_tensors, &projection_specs)?;
    let retained_bf16_weight_count =
        retained_bf16_weight_count(&source_tensors, &projection_specs)?;

    let repeated_source_tensors = reload_verified_source_tensors(repo_root)?;
    let owner_metrics = compare_exact_models(
        &config,
        owner_tensor_map(&source_tensors, &config)?,
        owner_tensor_map(&repeated_source_tensors, &config)?,
        &evaluated_blocks,
    )?;
    drop(repeated_source_tensors);
    let owner_report = owner_metrics.0;
    let owner_repeat = owner_metrics.1;

    let adapter_match = compare_exact_models(
        &config,
        owner_tensor_map(&source_tensors, &config)?,
        passthrough_tensor_map(&source_tensors, &config, &projection_specs)?,
        &evaluated_blocks,
    )?
    .1;

    let baseline_perplexity = owner_report.perplexity;

    let int2_g64 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::UniformInt2, 64)?,
        retained_bf16_weight_count,
        None,
    )?;
    let int2_g64_group_sse = int2_g64.group_sse.clone();
    let int2_g32 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::UniformInt2, 32)?,
        retained_bf16_weight_count,
        None,
    )?;
    let unrestricted_g32 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::UnrestrictedFourLevel, 32)?,
        retained_bf16_weight_count,
        None,
    )?;
    let unrestricted_g64 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::UnrestrictedFourLevel, 64)?,
        retained_bf16_weight_count,
        None,
    )?;
    let additive_g32 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::OptimalAdditiveFourLevel, 32)?,
        retained_bf16_weight_count,
        None,
    )?;
    let additive_g64 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::OptimalAdditiveFourLevel, 64)?,
        retained_bf16_weight_count,
        None,
    )?;
    let int4_g64 = prepare_quantized_variant(
        &source_tensors,
        &config,
        &projection_specs,
        ModelVariantId::quantized(ModelVariantKind::UniformInt4, 64)?,
        retained_bf16_weight_count,
        Some(&int2_g64_group_sse),
    )?;

    let mut variant_reports = Vec::with_capacity(7);
    for prepared in [
        int2_g32,
        int2_g64,
        unrestricted_g32,
        unrestricted_g64,
        additive_g32,
        additive_g64,
        int4_g64,
    ] {
        let metrics = evaluate_candidate_against_owner(
            &config,
            owner_tensor_map(&source_tensors, &config)?,
            prepared.tensors.clone(),
            &evaluated_blocks,
        )?;
        variant_reports.push(VariantReport {
            id: prepared.id,
            quantized_tensor_count: prepared.quantized_tensor_count,
            quantized_weight_count: prepared.quantized_weight_count,
            group_count: prepared.group_count,
            reconstruction_sse: prepared.reconstruction_sse,
            bits: prepared.bits,
            metrics: metrics.clone(),
            absolute_perplexity_change: metrics.perplexity - baseline_perplexity,
            relative_perplexity_change: (metrics.perplexity - baseline_perplexity)
                / baseline_perplexity.max(f64::MIN_POSITIVE),
        });
    }

    let group_decisions = compute_group_decisions(&variant_reports)?;
    let additive_eligibility = if group_decisions
        .iter()
        .all(|decision| decision.additive_dominated)
    {
        AdditiveEligibility::DominatedAtBothGroupSizes
    } else {
        AdditiveEligibility::EligibleForKernelBakeoff
    };

    let corpus = EvaluationCorpusManifest {
        joined_row_count: rows.len(),
        joined_text_bytes: joined_text.len(),
        total_token_count: token_ids.len(),
        full_complete_block_count: blocks.complete_blocks.len(),
        evaluated_complete_block_count: evaluated_blocks.len(),
        block_token_count: BLOCK_TOKEN_COUNT,
        dropped_tail_token_count: blocks.dropped_tail_token_count,
    };
    let acceptance = if mode.accepts_full_report() {
        ReportAcceptance::Accepted
    } else {
        ReportAcceptance::Held {
            reason: "diagnostic mode is bounded and therefore cannot produce an accepted report"
                .to_owned(),
        }
    };
    let report = WholeModelQualityReport {
        schema: WHOLE_MODEL_QUALITY_SCHEMA_VERSION,
        tool_version: env!("CARGO_PKG_VERSION"),
        mode,
        acceptance,
        artifacts: artifacts.verified_artifacts,
        corpus,
        owner_metrics: owner_report,
        owner_repeat,
        adapter_match,
        variants: variant_reports,
        group_decisions,
        additive_eligibility,
    };
    if mode.accepts_full_report() {
        report.assert_accepted()?;
    }
    Ok(report)
}

/// Serializes one evaluation report into the tracked text format.
///
/// # Errors
///
/// Returns an error when formatting the report fails.
pub fn serialize_whole_model_quality_report(
    report: &WholeModelQualityReport,
) -> Result<String, LlmWholeModelQualityError> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "tool_version={}", report.tool_version)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "model_repository={MODEL_REPOSITORY}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "model_revision={MODEL_REVISION}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "corpus_repository={CORPUS_REPOSITORY}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "corpus_revision={CORPUS_REVISION}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "corpus_configuration={CORPUS_CONFIGURATION}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "corpus_split={CORPUS_SPLIT}")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "mode={}", report.mode.label())
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "report_acceptance={}",
        match &report.acceptance {
            ReportAcceptance::Accepted => "accepted",
            ReportAcceptance::Held { .. } => "held",
        }
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    if let ReportAcceptance::Held { reason } = &report.acceptance {
        writeln!(output, "report_hold_reason={reason}")
            .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    }
    write_artifact_section(&mut output, &report.artifacts)?;
    write_corpus_section(&mut output, &report.corpus)?;
    write_model_metrics_section(&mut output, "owner", &report.owner_metrics, 0.0, 0.0)?;
    write_exact_comparison_section(&mut output, "owner-repeat", &report.owner_repeat)?;
    write_exact_comparison_section(&mut output, "adapter-match", &report.adapter_match)?;
    for variant in &report.variants {
        write_variant_section(&mut output, variant)?;
    }
    for decision in &report.group_decisions {
        write_group_decision_section(&mut output, decision)?;
    }
    writeln!(output, "[decision]")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "additive_eligibility={}",
        match report.additive_eligibility {
            AdditiveEligibility::EligibleForKernelBakeoff => "eligible-for-k7",
            AdditiveEligibility::DominatedAtBothGroupSizes => "dominated-at-both-group-sizes",
        }
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    Ok(output)
}

fn write_artifact_section(
    output: &mut String,
    artifacts: &[VerifiedArtifact],
) -> Result<(), LlmWholeModelQualityError> {
    for artifact in artifacts {
        writeln!(output, "[artifact={}]", artifact.relative_path)
            .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
        writeln!(output, "bytes={}", artifact.bytes)
            .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
        writeln!(output, "sha256={}", artifact.sha256)
            .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    }
    Ok(())
}

fn write_corpus_section(
    output: &mut String,
    corpus: &EvaluationCorpusManifest,
) -> Result<(), LlmWholeModelQualityError> {
    writeln!(output, "[corpus]")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "joined_row_count={}", corpus.joined_row_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "joined_text_bytes={}", corpus.joined_text_bytes)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "total_token_count={}", corpus.total_token_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "full_complete_block_count={}",
        corpus.full_complete_block_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "evaluated_complete_block_count={}",
        corpus.evaluated_complete_block_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "block_token_count={}", corpus.block_token_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "dropped_tail_token_count={}",
        corpus.dropped_tail_token_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    Ok(())
}

fn write_model_metrics_section(
    output: &mut String,
    label: &str,
    metrics: &ModelMetrics,
    absolute_perplexity_change: f64,
    relative_perplexity_change: f64,
) -> Result<(), LlmWholeModelQualityError> {
    writeln!(output, "[metrics={label}]")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "summed_nll={:.12e}", metrics.summed_nll)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "token_count={}", metrics.token_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "mean_nll={:.12e}", metrics.mean_nll)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "perplexity={:.12e}", metrics.perplexity)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "absolute_perplexity_change={absolute_perplexity_change:.12e}"
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "relative_perplexity_change={relative_perplexity_change:.12e}"
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "mean_js_divergence={:.12e}",
        metrics.mean_js_divergence
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "max_js_divergence={:.12e}",
        metrics.max_js_divergence
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "top_token_agreement_count={}",
        metrics.top_token_agreement_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "top_token_agreement_fraction={:.12e}",
        metrics.top_token_agreement_fraction
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    for block in &metrics.per_block {
        writeln!(
            output,
            "block_{}_summed_nll={:.12e}",
            block.block_index, block.summed_nll
        )
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
        writeln!(
            output,
            "block_{}_agreement_count={}",
            block.block_index, block.top_token_agreement_count
        )
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    }
    Ok(())
}

fn write_exact_comparison_section(
    output: &mut String,
    label: &str,
    comparison: &ExactModelComparison,
) -> Result<(), LlmWholeModelQualityError> {
    writeln!(output, "[comparison={label}]")
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "token_count={}", comparison.token_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "left_mean_nll={:.12e}", comparison.left_mean_nll)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "right_mean_nll={:.12e}", comparison.right_mean_nll)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "max_logit_abs_difference={:.12e}",
        comparison.max_logit_abs_difference
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "argmax_match_count={}",
        comparison.argmax_match_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    Ok(())
}

fn write_variant_section(
    output: &mut String,
    variant: &VariantReport,
) -> Result<(), LlmWholeModelQualityError> {
    writeln!(output, "[variant={}]", variant.id.label())
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "quantized_tensor_count={}",
        variant.quantized_tensor_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "quantized_weight_count={}",
        variant.quantized_weight_count
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "group_count={}", variant.group_count)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "reconstruction_sse={:.12e}",
        variant.reconstruction_sse
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "index_bits={}", variant.bits.index_bits)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "metadata_bits={}", variant.bits.metadata_bits)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "retained_bf16_bits={}",
        variant.bits.retained_bf16_bits
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "total_bits={}", variant.bits.total_bits)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    write_model_metrics_section(
        output,
        &variant.id.label(),
        &variant.metrics,
        variant.absolute_perplexity_change,
        variant.relative_perplexity_change,
    )
}

fn write_group_decision_section(
    output: &mut String,
    decision: &GroupDecision,
) -> Result<(), LlmWholeModelQualityError> {
    writeln!(output, "[dominance=group-{}]", decision.group_size)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(output, "additive_dominated={}", decision.additive_dominated)
        .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "nondominated_variants={}",
        join_variant_kinds(&decision.nondominated_variants)
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    writeln!(
        output,
        "dominance_pairs={}",
        join_dominance_pairs(&decision.dominance_pairs)
    )
    .map_err(|error| LlmWholeModelQualityError::RejectedReport(error.to_string()))?;
    Ok(())
}

fn join_variant_kinds(kinds: &[ModelVariantKind]) -> String {
    kinds
        .iter()
        .map(|kind| kind.label())
        .collect::<Vec<_>>()
        .join(",")
}

fn join_dominance_pairs(pairs: &[DominancePair]) -> String {
    pairs
        .iter()
        .map(|pair| format!("{}>{}", pair.dominator.label(), pair.dominated.label()))
        .collect::<Vec<_>>()
        .join(",")
}

fn report_for_variant(
    variants: &[VariantReport],
    kind: ModelVariantKind,
    group_size: usize,
) -> Result<&VariantReport, LlmWholeModelQualityError> {
    variants
        .iter()
        .find(|variant| variant.id.kind == kind && variant.id.group_size == Some(group_size))
        .ok_or_else(|| {
            LlmWholeModelQualityError::RejectedReport(format!(
                "missing {}-g{group_size} report",
                kind.label()
            ))
        })
}

fn strictly_dominates(left: &VariantReport, right: &VariantReport) -> bool {
    let no_worse = left.metrics.mean_nll <= right.metrics.mean_nll + DOMINANCE_EPSILON
        && left.metrics.mean_js_divergence <= right.metrics.mean_js_divergence + DOMINANCE_EPSILON
        && left.metrics.top_token_agreement_count >= right.metrics.top_token_agreement_count
        && left.bits.total_bits <= right.bits.total_bits;
    let strictly_better = right.metrics.mean_nll - left.metrics.mean_nll > DOMINANCE_EPSILON
        || right.metrics.mean_js_divergence - left.metrics.mean_js_divergence > DOMINANCE_EPSILON
        || left.metrics.top_token_agreement_count > right.metrics.top_token_agreement_count
        || left.bits.total_bits < right.bits.total_bits;
    no_worse && strictly_better
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

struct VerifiedPinnedArtifacts {
    verified_artifacts: Vec<VerifiedArtifact>,
    weights_bytes: Vec<u8>,
    config_bytes: Vec<u8>,
    tokenizer_bytes: Vec<u8>,
    corpus_bytes: Vec<u8>,
}

fn verify_pinned_artifacts(
    repo_root: &Path,
) -> Result<VerifiedPinnedArtifacts, LlmWholeModelQualityError> {
    let mut verified_artifacts = Vec::with_capacity(evaluation_artifact_manifest().len());
    let mut weights_bytes = None;
    let mut config_bytes = None;
    let mut tokenizer_bytes = None;
    let mut corpus_bytes = None;
    for spec in evaluation_artifact_manifest() {
        let full_path = repo_root.join(spec.relative_path);
        let bytes = fs::read(&full_path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                LlmWholeModelQualityError::MissingArtifact(full_path.display().to_string())
            } else {
                LlmWholeModelQualityError::RejectedReport(error.to_string())
            }
        })?;
        verified_artifacts.push(verify_artifact_bytes(spec, &bytes)?);
        match spec.relative_path {
            MODEL_WEIGHTS_PATH => weights_bytes = Some(bytes),
            MODEL_CONFIG_PATH => config_bytes = Some(bytes),
            MODEL_TOKENIZER_PATH => tokenizer_bytes = Some(bytes),
            CORPUS_PATH => corpus_bytes = Some(bytes),
            _ => {}
        }
    }
    Ok(VerifiedPinnedArtifacts {
        verified_artifacts,
        weights_bytes: weights_bytes.ok_or_else(|| {
            LlmWholeModelQualityError::MissingArtifact(
                PathBuf::from(MODEL_ROOT)
                    .join("model.safetensors")
                    .display()
                    .to_string(),
            )
        })?,
        config_bytes: config_bytes.ok_or_else(|| {
            LlmWholeModelQualityError::MissingArtifact(
                PathBuf::from(MODEL_ROOT)
                    .join("config.json")
                    .display()
                    .to_string(),
            )
        })?,
        tokenizer_bytes: tokenizer_bytes.ok_or_else(|| {
            LlmWholeModelQualityError::MissingArtifact(
                PathBuf::from(MODEL_ROOT)
                    .join("tokenizer.json")
                    .display()
                    .to_string(),
            )
        })?,
        corpus_bytes: corpus_bytes.ok_or_else(|| {
            LlmWholeModelQualityError::MissingArtifact(
                PathBuf::from(CORPUS_ROOT)
                    .join("test-00000-of-00001.parquet")
                    .display()
                    .to_string(),
            )
        })?,
    })
}

fn select_evaluated_blocks(
    blocks: &TokenBlockManifest,
    mode: WholeModelEvaluationMode,
) -> Result<Vec<TokenBlock>, LlmWholeModelQualityError> {
    match mode {
        WholeModelEvaluationMode::AcceptedFullCorpus => Ok(blocks.complete_blocks.clone()),
        WholeModelEvaluationMode::DiagnosticBoundedBlocks {
            max_complete_blocks,
        } => {
            if max_complete_blocks == 0 {
                return Err(LlmWholeModelQualityError::RejectedReport(
                    "diagnostic mode requires a positive block limit".to_owned(),
                ));
            }
            Ok(blocks
                .complete_blocks
                .iter()
                .take(max_complete_blocks)
                .cloned()
                .collect())
        }
    }
}

fn reload_verified_source_tensors(
    repo_root: &Path,
) -> Result<HashMap<String, Tensor>, LlmWholeModelQualityError> {
    let spec = evaluation_artifact_manifest()
        .iter()
        .find(|spec| spec.relative_path == MODEL_WEIGHTS_PATH)
        .copied()
        .ok_or_else(|| {
            LlmWholeModelQualityError::RejectedReport(
                "model weights are absent from the artifact manifest".to_owned(),
            )
        })?;
    let path = repo_root.join(spec.relative_path);
    let bytes = fs::read(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            LlmWholeModelQualityError::MissingArtifact(path.display().to_string())
        } else {
            LlmWholeModelQualityError::RejectedReport(error.to_string())
        }
    })?;
    verify_artifact_bytes(spec, &bytes)?;
    load_source_tensors(&bytes)
}

fn load_source_tensors(
    weights_bytes: &[u8],
) -> Result<HashMap<String, Tensor>, LlmWholeModelQualityError> {
    let tensors = safetensors::load_buffer(weights_bytes, &Device::Cpu)
        .map_err(|error| LlmWholeModelQualityError::InvalidSafeTensors(error.to_string()))?;
    for (name, tensor) in &tensors {
        let actual = format!("{:?}", tensor.dtype());
        if tensor.dtype() != DType::BF16 {
            return Err(LlmWholeModelQualityError::UnexpectedTensorDtype {
                name: name.clone(),
                expected: "BF16".to_owned(),
                actual,
            });
        }
    }
    Ok(tensors)
}

fn validate_projection_tensors(
    source_tensors: &HashMap<String, Tensor>,
    specs: &[ProjectionTensorSpec],
) -> Result<(), LlmWholeModelQualityError> {
    let expected_names = specs
        .iter()
        .map(|spec| spec.name.clone())
        .collect::<HashSet<_>>();
    if expected_names.len() != specs.len() {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "projection manifest contains duplicate tensor names".to_owned(),
        ));
    }
    for spec in specs {
        let tensor = source_tensors
            .get(&spec.name)
            .ok_or_else(|| LlmWholeModelQualityError::MissingTensor(spec.name.clone()))?;
        let actual = tensor.dims().to_vec();
        let expected = vec![spec.rows, spec.columns];
        if actual != expected {
            return Err(LlmWholeModelQualityError::UnexpectedTensorShape {
                name: spec.name.clone(),
                expected,
                actual,
            });
        }
    }
    Ok(())
}

fn retained_bf16_weight_count(
    source_tensors: &HashMap<String, Tensor>,
    specs: &[ProjectionTensorSpec],
) -> Result<u64, LlmWholeModelQualityError> {
    let quantized_names = specs
        .iter()
        .map(|spec| spec.name.as_str())
        .collect::<HashSet<_>>();
    let mut total = 0_u64;
    for (name, tensor) in source_tensors {
        if quantized_names.contains(name.as_str()) {
            continue;
        }
        total = total
            .checked_add(u64::try_from(tensor.elem_count()).map_err(|_| {
                LlmWholeModelQualityError::ArithmeticOverflow("retained BF16 weight count")
            })?)
            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow(
                "retained BF16 weight count",
            ))?;
    }
    Ok(total)
}

fn owner_tensor_map(
    source_tensors: &HashMap<String, Tensor>,
    config: &FrozenLlamaConfig,
) -> Result<HashMap<String, Tensor>, LlmWholeModelQualityError> {
    let mut tensors = source_tensors.clone();
    augment_owner_tensors(&mut tensors, config)?;
    Ok(tensors)
}

fn passthrough_tensor_map(
    source_tensors: &HashMap<String, Tensor>,
    config: &FrozenLlamaConfig,
    specs: &[ProjectionTensorSpec],
) -> Result<HashMap<String, Tensor>, LlmWholeModelQualityError> {
    let mut tensors = source_tensors.clone();
    for spec in specs {
        let source = source_tensors
            .get(&spec.name)
            .ok_or_else(|| LlmWholeModelQualityError::MissingTensor(spec.name.clone()))?;
        let values = tensor_to_f32_values(source, &spec.name)?;
        let replacement = bf16_tensor_from_f32_values(&values, spec.rows, spec.columns)?;
        tensors.insert(spec.name.clone(), replacement);
    }
    augment_owner_tensors(&mut tensors, config)?;
    Ok(tensors)
}

fn augment_owner_tensors(
    tensors: &mut HashMap<String, Tensor>,
    config: &FrozenLlamaConfig,
) -> Result<(), LlmWholeModelQualityError> {
    if config.tie_word_embeddings && !tensors.contains_key("lm_head.weight") {
        let embedding = tensors
            .get("model.embed_tokens.weight")
            .ok_or_else(|| {
                LlmWholeModelQualityError::MissingTensor("model.embed_tokens.weight".to_owned())
            })?
            .clone();
        tensors.insert("lm_head.weight".to_owned(), embedding);
    }
    if !tensors.contains_key("freq_cis_real") || !tensors.contains_key("freq_cis_imag") {
        let (cos, sin) = rope_frequency_tensors(config)?;
        tensors.insert("freq_cis_real".to_owned(), cos);
        tensors.insert("freq_cis_imag".to_owned(), sin);
    }
    Ok(())
}

fn rope_frequency_tensors(
    config: &FrozenLlamaConfig,
) -> Result<(Tensor, Tensor), LlmWholeModelQualityError> {
    let device = Device::Cpu;
    let head_dim = config.head_dim();
    let head_dim_f32 = count_to_f32(head_dim)?;
    let theta = (0..head_dim)
        .step_by(2)
        .map(|index| {
            let index_f32 = count_to_f32(index)?;
            Ok::<f32, LlmWholeModelQualityError>(
                1.0_f32 / config.rope_theta.powf(index_f32 / head_dim_f32),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let theta = Tensor::new(theta.as_slice(), &device)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    let positions = Tensor::arange(
        0_u32,
        u32::try_from(config.max_position_embeddings).map_err(|_| {
            LlmWholeModelQualityError::ArithmeticOverflow("max_position_embeddings to u32")
        })?,
        &device,
    )
    .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
    .to_dtype(DType::F32)
    .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
    .reshape((config.max_position_embeddings, 1))
    .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    let phases = positions
        .matmul(
            &theta
                .reshape((1, theta.elem_count()))
                .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?,
        )
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    let cos = phases
        .cos()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .to_dtype(DType::BF16)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    let sin = phases
        .sin()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .to_dtype(DType::BF16)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    Ok((cos, sin))
}

#[derive(Clone)]
struct PreparedVariant {
    id: ModelVariantId,
    tensors: HashMap<String, Tensor>,
    quantized_tensor_count: usize,
    quantized_weight_count: u64,
    group_count: u64,
    reconstruction_sse: f64,
    bits: SerializedBitAccounting,
    group_sse: Vec<f64>,
}

#[allow(clippy::too_many_lines)]
fn prepare_quantized_variant(
    source_tensors: &HashMap<String, Tensor>,
    config: &FrozenLlamaConfig,
    specs: &[ProjectionTensorSpec],
    id: ModelVariantId,
    retained_bf16_weight_count: u64,
    int2_group_sse_reference: Option<&[f64]>,
) -> Result<PreparedVariant, LlmWholeModelQualityError> {
    let group_size = id.group_size.ok_or_else(|| {
        LlmWholeModelQualityError::RejectedReport(format!(
            "{} is not a quantized variant",
            id.kind.label()
        ))
    })?;
    let mut tensors = source_tensors.clone();
    let mut quantized_weight_count = 0_u64;
    let mut group_count = 0_u64;
    let mut reconstruction_sse = 0.0_f64;
    let mut group_sse = Vec::new();
    let mut reference_index = 0_usize;

    for spec in specs {
        if !spec.columns.is_multiple_of(group_size) {
            return Err(LlmWholeModelQualityError::RejectedReport(format!(
                "{} columns {} are not divisible by group size {}",
                spec.name, spec.columns, group_size
            )));
        }
        let source = source_tensors
            .get(&spec.name)
            .ok_or_else(|| LlmWholeModelQualityError::MissingTensor(spec.name.clone()))?;
        let source_values = tensor_to_f32_values(source, &spec.name)?;
        let mut reconstructed = Vec::with_capacity(source_values.len());
        for row in 0..spec.rows {
            let start = row
                .checked_mul(spec.columns)
                .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("row start"))?;
            let end = start
                .checked_add(spec.columns)
                .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("row end"))?;
            for group in source_values[start..end].chunks(group_size) {
                let group_result = match id.kind {
                    ModelVariantKind::UniformInt2 => quantize_uniform_affine_group(group, 4)?,
                    ModelVariantKind::UnrestrictedFourLevel => {
                        let fit = quantize_unrestricted_four_level_group(group)?;
                        group_sse.push(fit.squared_error);
                        reconstructed.extend_from_slice(&fit.reconstructed);
                        quantized_weight_count = quantized_weight_count
                            .checked_add(u64::try_from(group.len()).map_err(|_| {
                                LlmWholeModelQualityError::ArithmeticOverflow(
                                    "quantized weight count",
                                )
                            })?)
                            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow(
                                "quantized weight count",
                            ))?;
                        group_count = group_count
                            .checked_add(1)
                            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("group count"))?;
                        reconstruction_sse += fit.squared_error;
                        continue;
                    }
                    ModelVariantKind::OptimalAdditiveFourLevel => {
                        let fit = quantize_optimal_additive_group(group)?;
                        group_sse.push(fit.squared_error);
                        reconstructed.extend_from_slice(&fit.reconstructed);
                        quantized_weight_count = quantized_weight_count
                            .checked_add(u64::try_from(group.len()).map_err(|_| {
                                LlmWholeModelQualityError::ArithmeticOverflow(
                                    "quantized weight count",
                                )
                            })?)
                            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow(
                                "quantized weight count",
                            ))?;
                        group_count = group_count
                            .checked_add(1)
                            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("group count"))?;
                        reconstruction_sse += fit.squared_error;
                        continue;
                    }
                    ModelVariantKind::UniformInt4 => quantize_uniform_affine_group(group, 16)?,
                    ModelVariantKind::Bf16Owner | ModelVariantKind::AdapterPassthrough => {
                        return Err(LlmWholeModelQualityError::RejectedReport(format!(
                            "{} is not a quantized variant",
                            id.kind.label()
                        )))
                    }
                };
                if id.kind == ModelVariantKind::UniformInt4 {
                    let reference_sse = *int2_group_sse_reference
                        .ok_or_else(|| {
                            LlmWholeModelQualityError::RejectedReport(
                                "INT4 sanity requires the INT2-g64 reference SSE vector".to_owned(),
                            )
                        })?
                        .get(reference_index)
                        .ok_or_else(|| {
                            LlmWholeModelQualityError::RejectedReport(
                                "INT4 sanity reference group index is out of range".to_owned(),
                            )
                        })?;
                    let tolerance = INT4_SANITY_TOLERANCE_MULTIPLIER * group_result.energy.max(1.0);
                    if group_result.squared_error > reference_sse + tolerance {
                        return Err(LlmWholeModelQualityError::RejectedReport(format!(
                            "INT4 SSE {:.12e} exceeds INT2 SSE {:.12e} beyond tolerance {:.12e}",
                            group_result.squared_error, reference_sse, tolerance
                        )));
                    }
                    reference_index = reference_index.checked_add(1).ok_or(
                        LlmWholeModelQualityError::ArithmeticOverflow(
                            "INT4 sanity reference index",
                        ),
                    )?;
                }
                group_sse.push(group_result.squared_error);
                reconstructed.extend_from_slice(&group_result.reconstructed);
                quantized_weight_count = quantized_weight_count
                    .checked_add(u64::try_from(group.len()).map_err(|_| {
                        LlmWholeModelQualityError::ArithmeticOverflow("quantized weight count")
                    })?)
                    .ok_or(LlmWholeModelQualityError::ArithmeticOverflow(
                        "quantized weight count",
                    ))?;
                group_count = group_count
                    .checked_add(1)
                    .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("group count"))?;
                reconstruction_sse += group_result.squared_error;
            }
        }
        tensors.insert(
            spec.name.clone(),
            bf16_tensor_from_f32_values(&reconstructed, spec.rows, spec.columns)?,
        );
    }
    if let Some(reference) = int2_group_sse_reference {
        if reference_index != reference.len() {
            return Err(LlmWholeModelQualityError::RejectedReport(
                "INT4 sanity consumed a different number of groups than the INT2 reference"
                    .to_owned(),
            ));
        }
    }
    augment_owner_tensors(&mut tensors, config)?;
    let bits = serialized_bit_accounting(
        id,
        quantized_weight_count,
        group_count,
        retained_bf16_weight_count,
    )?;
    Ok(PreparedVariant {
        id,
        tensors,
        quantized_tensor_count: specs.len(),
        quantized_weight_count,
        group_count,
        reconstruction_sse,
        bits,
        group_sse,
    })
}

fn tensor_to_f32_values(
    tensor: &Tensor,
    name: &str,
) -> Result<Vec<f32>, LlmWholeModelQualityError> {
    if tensor.dtype() != DType::BF16 {
        return Err(LlmWholeModelQualityError::UnexpectedTensorDtype {
            name: name.to_owned(),
            expected: "BF16".to_owned(),
            actual: format!("{:?}", tensor.dtype()),
        });
    }
    let values = tensor
        .flatten_all()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .to_dtype(DType::F32)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .to_vec1::<f32>()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
    ensure_all_finite_f32(&values, "tensor values")?;
    Ok(values)
}

fn bf16_tensor_from_f32_values(
    values: &[f32],
    rows: usize,
    columns: usize,
) -> Result<Tensor, LlmWholeModelQualityError> {
    ensure_all_finite_f32(values, "reconstructed tensor")?;
    let bf16_values = values
        .iter()
        .copied()
        .map(bf16::from_f32)
        .collect::<Vec<_>>();
    Tensor::from_slice(&bf16_values, (rows, columns), &Device::Cpu)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))
}

struct ModelRunner {
    model: llama2_c::Llama,
    cache: llama2_c::Cache,
}

impl ModelRunner {
    fn new(
        config: &FrozenLlamaConfig,
        tensors: HashMap<String, Tensor>,
    ) -> Result<Self, LlmWholeModelQualityError> {
        let owner_config = config.to_llama2_c_config();
        let vb = VarBuilder::from_tensors(tensors, DType::F32, &Device::Cpu);
        let cache = llama2_c::Cache::new(false, &owner_config, vb.clone())
            .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
        let model = llama2_c::Llama::load(vb, owner_config)
            .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
        Ok(Self { model, cache })
    }

    fn logits_for_block(
        &mut self,
        block: &TokenBlock,
    ) -> Result<Tensor, LlmWholeModelQualityError> {
        let input = Tensor::from_slice(
            &block.tokens[..block.scored_token_count()],
            (1, block.scored_token_count()),
            &Device::Cpu,
        )
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
        let logits = self
            .model
            .forward(&input, 0, &mut self.cache)
            .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?;
        logits
            .squeeze(0)
            .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))
    }
}

fn compare_exact_models(
    config: &FrozenLlamaConfig,
    left_tensors: HashMap<String, Tensor>,
    right_tensors: HashMap<String, Tensor>,
    blocks: &[TokenBlock],
) -> Result<(ModelMetrics, ExactModelComparison), LlmWholeModelQualityError> {
    let mut left = ModelRunner::new(config, left_tensors)?;
    let mut right = ModelRunner::new(config, right_tensors)?;
    let mut left_nll_sum = 0.0_f64;
    let mut right_nll_sum = 0.0_f64;
    let mut max_logit_abs_difference = 0.0_f64;
    let mut argmax_match_count = 0_u64;
    let mut block_metrics = Vec::with_capacity(blocks.len());
    let mut token_count = 0_u64;

    for block in blocks {
        let left_logits = left.logits_for_block(block)?;
        let right_logits = right.logits_for_block(block)?;
        let mut block_nll = 0.0_f64;
        for (position, &target) in block.tokens[1..].iter().enumerate() {
            let left_row = tensor_row(&left_logits, position)?;
            let right_row = tensor_row(&right_logits, position)?;
            let paired = evaluate_paired_position_metrics(&left_row, &right_row, target)?;
            left_nll_sum += paired.baseline_nll;
            right_nll_sum += paired.candidate_nll;
            block_nll += paired.baseline_nll;
            if paired.top_token_match {
                argmax_match_count = argmax_match_count.checked_add(1).ok_or(
                    LlmWholeModelQualityError::ArithmeticOverflow("argmax match count"),
                )?;
            }
            max_logit_abs_difference =
                max_logit_abs_difference.max(max_abs_difference(&left_row, &right_row)?);
        }
        let scored_token_count = u64::try_from(block.scored_token_count()).map_err(|_| {
            LlmWholeModelQualityError::ArithmeticOverflow("block scored token count")
        })?;
        token_count = token_count
            .checked_add(scored_token_count)
            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("token count"))?;
        block_metrics.push(BlockMetrics {
            block_index: block.block_index,
            summed_nll: block_nll,
            top_token_agreement_count: scored_token_count,
            scored_token_count,
        });
    }
    let left_metrics = finalize_metrics(
        left_nll_sum,
        token_count,
        0.0,
        0.0,
        token_count,
        block_metrics,
    )?;
    Ok((
        left_metrics,
        ExactModelComparison {
            token_count,
            left_mean_nll: mean_nll(left_nll_sum, token_count)?,
            right_mean_nll: mean_nll(right_nll_sum, token_count)?,
            max_logit_abs_difference,
            argmax_match_count,
        },
    ))
}

fn evaluate_candidate_against_owner(
    config: &FrozenLlamaConfig,
    owner_tensors: HashMap<String, Tensor>,
    candidate_tensors: HashMap<String, Tensor>,
    blocks: &[TokenBlock],
) -> Result<ModelMetrics, LlmWholeModelQualityError> {
    let mut owner = ModelRunner::new(config, owner_tensors)?;
    let mut candidate = ModelRunner::new(config, candidate_tensors)?;
    let mut candidate_nll_sum = 0.0_f64;
    let mut js_sum = 0.0_f64;
    let mut js_max = 0.0_f64;
    let mut agreement_count = 0_u64;
    let mut block_metrics = Vec::with_capacity(blocks.len());
    let mut token_count = 0_u64;

    for block in blocks {
        let owner_logits = owner.logits_for_block(block)?;
        let candidate_logits = candidate.logits_for_block(block)?;
        let mut block_nll = 0.0_f64;
        let mut block_agreement_count = 0_u64;
        for (position, &target) in block.tokens[1..].iter().enumerate() {
            let owner_row = tensor_row(&owner_logits, position)?;
            let candidate_row = tensor_row(&candidate_logits, position)?;
            let paired = evaluate_paired_position_metrics(&owner_row, &candidate_row, target)?;
            candidate_nll_sum += paired.candidate_nll;
            js_sum += paired.js_divergence;
            js_max = js_max.max(paired.js_divergence);
            block_nll += paired.candidate_nll;
            if paired.top_token_match {
                agreement_count = agreement_count.checked_add(1).ok_or(
                    LlmWholeModelQualityError::ArithmeticOverflow("agreement count"),
                )?;
                block_agreement_count = block_agreement_count.checked_add(1).ok_or(
                    LlmWholeModelQualityError::ArithmeticOverflow("block agreement count"),
                )?;
            }
        }
        let scored_token_count = u64::try_from(block.scored_token_count()).map_err(|_| {
            LlmWholeModelQualityError::ArithmeticOverflow("block scored token count")
        })?;
        token_count = token_count
            .checked_add(scored_token_count)
            .ok_or(LlmWholeModelQualityError::ArithmeticOverflow("token count"))?;
        block_metrics.push(BlockMetrics {
            block_index: block.block_index,
            summed_nll: block_nll,
            top_token_agreement_count: block_agreement_count,
            scored_token_count,
        });
    }
    finalize_metrics(
        candidate_nll_sum,
        token_count,
        js_sum,
        js_max,
        agreement_count,
        block_metrics,
    )
}

fn finalize_metrics(
    summed_nll: f64,
    token_count: u64,
    js_sum: f64,
    js_max: f64,
    agreement_count: u64,
    per_block: Vec<BlockMetrics>,
) -> Result<ModelMetrics, LlmWholeModelQualityError> {
    let mean_nll = mean_nll(summed_nll, token_count)?;
    let perplexity = mean_nll.exp();
    ensure_finite_metric("perplexity", perplexity)?;
    let token_count_f64 = count_u64_to_f64(token_count)?;
    let mean_js_divergence = js_sum / token_count_f64;
    ensure_finite_metric("mean_js_divergence", mean_js_divergence)?;
    let top_token_agreement_fraction = count_u64_to_f64(agreement_count)? / token_count_f64;
    if !(0.0..=1.0).contains(&top_token_agreement_fraction) {
        return Err(LlmWholeModelQualityError::MetricOutOfRange(
            "top_token_agreement_fraction",
            top_token_agreement_fraction,
        ));
    }
    Ok(ModelMetrics {
        summed_nll,
        token_count,
        mean_nll,
        perplexity,
        mean_js_divergence,
        max_js_divergence: js_max,
        top_token_agreement_count: agreement_count,
        top_token_agreement_fraction,
        per_block,
    })
}

fn mean_nll(summed_nll: f64, token_count: u64) -> Result<f64, LlmWholeModelQualityError> {
    if token_count == 0 {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "token denominator is zero".to_owned(),
        ));
    }
    let mean = summed_nll / count_u64_to_f64(token_count)?;
    ensure_finite_metric("mean_nll", mean)?;
    Ok(mean)
}

fn tensor_row(logits: &Tensor, row_index: usize) -> Result<Vec<f32>, LlmWholeModelQualityError> {
    logits
        .i(row_index)
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .contiguous()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))?
        .to_vec1::<f32>()
        .map_err(|error| LlmWholeModelQualityError::Candle(error.to_string()))
}

#[derive(Clone, Copy)]
struct LogitSummary {
    nll: f64,
    logsumexp: f64,
    argmax: usize,
}

fn summarize_logits(
    logits: &[f32],
    target_index: usize,
) -> Result<LogitSummary, LlmWholeModelQualityError> {
    ensure_all_finite_f32(logits, "logits")?;
    let (argmax, &maximum) = logits
        .iter()
        .enumerate()
        .max_by(|left, right| left.1.total_cmp(right.1))
        .ok_or(LlmWholeModelQualityError::RejectedReport(
            "logits row is empty".to_owned(),
        ))?;
    let shifted_exp_sum = logits
        .iter()
        .map(|&logit| (f64::from(logit) - f64::from(maximum)).exp())
        .sum::<f64>();
    ensure_finite_metric("shifted_exp_sum", shifted_exp_sum)?;
    let logsumexp = f64::from(maximum) + shifted_exp_sum.ln();
    ensure_finite_metric("logsumexp", logsumexp)?;
    let nll = -(f64::from(logits[target_index]) - logsumexp);
    ensure_finite_metric("target_nll", nll)?;
    Ok(LogitSummary {
        nll,
        logsumexp,
        argmax,
    })
}

fn jensen_shannon_divergence(
    baseline_logits: &[f32],
    baseline_logsumexp: f64,
    candidate_logits: &[f32],
    candidate_logsumexp: f64,
) -> Result<f64, LlmWholeModelQualityError> {
    let mut baseline_probability_sum = 0.0_f64;
    let mut candidate_probability_sum = 0.0_f64;
    let mut divergence = 0.0_f64;
    for (&baseline_logit, &candidate_logit) in baseline_logits.iter().zip(candidate_logits) {
        let baseline_log_probability = f64::from(baseline_logit) - baseline_logsumexp;
        let candidate_log_probability = f64::from(candidate_logit) - candidate_logsumexp;
        let baseline_probability = baseline_log_probability.exp();
        let candidate_probability = candidate_log_probability.exp();
        if !(0.0..=1.0).contains(&baseline_probability) {
            return Err(LlmWholeModelQualityError::MetricOutOfRange(
                "baseline_probability",
                baseline_probability,
            ));
        }
        if !(0.0..=1.0).contains(&candidate_probability) {
            return Err(LlmWholeModelQualityError::MetricOutOfRange(
                "candidate_probability",
                candidate_probability,
            ));
        }
        let mixture_probability = 0.5 * (baseline_probability + candidate_probability);
        let mixture_log_probability = mixture_probability.ln();
        divergence += 0.5
            * (baseline_probability * (baseline_log_probability - mixture_log_probability)
                + candidate_probability * (candidate_log_probability - mixture_log_probability));
        baseline_probability_sum += baseline_probability;
        candidate_probability_sum += candidate_probability;
    }
    let probability_tolerance = 1.0e-6;
    if (baseline_probability_sum - 1.0).abs() > probability_tolerance {
        return Err(LlmWholeModelQualityError::MetricOutOfRange(
            "baseline_probability_sum",
            baseline_probability_sum,
        ));
    }
    if (candidate_probability_sum - 1.0).abs() > probability_tolerance {
        return Err(LlmWholeModelQualityError::MetricOutOfRange(
            "candidate_probability_sum",
            candidate_probability_sum,
        ));
    }
    ensure_finite_metric("jensen_shannon_divergence", divergence)?;
    Ok(divergence.max(0.0))
}

fn max_abs_difference(left: &[f32], right: &[f32]) -> Result<f64, LlmWholeModelQualityError> {
    if left.len() != right.len() {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "logit rows have different widths".to_owned(),
        ));
    }
    let mut maximum = 0.0_f64;
    for (&left_value, &right_value) in left.iter().zip(right) {
        maximum = maximum.max((f64::from(left_value) - f64::from(right_value)).abs());
    }
    Ok(maximum)
}

fn assign_nearest_levels(
    values: &[f32],
    levels: &[f32],
) -> Result<(Vec<u8>, Vec<f32>, f64, f64), LlmWholeModelQualityError> {
    if values.is_empty() {
        return Err(LlmWholeModelQualityError::EmptyGroup);
    }
    let mut ordinals = Vec::with_capacity(values.len());
    let mut reconstructed = Vec::with_capacity(values.len());
    let mut squared_error = 0.0_f64;
    let mut energy = 0.0_f64;
    for &value in values {
        let mut best_ordinal = 0_usize;
        let mut best_error = f64::INFINITY;
        for (ordinal, &level) in levels.iter().enumerate() {
            let error = (f64::from(value) - f64::from(level)).powi(2);
            if error < best_error {
                best_error = error;
                best_ordinal = ordinal;
            }
        }
        ordinals.push(
            u8::try_from(best_ordinal).map_err(|_| {
                LlmWholeModelQualityError::ArithmeticOverflow("nearest level ordinal")
            })?,
        );
        reconstructed.push(levels[best_ordinal]);
        squared_error += best_error;
        energy += f64::from(value) * f64::from(value);
    }
    ensure_finite_metric("group_squared_error", squared_error)?;
    ensure_finite_metric("group_energy", energy)?;
    Ok((ordinals, reconstructed, squared_error, energy))
}

fn assign_partition_levels(
    values: &[f32],
    boundaries: [usize; 3],
    levels: [f32; 4],
) -> Result<(Vec<u8>, Vec<f32>), LlmWholeModelQualityError> {
    let mut sorted = values
        .iter()
        .copied()
        .enumerate()
        .map(|(index, value)| (value, index))
        .collect::<Vec<_>>();
    sorted.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut ordinals = vec![0_u8; values.len()];
    let mut reconstructed = vec![0.0_f32; values.len()];
    let boundaries = [0, boundaries[0], boundaries[1], boundaries[2], values.len()];
    for cluster in 0..4 {
        for &(value, original_index) in &sorted[boundaries[cluster]..boundaries[cluster + 1]] {
            let _ = value;
            ordinals[original_index] = u8::try_from(cluster)
                .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("partition ordinal"))?;
            reconstructed[original_index] = levels[cluster];
        }
    }
    Ok((ordinals, reconstructed))
}

fn compute_sse(values: &[f32], reconstructed: &[f32]) -> Result<f64, LlmWholeModelQualityError> {
    if values.len() != reconstructed.len() {
        return Err(LlmWholeModelQualityError::RejectedReport(
            "source and reconstructed groups have different lengths".to_owned(),
        ));
    }
    let sse = values
        .iter()
        .zip(reconstructed)
        .map(|(&source, &reconstruction)| (f64::from(source) - f64::from(reconstruction)).powi(2))
        .sum::<f64>();
    ensure_finite_metric("group_squared_error", sse)?;
    Ok(sse)
}

fn ensure_all_finite_f32(
    values: &[f32],
    context: &'static str,
) -> Result<(), LlmWholeModelQualityError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(LlmWholeModelQualityError::NonFiniteValue(context))
    }
}

fn ensure_finite_metric(metric: &'static str, value: f64) -> Result<(), LlmWholeModelQualityError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(LlmWholeModelQualityError::MetricOutOfRange(metric, value))
    }
}

fn count_to_f32(count: usize) -> Result<f32, LlmWholeModelQualityError> {
    u16::try_from(count)
        .map(f32::from)
        .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("usize to f32"))
}

fn count_u64_to_f64(count: u64) -> Result<f64, LlmWholeModelQualityError> {
    u32::try_from(count)
        .map(f64::from)
        .map_err(|_| LlmWholeModelQualityError::ArithmeticOverflow("u64 to f64"))
}

#[allow(clippy::cast_possible_truncation)]
fn f64_to_f32(value: f64) -> f32 {
    value as f32
}

fn additive_levels_from_metadata(midpoint: f32, outer_offset: f32, inner_offset: f32) -> [f32; 4] {
    [
        midpoint - outer_offset,
        midpoint - inner_offset,
        midpoint + inner_offset,
        midpoint + outer_offset,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn assert_close(left: f64, right: f64) {
        assert!((left - right).abs() < 1.0e-8, "{left:.12e} != {right:.12e}");
    }

    fn toy_config() -> FrozenLlamaConfig {
        FrozenLlamaConfig {
            hidden_size: 4,
            intermediate_size: 4,
            vocab_size: 4,
            num_hidden_layers: 1,
            num_attention_heads: 1,
            num_key_value_heads: 1,
            rms_norm_eps: 1.0e-5,
            rope_theta: 10_000.0,
            max_position_embeddings: 8,
            tie_word_embeddings: true,
            model_type: "llama".to_owned(),
            torch_dtype: "bfloat16".to_owned(),
        }
    }

    fn bf16_vector(values: &[f32]) -> Tensor {
        let bf16_values = values
            .iter()
            .copied()
            .map(bf16::from_f32)
            .collect::<Vec<_>>();
        Tensor::from_slice(&bf16_values, bf16_values.len(), &Device::Cpu).unwrap()
    }

    fn bf16_matrix(rows: usize, columns: usize, values: &[f32]) -> Tensor {
        let bf16_values = values
            .iter()
            .copied()
            .map(bf16::from_f32)
            .collect::<Vec<_>>();
        Tensor::from_slice(&bf16_values, (rows, columns), &Device::Cpu).unwrap()
    }

    fn toy_source_tensors() -> HashMap<String, Tensor> {
        let mut tensors = HashMap::new();
        tensors.insert(
            "model.embed_tokens.weight".to_owned(),
            bf16_matrix(
                4,
                4,
                &[
                    1.0, 0.0, 0.0, 0.0, //
                    0.0, 1.0, 0.0, 0.0, //
                    0.0, 0.0, 1.0, 0.0, //
                    0.0, 0.0, 0.0, 1.0,
                ],
            ),
        );
        tensors.insert("model.norm.weight".to_owned(), bf16_vector(&[1.0; 4]));
        let identity = [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ];
        let zeros = [0.0_f32; 16];
        tensors.insert(
            "model.layers.0.input_layernorm.weight".to_owned(),
            bf16_vector(&[1.0; 4]),
        );
        tensors.insert(
            "model.layers.0.post_attention_layernorm.weight".to_owned(),
            bf16_vector(&[1.0; 4]),
        );
        for projection in [
            "self_attn.q_proj.weight",
            "self_attn.k_proj.weight",
            "self_attn.v_proj.weight",
            "self_attn.o_proj.weight",
        ] {
            tensors.insert(
                format!("model.layers.0.{projection}"),
                bf16_matrix(4, 4, &identity),
            );
        }
        for projection in [
            "mlp.gate_proj.weight",
            "mlp.up_proj.weight",
            "mlp.down_proj.weight",
        ] {
            tensors.insert(
                format!("model.layers.0.{projection}"),
                bf16_matrix(4, 4, &zeros),
            );
        }
        tensors
    }

    #[test]
    fn owner_tensor_map_adds_tied_output_and_rotary_tensors() {
        let config = toy_config();
        let owner = owner_tensor_map(&toy_source_tensors(), &config).unwrap();

        assert!(owner.contains_key("lm_head.weight"));
        assert!(owner.contains_key("freq_cis_real"));
        assert!(owner.contains_key("freq_cis_imag"));
    }

    #[test]
    fn tiny_owner_fixture_preserves_causal_masking() {
        let config = toy_config();
        let source = toy_source_tensors();
        let mut left =
            ModelRunner::new(&config, owner_tensor_map(&source, &config).unwrap()).unwrap();
        let mut right =
            ModelRunner::new(&config, owner_tensor_map(&source, &config).unwrap()).unwrap();
        let block_left = TokenBlock {
            block_index: 0,
            tokens: vec![0, 1, 2, 3],
        };
        let block_right = TokenBlock {
            block_index: 1,
            tokens: vec![0, 1, 3, 2],
        };
        let logits_left = left.logits_for_block(&block_left).unwrap();
        let logits_right = right.logits_for_block(&block_right).unwrap();

        for position in 0..2 {
            let left_row = tensor_row(&logits_left, position).unwrap();
            let right_row = tensor_row(&logits_right, position).unwrap();
            assert_close(max_abs_difference(&left_row, &right_row).unwrap(), 0.0);
        }
    }

    #[test]
    fn tiny_owner_fixture_uses_position_indexing() {
        let config = toy_config();
        let source = toy_source_tensors();
        let normal_owner = owner_tensor_map(&source, &config).unwrap();
        let mut neutralized_owner = owner_tensor_map(&source, &config).unwrap();
        neutralized_owner.insert("freq_cis_real".to_owned(), bf16_matrix(8, 2, &[1.0; 16]));
        neutralized_owner.insert("freq_cis_imag".to_owned(), bf16_matrix(8, 2, &[0.0; 16]));
        let mut normal = ModelRunner::new(&config, normal_owner.clone()).unwrap();
        let mut neutralized = ModelRunner::new(&config, neutralized_owner).unwrap();
        let block = TokenBlock {
            block_index: 0,
            tokens: vec![0, 1, 2, 3],
        };
        let normal_logits = normal.logits_for_block(&block).unwrap();
        let neutralized_logits = neutralized.logits_for_block(&block).unwrap();
        let normal_row = tensor_row(&normal_logits, 2).unwrap();
        let neutralized_row = tensor_row(&neutralized_logits, 2).unwrap();

        assert!(max_abs_difference(&normal_row, &neutralized_row).unwrap() > 1.0e-6);
    }

    #[test]
    fn passthrough_adapter_matches_owner_exactly_on_tiny_fixture() {
        let config = toy_config();
        let source = toy_source_tensors();
        let specs = projection_tensor_specs(&config).unwrap();
        let blocks = vec![
            TokenBlock {
                block_index: 0,
                tokens: vec![0, 1, 2, 3],
            },
            TokenBlock {
                block_index: 1,
                tokens: vec![3, 2, 1, 0],
            },
        ];

        let (_metrics, comparison) = compare_exact_models(
            &config,
            owner_tensor_map(&source, &config).unwrap(),
            passthrough_tensor_map(&source, &config, &specs).unwrap(),
            &blocks,
        )
        .unwrap();

        assert!(comparison.argmax_match_exact());
        assert_close(comparison.max_logit_abs_difference, 0.0);
        assert_close(comparison.left_mean_nll, comparison.right_mean_nll);
    }

    #[test]
    fn prepare_quantized_variant_counts_row_groups_without_crossing_boundaries() {
        let config = toy_config();
        let mut source = toy_source_tensors();
        source.insert(
            "model.layers.0.self_attn.q_proj.weight".to_owned(),
            bf16_matrix(
                4,
                4,
                &[
                    0.0, 0.0, 0.0, 0.0, //
                    10.0, 10.0, 10.0, 10.0, //
                    20.0, 20.0, 20.0, 20.0, //
                    30.0, 30.0, 30.0, 30.0,
                ],
            ),
        );
        let specs = projection_tensor_specs(&config).unwrap();
        let retained = retained_bf16_weight_count(&source, &specs).unwrap();
        let prepared = prepare_quantized_variant(
            &source,
            &config,
            &specs,
            ModelVariantId {
                kind: ModelVariantKind::UniformInt2,
                group_size: Some(4),
            },
            retained,
            None,
        )
        .unwrap();

        assert_eq!(prepared.quantized_tensor_count, 7);
        assert_eq!(prepared.quantized_weight_count, 112);
        assert_eq!(prepared.group_count, 28);
        let reconstructed = tensor_to_f32_values(
            prepared
                .tensors
                .get("model.layers.0.self_attn.q_proj.weight")
                .unwrap(),
            "model.layers.0.self_attn.q_proj.weight",
        )
        .unwrap();
        assert_eq!(
            reconstructed,
            vec![
                0.0, 0.0, 0.0, 0.0, //
                10.0, 10.0, 10.0, 10.0, //
                20.0, 20.0, 20.0, 20.0, //
                30.0, 30.0, 30.0, 30.0,
            ]
        );
    }
}
