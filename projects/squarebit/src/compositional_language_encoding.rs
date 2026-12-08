#![allow(
    clippy::assigning_clones,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::collapsible_match,
    clippy::fn_params_excessive_bools,
    clippy::format_collect,
    clippy::if_not_else,
    clippy::manual_slice_fill,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    clippy::needless_pass_by_value,
    clippy::needless_range_loop,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::unnested_or_patterns
)]

use crate::DimBit;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub const COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION: &str =
    "compositional-language-encoding-v1";
pub const COMPOSITIONAL_LANGUAGE_ENCODING_ARTIFACT_ROOT: &str =
    r"target\research\compositional-language-encoding";

const FACTOR_COUNT: usize = 5;
const LEARNED_DIMENSIONS: [usize; 3] = [4, 8, 16];
const DECISION_DENSE_DIMENSION: usize = 16;
const TRAINING_EPOCHS: usize = 256;
const TRAINING_INITIALIZATION_SEED: u64 = 0x5f10_3c2b_8a71_d4e9;
const TRAINING_LEARNING_RATE: f64 = 0.05;
const TRAINING_BETA1: f64 = 0.9;
const TRAINING_BETA2: f64 = 0.999;
const TRAINING_EPSILON: f64 = 1e-8;
const CALIBRATION_HEADROOM_NUMERATOR: u64 = 2;
const CALIBRATION_HEADROOM_DENOMINATOR: u64 = 1;
const QUICK_SAMPLE_COUNT: usize = 7;
const ACCEPTED_SAMPLE_COUNT: usize = 30;
const QUICK_TARGET_SAMPLE_NS: u64 = 2_000_000;
const ACCEPTED_TARGET_SAMPLE_NS: u64 = 20_000_000;
const QUICK_ORDER_SEED: u64 = 0x54ea_f827_7911_b04d;
const ACCEPTED_ORDER_SEED: u64 = 0x86ad_1105_26c7_3f48;
const SECOND_PROCESS_HOLD_REASON: &str =
    "accepted mode still requires a second independent process";
const ALIGNMENT_EPSILON: f64 = 1e-12;
const EDIT_CHANGE_EPSILON: f64 = 1e-9;

const NAVIGATION_FACTOR_CARDINALITIES: [usize; FACTOR_COUNT] = [4, 2, 2, 2, 2];
const EVENT_FACTOR_CARDINALITIES: [usize; FACTOR_COUNT] = [4, 4, 2, 2, 2];
const NAVIGATION_PRODUCT_DIMENSIONS: usize = 6;
const EVENT_PRODUCT_DIMENSIONS: usize = 7;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompositionalCorpusKind {
    Navigation,
    Event,
}

impl CompositionalCorpusKind {
    pub const ALL: [Self; 2] = [Self::Navigation, Self::Event];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Navigation => "navigation",
            Self::Event => "event",
        }
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        match label {
            "navigation" => Ok(Self::Navigation),
            "event" => Ok(Self::Event),
            _ => Err(
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "corpus",
                    value: label.to_owned(),
                },
            ),
        }
    }

    #[must_use]
    const fn factor_cardinalities(self) -> [usize; FACTOR_COUNT] {
        match self {
            Self::Navigation => NAVIGATION_FACTOR_CARDINALITIES,
            Self::Event => EVENT_FACTOR_CARDINALITIES,
        }
    }

    #[must_use]
    const fn product_dimensions(self) -> usize {
        match self {
            Self::Navigation => NAVIGATION_PRODUCT_DIMENSIONS,
            Self::Event => EVENT_PRODUCT_DIMENSIONS,
        }
    }

    #[must_use]
    const fn one_hot_dimensions(self) -> usize {
        let cardinalities = self.factor_cardinalities();
        cardinalities[0] + cardinalities[1] + cardinalities[2] + cardinalities[3] + cardinalities[4]
    }

    #[must_use]
    const fn meaning_count(self) -> usize {
        match self {
            Self::Navigation => 64,
            Self::Event => 128,
        }
    }

    #[must_use]
    const fn template_count(self) -> usize {
        match self {
            Self::Navigation => 1,
            Self::Event => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompositionalSplitKind {
    Iid,
    LexicalRecombination,
    CrossFeature,
    TemplateTransfer,
}

impl CompositionalSplitKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Iid => "iid",
            Self::LexicalRecombination => "lexical-recombination",
            Self::CrossFeature => "cross-feature",
            Self::TemplateTransfer => "template-transfer",
        }
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        match label {
            "iid" => Ok(Self::Iid),
            "lexical-recombination" => Ok(Self::LexicalRecombination),
            "cross-feature" => Ok(Self::CrossFeature),
            "template-transfer" => Ok(Self::TemplateTransfer),
            _ => Err(
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "split",
                    value: label.to_owned(),
                },
            ),
        }
    }

    #[must_use]
    pub fn for_corpus(corpus: CompositionalCorpusKind) -> &'static [Self] {
        match corpus {
            CompositionalCorpusKind::Navigation => {
                &[Self::Iid, Self::LexicalRecombination, Self::CrossFeature]
            }
            CompositionalCorpusKind::Event => &[
                Self::Iid,
                Self::LexicalRecombination,
                Self::CrossFeature,
                Self::TemplateTransfer,
            ],
        }
    }

    #[must_use]
    pub const fn is_systematic(self) -> bool {
        matches!(self, Self::LexicalRecombination | Self::CrossFeature)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompositionalEncodingKind {
    ProductState,
    PackedFeatures,
    FactoredOneHot,
    WholeOneHot,
    FactoredDense,
    WholeDense,
}

impl CompositionalEncodingKind {
    pub const MEASURED: [Self; 5] = [
        Self::ProductState,
        Self::FactoredOneHot,
        Self::WholeOneHot,
        Self::FactoredDense,
        Self::WholeDense,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ProductState => "PRODUCT-STATE",
            Self::PackedFeatures => "PACKED-FEATURES",
            Self::FactoredOneHot => "FACTORED-ONE-HOT",
            Self::WholeOneHot => "WHOLE-ONE-HOT",
            Self::FactoredDense => "FACTORED-DENSE",
            Self::WholeDense => "WHOLE-DENSE",
        }
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        match label {
            "PRODUCT-STATE" => Ok(Self::ProductState),
            "PACKED-FEATURES" => Ok(Self::PackedFeatures),
            "FACTORED-ONE-HOT" => Ok(Self::FactoredOneHot),
            "WHOLE-ONE-HOT" => Ok(Self::WholeOneHot),
            "FACTORED-DENSE" => Ok(Self::FactoredDense),
            "WHOLE-DENSE" => Ok(Self::WholeDense),
            _ => Err(
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "encoding",
                    value: label.to_owned(),
                },
            ),
        }
    }

    #[must_use]
    const fn requires_dimension(self) -> bool {
        matches!(self, Self::FactoredDense | Self::WholeDense)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositionalLanguageEncodingMode {
    AcceptedRelease,
    QuickDiagnostic,
}

impl CompositionalLanguageEncodingMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AcceptedRelease => "accepted-release",
            Self::QuickDiagnostic => "quick-diagnostic",
        }
    }

    #[must_use]
    pub const fn sample_count(self) -> usize {
        match self {
            Self::AcceptedRelease => ACCEPTED_SAMPLE_COUNT,
            Self::QuickDiagnostic => QUICK_SAMPLE_COUNT,
        }
    }

    #[must_use]
    pub const fn target_sample_ns(self) -> u64 {
        match self {
            Self::AcceptedRelease => ACCEPTED_TARGET_SAMPLE_NS,
            Self::QuickDiagnostic => QUICK_TARGET_SAMPLE_NS,
        }
    }

    #[must_use]
    pub const fn random_seed(self) -> u64 {
        match self {
            Self::AcceptedRelease => ACCEPTED_ORDER_SEED,
            Self::QuickDiagnostic => QUICK_ORDER_SEED,
        }
    }

    #[must_use]
    pub const fn allows_admission(self) -> bool {
        matches!(self, Self::AcceptedRelease)
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        match label {
            "accepted-release" => Ok(Self::AcceptedRelease),
            "quick-diagnostic" => Ok(Self::QuickDiagnostic),
            _ => Err(
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "mode",
                    value: label.to_owned(),
                },
            ),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompositionalLanguageEncodingAcceptance {
    Accepted,
    Held { reason: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositionalLanguageClassification {
    FactorizationUseful,
    SquarebitSpecific,
    SemanticOnly,
    Null,
    Held,
}

impl CompositionalLanguageClassification {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::FactorizationUseful => "factorization-useful",
            Self::SquarebitSpecific => "squarebit-specific",
            Self::SemanticOnly => "semantic-only",
            Self::Null => "null",
            Self::Held => "held",
        }
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        match label {
            "factorization-useful" => Ok(Self::FactorizationUseful),
            "squarebit-specific" => Ok(Self::SquarebitSpecific),
            "semantic-only" => Ok(Self::SemanticOnly),
            "null" => Ok(Self::Null),
            "held" => Ok(Self::Held),
            _ => Err(
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "classification",
                    value: label.to_owned(),
                },
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SemanticPolarity {
    Affirmative,
    Negative,
}

impl SemanticPolarity {
    pub const ALL: [Self; 2] = [Self::Affirmative, Self::Negative];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Affirmative => 0,
            Self::Negative => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Affirmative => "affirmative",
            Self::Negative => "negative",
        }
    }

    #[must_use]
    const fn toggled(self) -> Self {
        match self {
            Self::Affirmative => Self::Negative,
            Self::Negative => Self::Affirmative,
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Affirmative),
            1 => Ok(Self::Negative),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "polarity",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NavigationPrimitive {
    Walk,
    Jump,
    Push,
    Pull,
}

impl NavigationPrimitive {
    pub const ALL: [Self; 4] = [Self::Walk, Self::Jump, Self::Push, Self::Pull];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Walk => 0,
            Self::Jump => 1,
            Self::Push => 2,
            Self::Pull => 3,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Walk => "walk",
            Self::Jump => "jump",
            Self::Push => "push",
            Self::Pull => "pull",
        }
    }

    #[must_use]
    const fn next_lexical(self) -> Self {
        match self {
            Self::Walk => Self::Jump,
            Self::Jump => Self::Push,
            Self::Push => Self::Pull,
            Self::Pull => Self::Walk,
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Walk),
            1 => Ok(Self::Jump),
            2 => Ok(Self::Push),
            3 => Ok(Self::Pull),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "navigation-primitive",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NavigationDirection {
    Left,
    Right,
}

impl NavigationDirection {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Left),
            1 => Ok(Self::Right),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "navigation-direction",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NavigationManner {
    Slowly,
    Quickly,
}

impl NavigationManner {
    pub const ALL: [Self; 2] = [Self::Slowly, Self::Quickly];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Slowly => 0,
            Self::Quickly => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Slowly => "slowly",
            Self::Quickly => "quickly",
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Slowly),
            1 => Ok(Self::Quickly),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "navigation-manner",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NavigationCount {
    Once,
    Twice,
}

impl NavigationCount {
    pub const ALL: [Self; 2] = [Self::Once, Self::Twice];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Once => 0,
            Self::Twice => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Twice => "twice",
        }
    }

    #[must_use]
    const fn toggled(self) -> Self {
        match self {
            Self::Once => Self::Twice,
            Self::Twice => Self::Once,
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Once),
            1 => Ok(Self::Twice),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "navigation-count",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NavigationMeaning {
    pub primitive: NavigationPrimitive,
    pub direction: NavigationDirection,
    pub manner: NavigationManner,
    pub count: NavigationCount,
    pub polarity: SemanticPolarity,
}

impl NavigationMeaning {
    pub const PRODUCT_DIMENSIONS: usize = NAVIGATION_PRODUCT_DIMENSIONS;

    #[must_use]
    pub fn surface(self) -> String {
        let negation = if matches!(self.polarity, SemanticPolarity::Negative) {
            "do not "
        } else {
            ""
        };
        format!(
            "{negation}{} {} {} {}",
            self.primitive.label(),
            self.direction.label(),
            self.manner.label(),
            self.count.label()
        )
    }

    #[must_use]
    pub const fn ordinal(self) -> usize {
        self.primitive.ordinal()
            | (self.direction.ordinal() << 2)
            | (self.manner.ordinal() << 3)
            | (self.count.ordinal() << 4)
            | (self.polarity.ordinal() << 5)
    }

    pub fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        if ordinal >= CompositionalCorpusKind::Navigation.meaning_count() {
            return Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "navigation",
                ordinal,
            });
        }
        Ok(Self {
            primitive: NavigationPrimitive::from_ordinal(ordinal & 0b11)?,
            direction: NavigationDirection::from_ordinal((ordinal >> 2) & 0b1)?,
            manner: NavigationManner::from_ordinal((ordinal >> 3) & 0b1)?,
            count: NavigationCount::from_ordinal((ordinal >> 4) & 0b1)?,
            polarity: SemanticPolarity::from_ordinal((ordinal >> 5) & 0b1)?,
        })
    }

    #[must_use]
    pub const fn factor_values(self) -> [usize; FACTOR_COUNT] {
        [
            self.primitive.ordinal(),
            self.direction.ordinal(),
            self.manner.ordinal(),
            self.count.ordinal(),
            self.polarity.ordinal(),
        ]
    }

    pub fn product_state(
        self,
    ) -> Result<DimBit<NAVIGATION_PRODUCT_DIMENSIONS>, CompositionalLanguageEncodingError> {
        DimBit::<NAVIGATION_PRODUCT_DIMENSIONS>::new(self.ordinal() as u128)
            .map_err(CompositionalLanguageEncodingError::DimBit)
    }

    pub fn from_product_state(
        state: DimBit<NAVIGATION_PRODUCT_DIMENSIONS>,
    ) -> Result<Self, CompositionalLanguageEncodingError> {
        Self::from_ordinal(state.value() as usize)
    }

    #[must_use]
    pub const fn packed_features(self) -> u8 {
        self.ordinal() as u8
    }

    pub fn from_packed_features(value: u8) -> Result<Self, CompositionalLanguageEncodingError> {
        if usize::from(value) >= (1_usize << NAVIGATION_PRODUCT_DIMENSIONS) {
            return Err(CompositionalLanguageEncodingError::InvalidPackedFeatures {
                corpus: "navigation",
                value: u128::from(value),
            });
        }
        Self::from_ordinal(usize::from(value))
    }

    #[must_use]
    pub const fn toggled_polarity(self) -> Self {
        Self {
            primitive: self.primitive,
            direction: self.direction,
            manner: self.manner,
            count: self.count,
            polarity: self.polarity.toggled(),
        }
    }

    #[must_use]
    pub const fn toggled_count(self) -> Self {
        Self {
            primitive: self.primitive,
            direction: self.direction,
            manner: self.manner,
            count: self.count.toggled(),
            polarity: self.polarity,
        }
    }

    #[must_use]
    pub const fn lexical_successor(self) -> Self {
        Self {
            primitive: self.primitive.next_lexical(),
            direction: self.direction,
            manner: self.manner,
            count: self.count,
            polarity: self.polarity,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EventAgent {
    Robot,
    Child,
    Artist,
    Scientist,
}

impl EventAgent {
    pub const ALL: [Self; 4] = [Self::Robot, Self::Child, Self::Artist, Self::Scientist];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Robot => 0,
            Self::Child => 1,
            Self::Artist => 2,
            Self::Scientist => 3,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Robot => "robot",
            Self::Child => "child",
            Self::Artist => "artist",
            Self::Scientist => "scientist",
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Robot),
            1 => Ok(Self::Child),
            2 => Ok(Self::Artist),
            3 => Ok(Self::Scientist),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "event-agent",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EventPredicate {
    Sees,
    Helps,
    Follows,
    Avoids,
}

impl EventPredicate {
    pub const ALL: [Self; 4] = [Self::Sees, Self::Helps, Self::Follows, Self::Avoids];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Sees => 0,
            Self::Helps => 1,
            Self::Follows => 2,
            Self::Avoids => 3,
        }
    }

    #[must_use]
    const fn base_label(self) -> &'static str {
        match self {
            Self::Sees => "see",
            Self::Helps => "help",
            Self::Follows => "follow",
            Self::Avoids => "avoid",
        }
    }

    #[must_use]
    const fn present_label(self) -> &'static str {
        match self {
            Self::Sees => "sees",
            Self::Helps => "helps",
            Self::Follows => "follows",
            Self::Avoids => "avoids",
        }
    }

    #[must_use]
    const fn past_label(self) -> &'static str {
        match self {
            Self::Sees => "saw",
            Self::Helps => "helped",
            Self::Follows => "followed",
            Self::Avoids => "avoided",
        }
    }

    #[must_use]
    const fn next_lexical(self) -> Self {
        match self {
            Self::Sees => Self::Helps,
            Self::Helps => Self::Follows,
            Self::Follows => Self::Avoids,
            Self::Avoids => Self::Sees,
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Sees),
            1 => Ok(Self::Helps),
            2 => Ok(Self::Follows),
            3 => Ok(Self::Avoids),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "event-predicate",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EventPatientClass {
    Animate,
    Inanimate,
}

impl EventPatientClass {
    pub const ALL: [Self; 2] = [Self::Animate, Self::Inanimate];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Animate => 0,
            Self::Inanimate => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Animate => "animate",
            Self::Inanimate => "inanimate",
        }
    }

    #[must_use]
    const fn patient_label(self) -> &'static str {
        match self {
            Self::Animate => "animate-patient",
            Self::Inanimate => "inanimate-patient",
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Animate),
            1 => Ok(Self::Inanimate),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "event-patient-class",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EventTense {
    Present,
    Past,
}

impl EventTense {
    pub const ALL: [Self; 2] = [Self::Present, Self::Past];

    #[must_use]
    const fn ordinal(self) -> usize {
        match self {
            Self::Present => 0,
            Self::Past => 1,
        }
    }

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Past => "past",
        }
    }

    #[must_use]
    const fn toggled(self) -> Self {
        match self {
            Self::Present => Self::Past,
            Self::Past => Self::Present,
        }
    }

    fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        match ordinal {
            0 => Ok(Self::Present),
            1 => Ok(Self::Past),
            _ => Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "event-tense",
                ordinal,
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EventTemplate {
    Active,
    RoleMarked,
}

impl EventTemplate {
    pub const ALL: [Self; 2] = [Self::Active, Self::RoleMarked];

    #[must_use]
    const fn label(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::RoleMarked => "role-marked",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EventMeaning {
    pub agent: EventAgent,
    pub predicate: EventPredicate,
    pub patient_class: EventPatientClass,
    pub tense: EventTense,
    pub polarity: SemanticPolarity,
}

impl EventMeaning {
    pub const PRODUCT_DIMENSIONS: usize = EVENT_PRODUCT_DIMENSIONS;

    #[must_use]
    pub fn surface(self, template: EventTemplate) -> String {
        match template {
            EventTemplate::Active => {
                let predicate = match (self.tense, self.polarity) {
                    (EventTense::Present, SemanticPolarity::Affirmative) => {
                        self.predicate.present_label()
                    }
                    (EventTense::Past, SemanticPolarity::Affirmative) => {
                        self.predicate.past_label()
                    }
                    (EventTense::Present, SemanticPolarity::Negative)
                    | (EventTense::Past, SemanticPolarity::Negative) => self.predicate.base_label(),
                };
                let auxiliary = match (self.tense, self.polarity) {
                    (EventTense::Present, SemanticPolarity::Negative) => " does not",
                    (EventTense::Past, SemanticPolarity::Negative) => " did not",
                    _ => "",
                };
                format!(
                    "{}{} {} {}",
                    self.agent.label(),
                    auxiliary,
                    predicate,
                    self.patient_class.patient_label()
                )
            }
            EventTemplate::RoleMarked => format!(
                "agent {} ; predicate {} ; patient-class {} ; tense {} ; polarity {}",
                self.agent.label(),
                self.predicate.base_label(),
                self.patient_class.label(),
                self.tense.label(),
                self.polarity.label()
            ),
        }
    }

    #[must_use]
    pub const fn ordinal(self) -> usize {
        self.agent.ordinal()
            | (self.predicate.ordinal() << 2)
            | (self.patient_class.ordinal() << 4)
            | (self.tense.ordinal() << 5)
            | (self.polarity.ordinal() << 6)
    }

    pub fn from_ordinal(ordinal: usize) -> Result<Self, CompositionalLanguageEncodingError> {
        if ordinal >= CompositionalCorpusKind::Event.meaning_count() {
            return Err(CompositionalLanguageEncodingError::InvalidMeaningOrdinal {
                corpus: "event",
                ordinal,
            });
        }
        Ok(Self {
            agent: EventAgent::from_ordinal(ordinal & 0b11)?,
            predicate: EventPredicate::from_ordinal((ordinal >> 2) & 0b11)?,
            patient_class: EventPatientClass::from_ordinal((ordinal >> 4) & 0b1)?,
            tense: EventTense::from_ordinal((ordinal >> 5) & 0b1)?,
            polarity: SemanticPolarity::from_ordinal((ordinal >> 6) & 0b1)?,
        })
    }

    #[must_use]
    pub const fn factor_values(self) -> [usize; FACTOR_COUNT] {
        [
            self.agent.ordinal(),
            self.predicate.ordinal(),
            self.patient_class.ordinal(),
            self.tense.ordinal(),
            self.polarity.ordinal(),
        ]
    }

    pub fn product_state(
        self,
    ) -> Result<DimBit<EVENT_PRODUCT_DIMENSIONS>, CompositionalLanguageEncodingError> {
        DimBit::<EVENT_PRODUCT_DIMENSIONS>::new(self.ordinal() as u128)
            .map_err(CompositionalLanguageEncodingError::DimBit)
    }

    pub fn from_product_state(
        state: DimBit<EVENT_PRODUCT_DIMENSIONS>,
    ) -> Result<Self, CompositionalLanguageEncodingError> {
        Self::from_ordinal(state.value() as usize)
    }

    #[must_use]
    pub const fn packed_features(self) -> u8 {
        self.ordinal() as u8
    }

    pub fn from_packed_features(value: u8) -> Result<Self, CompositionalLanguageEncodingError> {
        if usize::from(value) >= (1_usize << EVENT_PRODUCT_DIMENSIONS) {
            return Err(CompositionalLanguageEncodingError::InvalidPackedFeatures {
                corpus: "event",
                value: u128::from(value),
            });
        }
        Self::from_ordinal(usize::from(value))
    }

    #[must_use]
    pub const fn toggled_polarity(self) -> Self {
        Self {
            agent: self.agent,
            predicate: self.predicate,
            patient_class: self.patient_class,
            tense: self.tense,
            polarity: self.polarity.toggled(),
        }
    }

    #[must_use]
    pub const fn toggled_tense(self) -> Self {
        Self {
            agent: self.agent,
            predicate: self.predicate,
            patient_class: self.patient_class,
            tense: self.tense.toggled(),
            polarity: self.polarity,
        }
    }

    #[must_use]
    pub const fn lexical_successor(self) -> Self {
        Self {
            agent: self.agent,
            predicate: self.predicate.next_lexical(),
            patient_class: self.patient_class,
            tense: self.tense,
            polarity: self.polarity,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CompositionalMeaning {
    Navigation(NavigationMeaning),
    Event(EventMeaning),
}

impl CompositionalMeaning {
    #[must_use]
    pub const fn corpus(self) -> CompositionalCorpusKind {
        match self {
            Self::Navigation(_) => CompositionalCorpusKind::Navigation,
            Self::Event(_) => CompositionalCorpusKind::Event,
        }
    }

    #[must_use]
    pub const fn ordinal(self) -> usize {
        match self {
            Self::Navigation(meaning) => meaning.ordinal(),
            Self::Event(meaning) => meaning.ordinal(),
        }
    }

    #[must_use]
    pub const fn factor_values(self) -> [usize; FACTOR_COUNT] {
        match self {
            Self::Navigation(meaning) => meaning.factor_values(),
            Self::Event(meaning) => meaning.factor_values(),
        }
    }

    #[must_use]
    pub fn surface(self, template: Option<EventTemplate>) -> String {
        match self {
            Self::Navigation(meaning) => meaning.surface(),
            Self::Event(meaning) => meaning.surface(template.unwrap_or(EventTemplate::Active)),
        }
    }

    #[must_use]
    pub const fn toggled_polarity(self) -> Self {
        match self {
            Self::Navigation(meaning) => Self::Navigation(meaning.toggled_polarity()),
            Self::Event(meaning) => Self::Event(meaning.toggled_polarity()),
        }
    }

    #[must_use]
    pub const fn toggled_middle_factor(self) -> Self {
        match self {
            Self::Navigation(meaning) => Self::Navigation(meaning.toggled_count()),
            Self::Event(meaning) => Self::Event(meaning.toggled_tense()),
        }
    }

    #[must_use]
    pub const fn lexical_successor(self) -> Self {
        match self {
            Self::Navigation(meaning) => Self::Navigation(meaning.lexical_successor()),
            Self::Event(meaning) => Self::Event(meaning.lexical_successor()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalCorpusExample {
    pub corpus: CompositionalCorpusKind,
    pub meaning: CompositionalMeaning,
    pub template: Option<EventTemplate>,
    pub example_id: String,
    pub surface: String,
}

impl CompositionalCorpusExample {
    #[must_use]
    pub const fn factor_values(&self) -> [usize; FACTOR_COUNT] {
        self.meaning.factor_values()
    }

    #[must_use]
    pub const fn meaning_ordinal(&self) -> usize {
        self.meaning.ordinal()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CompositionalMeasurementKey {
    pub corpus: CompositionalCorpusKind,
    pub split: CompositionalSplitKind,
    pub encoding: CompositionalEncodingKind,
    pub dimension: Option<usize>,
}

impl CompositionalMeasurementKey {
    #[must_use]
    pub fn label(self) -> String {
        match self.dimension {
            Some(dimension) => format!(
                "{}|{}|{}@{}",
                self.corpus.label(),
                self.split.label(),
                self.encoding.label(),
                dimension
            ),
            None => format!(
                "{}|{}|{}",
                self.corpus.label(),
                self.split.label(),
                self.encoding.label()
            ),
        }
    }

    fn from_label(label: &str) -> Result<Self, CompositionalLanguageEncodingError> {
        let mut parts = label.split('|');
        let corpus = CompositionalCorpusKind::from_label(
            parts
                .next()
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?,
        )?;
        let split = CompositionalSplitKind::from_label(
            parts
                .next()
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?,
        )?;
        let encoding_text = parts
            .next()
            .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?;
        if parts.next().is_some() {
            return Err(CompositionalLanguageEncodingError::MalformedSerializedReport);
        }
        let (encoding_label, dimension) =
            if let Some((kind, dimension_text)) = encoding_text.split_once('@') {
                (
                    kind,
                    Some(dimension_text.parse::<usize>().map_err(|_| {
                        CompositionalLanguageEncodingError::InvalidSerializedReportField {
                            field: "dimension",
                            value: dimension_text.to_owned(),
                        }
                    })?),
                )
            } else {
                (encoding_text, None)
            };
        Ok(Self {
            corpus,
            split,
            encoding: CompositionalEncodingKind::from_label(encoding_label)?,
            dimension,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalCorpusRecord {
    pub corpus: CompositionalCorpusKind,
    pub meaning_count: usize,
    pub example_count: usize,
    pub template_count: usize,
    pub meaning_digest: String,
    pub surface_digest: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalSplitRecord {
    pub corpus: CompositionalCorpusKind,
    pub split: CompositionalSplitKind,
    pub train_meaning_count: usize,
    pub test_meaning_count: usize,
    pub train_example_count: usize,
    pub test_example_count: usize,
    pub train_digest: String,
    pub test_digest: String,
    pub all_atoms_in_train: bool,
    pub pairwise_coverage_in_train: bool,
    pub holdout_meanings_unseen: bool,
    pub semantic_first_membership: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompositionalAccuracyCounts {
    pub total_examples: usize,
    pub exact_correct: usize,
    pub factor_correct: [usize; FACTOR_COUNT],
}

impl CompositionalAccuracyCounts {
    #[must_use]
    pub fn exact_fraction(self) -> f64 {
        if self.total_examples == 0 {
            0.0
        } else {
            self.exact_correct as f64 / self.total_examples as f64
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompositionalEditLocality {
    pub meaning_count: usize,
    pub polarity_changed_coordinates_total: usize,
    pub middle_factor_changed_coordinates_total: usize,
    pub lexical_changed_coordinates_total: usize,
}

impl CompositionalEditLocality {
    #[must_use]
    pub fn polarity_average(self) -> f64 {
        average_count(self.polarity_changed_coordinates_total, self.meaning_count)
    }

    #[must_use]
    pub fn middle_factor_average(self) -> f64 {
        average_count(
            self.middle_factor_changed_coordinates_total,
            self.meaning_count,
        )
    }

    #[must_use]
    pub fn lexical_average(self) -> f64 {
        average_count(self.lexical_changed_coordinates_total, self.meaning_count)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalDistributionSummaryU64 {
    pub sample_count: usize,
    pub median: u64,
    pub p5: u64,
    pub p95: u64,
    pub minimum: u64,
    pub mad: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalEncodingMeasurement {
    pub key: CompositionalMeasurementKey,
    pub sample_count: usize,
    pub iterations_per_sample: usize,
    pub examples_per_call: usize,
    pub train_accuracy: CompositionalAccuracyCounts,
    pub holdout_accuracy: CompositionalAccuracyCounts,
    pub payload_bits_per_example: usize,
    pub parameter_bits: usize,
    pub peak_temporary_bytes: usize,
    pub encode_latency_ns_per_example: CompositionalDistributionSummaryU64,
    pub decode_latency_ns_per_example: CompositionalDistributionSummaryU64,
    pub edit_locality: CompositionalEditLocality,
    pub coordinate_factor_alignment_bits: u64,
    pub feature_digest: String,
    pub output_digest: String,
}

impl CompositionalEncodingMeasurement {
    #[must_use]
    pub fn coordinate_factor_alignment(&self) -> f64 {
        f64::from_bits(self.coordinate_factor_alignment_bits)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalEncodingAliasRecord {
    pub corpus: CompositionalCorpusKind,
    pub split: CompositionalSplitKind,
    pub alias: CompositionalEncodingKind,
    pub target: CompositionalEncodingKind,
    pub feature_digest: String,
    pub output_digest: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalCorpusDecision {
    pub corpus: CompositionalCorpusKind,
    pub exact_reconstruction_preserved: bool,
    pub systematic_accuracy_strict_win: bool,
    pub edit_locality_strict_win: bool,
    pub beats_whole_symbol: bool,
    pub ties_strong_factored_accuracy: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalLanguageDecision {
    pub both_corpora_present: bool,
    pub exact_target_custody: bool,
    pub aliases_consistent: bool,
    pub learned_stable: bool,
    pub factorization_useful: bool,
    pub squarebit_specific: bool,
    pub semantic_only: bool,
    pub classification: CompositionalLanguageClassification,
    pub hold_reason: Option<String>,
    pub per_corpus: Vec<CompositionalCorpusDecision>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalHostEnvironment {
    pub target_triple: String,
    pub target_arch: String,
    pub target_os: String,
    pub target_env: String,
    pub rustc_version: String,
    pub processor_identifier: String,
    pub available_parallelism: usize,
    pub logical_processor_count: usize,
    pub power_policy: String,
    pub release_profile: bool,
    pub thread_affinity_pinned: bool,
    pub pinned_logical_core: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalLearningHyperparameters {
    pub dimensions: Vec<usize>,
    pub decision_dimension: usize,
    pub epochs: usize,
    pub initialization_seed: u64,
    pub learning_rate_text: String,
    pub beta1_text: String,
    pub beta2_text: String,
    pub epsilon_text: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionalLanguageEncodingReport {
    pub schema: &'static str,
    pub tool_version: &'static str,
    pub source_build_identity: String,
    pub executable_sha256: String,
    pub build_configuration: String,
    pub cargo_lock_sha256: String,
    pub mode: CompositionalLanguageEncodingMode,
    pub acceptance: CompositionalLanguageEncodingAcceptance,
    pub benchmark_identity: String,
    pub randomized_order_seed: u64,
    pub benchmark_threads: usize,
    pub warmup_passes: usize,
    pub required_sample_ns: u64,
    pub host: CompositionalHostEnvironment,
    pub hyperparameters: CompositionalLearningHyperparameters,
    pub corpora: Vec<CompositionalCorpusRecord>,
    pub splits: Vec<CompositionalSplitRecord>,
    pub measurements: Vec<CompositionalEncodingMeasurement>,
    pub aliases: Vec<CompositionalEncodingAliasRecord>,
    pub decision: CompositionalLanguageDecision,
    pub second_process_ready: bool,
    pub second_process_reference_identity: Option<String>,
}

impl CompositionalLanguageEncodingReport {
    pub fn assert_accepted(&self) -> Result<(), CompositionalLanguageEncodingError> {
        match &self.acceptance {
            CompositionalLanguageEncodingAcceptance::Accepted => {}
            CompositionalLanguageEncodingAcceptance::Held { reason } => {
                return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
                    reason.clone(),
                ))
            }
        }
        if !self.mode.allows_admission() {
            return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
                "only accepted-release mode may admit a report".to_owned(),
            ));
        }
        if !self.second_process_ready {
            return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
                "accepted reports require second-process-compatible reproduction".to_owned(),
            ));
        }
        Ok(())
    }

    #[must_use]
    pub fn find_measurement(
        &self,
        key: CompositionalMeasurementKey,
    ) -> Option<&CompositionalEncodingMeasurement> {
        self.measurements
            .iter()
            .find(|measurement| measurement.key == key)
    }

    #[must_use]
    pub fn find_alias(
        &self,
        corpus: CompositionalCorpusKind,
        split: CompositionalSplitKind,
        alias: CompositionalEncodingKind,
    ) -> Option<&CompositionalEncodingAliasRecord> {
        self.aliases.iter().find(|record| {
            record.corpus == corpus && record.split == split && record.alias == alias
        })
    }

    #[must_use]
    pub fn resolved_measurement(
        &self,
        key: CompositionalMeasurementKey,
    ) -> Option<&CompositionalEncodingMeasurement> {
        if let Some(measurement) = self.find_measurement(key) {
            return Some(measurement);
        }
        if key.encoding == CompositionalEncodingKind::PackedFeatures {
            self.find_alias(key.corpus, key.split, key.encoding)
                .and_then(|alias| {
                    self.find_measurement(CompositionalMeasurementKey {
                        corpus: key.corpus,
                        split: key.split,
                        encoding: alias.target,
                        dimension: None,
                    })
                })
        } else {
            None
        }
    }

    pub fn apply_second_process_reproduction(
        &mut self,
        reference_report_text: &str,
    ) -> Result<(), CompositionalLanguageEncodingError> {
        let reference_summary = parse_report_reproduction_summary(reference_report_text)?;
        self.second_process_reference_identity = Some(reference_summary.benchmark_identity.clone());
        let current_summary = build_report_reproduction_summary(self)?;
        let override_hold_reason =
            compare_report_reproduction_summary(&current_summary, &reference_summary);
        self.second_process_ready = override_hold_reason.is_none();
        self.acceptance = determine_compositional_language_encoding_acceptance(
            self.mode,
            &self.host,
            &self.decision,
            self.second_process_ready,
        );
        if let (Some(reason), CompositionalLanguageEncodingAcceptance::Held { reason: current }) =
            (override_hold_reason, &mut self.acceptance)
        {
            if current == SECOND_PROCESS_HOLD_REASON {
                *current = reason;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompositionalLanguageEncodingError {
    UnsupportedHostTarget,
    InvalidMeaningOrdinal {
        corpus: &'static str,
        ordinal: usize,
    },
    InvalidPackedFeatures {
        corpus: &'static str,
        value: u128,
    },
    InvalidEncodingDimension {
        encoding: CompositionalEncodingKind,
        value: Option<usize>,
    },
    SplitValidation(String),
    ArithmeticOverflow(&'static str),
    NonFiniteLoss,
    BenchmarkRejected,
    BenchmarkRejectedReason(String),
    MissingSerializedReportField(&'static str),
    InvalidSerializedReportField {
        field: &'static str,
        value: String,
    },
    MalformedSerializedReport,
    DimBit(crate::DimBitError),
}

impl fmt::Display for CompositionalLanguageEncodingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedHostTarget => write!(
                formatter,
                "compositional-language benchmark supports only x86_64-pc-windows-msvc"
            ),
            Self::InvalidMeaningOrdinal { corpus, ordinal } => {
                write!(
                    formatter,
                    "{corpus} ordinal {ordinal} is outside the frozen range"
                )
            }
            Self::InvalidPackedFeatures { corpus, value } => {
                write!(
                    formatter,
                    "{corpus} packed feature value {value} is invalid"
                )
            }
            Self::InvalidEncodingDimension { encoding, value } => write!(
                formatter,
                "encoding {} received invalid dimension {:?}",
                encoding.label(),
                value
            ),
            Self::SplitValidation(message) => write!(formatter, "{message}"),
            Self::ArithmeticOverflow(context) => {
                write!(
                    formatter,
                    "compositional-language arithmetic overflowed: {context}"
                )
            }
            Self::NonFiniteLoss => write!(formatter, "training loss became nonfinite"),
            Self::BenchmarkRejected => {
                write!(formatter, "compositional-language benchmark rejected")
            }
            Self::BenchmarkRejectedReason(reason) => write!(formatter, "{reason}"),
            Self::MissingSerializedReportField(field) => {
                write!(
                    formatter,
                    "serialized report is missing required field {field}"
                )
            }
            Self::InvalidSerializedReportField { field, value } => {
                write!(
                    formatter,
                    "serialized report field {field} is invalid: {value}"
                )
            }
            Self::MalformedSerializedReport => write!(formatter, "serialized report is malformed"),
            Self::DimBit(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for CompositionalLanguageEncodingError {}

#[derive(Clone)]
struct CorpusWorkMatrixEntry {
    record: CompositionalSplitRecord,
    train_examples: Vec<CompositionalCorpusExample>,
    test_examples: Vec<CompositionalCorpusExample>,
}

#[derive(Clone)]
struct TrainedLinearDecoder {
    input_dim: usize,
    class_counts: [usize; FACTOR_COUNT],
    weights: Vec<Vec<f64>>,
    biases: Vec<Vec<f64>>,
}

#[derive(Clone)]
struct DenseFactorModel {
    dimension: usize,
    factor_embeddings: Vec<Vec<f64>>,
    decoder: TrainedLinearDecoder,
}

#[derive(Clone)]
struct DenseWholeModel {
    dimension: usize,
    seen_embedding_rows: Vec<f64>,
    seen_meanings: Vec<Option<usize>>,
    unknown_vector: Vec<f64>,
    decoder: TrainedLinearDecoder,
}

#[derive(Clone)]
enum TrainedRepresentationModel {
    Fixed {
        key: CompositionalMeasurementKey,
        decoder: TrainedLinearDecoder,
        train_features: Vec<Vec<f64>>,
        holdout_features: Vec<Vec<f64>>,
    },
    FactoredDense {
        model: DenseFactorModel,
    },
    WholeDense {
        model: DenseWholeModel,
    },
}

fn decoder_digest_bytes(decoder: &TrainedLinearDecoder) -> Vec<u8> {
    decoder.parameter_digest_bytes()
}

impl TrainedRepresentationModel {
    fn parameter_digest_bytes(&self) -> Vec<u8> {
        match self {
            Self::Fixed { decoder, .. } => decoder.parameter_digest_bytes(),
            Self::FactoredDense { model } => {
                let mut bytes = Vec::new();
                for factor in &model.factor_embeddings {
                    append_f64_slice_bytes(&mut bytes, factor);
                }
                bytes.extend(decoder_digest_bytes(&model.decoder));
                bytes
            }
            Self::WholeDense { model } => {
                let mut bytes = Vec::new();
                append_f64_slice_bytes(&mut bytes, &model.seen_embedding_rows);
                append_f64_slice_bytes(&mut bytes, &model.unknown_vector);
                bytes.extend(decoder_digest_bytes(&model.decoder));
                bytes
            }
        }
    }
}

impl TrainedLinearDecoder {
    fn parameter_digest_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for head in &self.weights {
            append_f64_slice_bytes(&mut bytes, head);
        }
        for bias in &self.biases {
            append_f64_slice_bytes(&mut bytes, bias);
        }
        bytes
    }
}

fn append_f64_slice_bytes(bytes: &mut Vec<u8>, values: &[f64]) {
    for value in values {
        bytes.extend_from_slice(&value.to_bits().to_le_bytes());
    }
}

#[derive(Clone)]
struct LinearDecoderTrainingResult {
    decoder: TrainedLinearDecoder,
}

#[derive(Clone)]
struct FactorDenseTrainingResult {
    model: DenseFactorModel,
}

#[derive(Clone)]
struct WholeDenseTrainingResult {
    model: DenseWholeModel,
}

pub fn compositional_corpus_record(
    corpus: CompositionalCorpusKind,
) -> Result<CompositionalCorpusRecord, CompositionalLanguageEncodingError> {
    build_corpus_record(corpus)
}

pub fn compositional_split_record(
    corpus: CompositionalCorpusKind,
    split: CompositionalSplitKind,
) -> Result<CompositionalSplitRecord, CompositionalLanguageEncodingError> {
    build_split_entry(corpus, split).map(|entry| entry.record)
}

pub fn determine_compositional_language_encoding_acceptance(
    mode: CompositionalLanguageEncodingMode,
    host: &CompositionalHostEnvironment,
    decision: &CompositionalLanguageDecision,
    second_process_ready: bool,
) -> CompositionalLanguageEncodingAcceptance {
    if !mode.allows_admission() {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "quick diagnostic mode is bounded and cannot admit a result".to_owned(),
        };
    }
    if !host.release_profile {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "accepted mode requires a release-profile build".to_owned(),
        };
    }
    if !decision.both_corpora_present {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "accepted mode requires both frozen corpora".to_owned(),
        };
    }
    if !decision.exact_target_custody {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "accepted mode requires exact corpus and split custody".to_owned(),
        };
    }
    if !decision.aliases_consistent {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "accepted mode requires product and packed alias identity".to_owned(),
        };
    }
    if !decision.learned_stable {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: "accepted mode requires stable learned controls".to_owned(),
        };
    }
    if !second_process_ready {
        return CompositionalLanguageEncodingAcceptance::Held {
            reason: SECOND_PROCESS_HOLD_REASON.to_owned(),
        };
    }
    CompositionalLanguageEncodingAcceptance::Accepted
}

pub fn run_compositional_language_encoding_bakeoff(
    repo_root: &Path,
    mode: CompositionalLanguageEncodingMode,
) -> Result<CompositionalLanguageEncodingReport, CompositionalLanguageEncodingError> {
    let mut host = gather_host_environment()?;
    pin_benchmark_thread(&mut host);
    let source_build_identity = source_build_identity(repo_root)?;
    let executable_sha256 = current_executable_sha256()?;
    let build_configuration = normalized_build_configuration();
    let cargo_lock_sha256 = cargo_lock_sha256(repo_root)?;
    let hyperparameters = CompositionalLearningHyperparameters {
        dimensions: LEARNED_DIMENSIONS.to_vec(),
        decision_dimension: DECISION_DENSE_DIMENSION,
        epochs: TRAINING_EPOCHS,
        initialization_seed: TRAINING_INITIALIZATION_SEED,
        learning_rate_text: format!("{TRAINING_LEARNING_RATE:.12}"),
        beta1_text: format!("{TRAINING_BETA1:.12}"),
        beta2_text: format!("{TRAINING_BETA2:.12}"),
        epsilon_text: format!("{TRAINING_EPSILON:.12}"),
    };

    let corpora = CompositionalCorpusKind::ALL
        .into_iter()
        .map(build_corpus_record)
        .collect::<Result<Vec<_>, _>>()?;
    let work_entries = build_work_matrix()?;
    let mut work_items = Vec::new();
    for entry in &work_entries {
        work_items.push(CompositionalMeasurementKey {
            corpus: entry.record.corpus,
            split: entry.record.split,
            encoding: CompositionalEncodingKind::ProductState,
            dimension: None,
        });
        work_items.push(CompositionalMeasurementKey {
            corpus: entry.record.corpus,
            split: entry.record.split,
            encoding: CompositionalEncodingKind::FactoredOneHot,
            dimension: None,
        });
        work_items.push(CompositionalMeasurementKey {
            corpus: entry.record.corpus,
            split: entry.record.split,
            encoding: CompositionalEncodingKind::WholeOneHot,
            dimension: None,
        });
        for dimension in LEARNED_DIMENSIONS {
            work_items.push(CompositionalMeasurementKey {
                corpus: entry.record.corpus,
                split: entry.record.split,
                encoding: CompositionalEncodingKind::FactoredDense,
                dimension: Some(dimension),
            });
            work_items.push(CompositionalMeasurementKey {
                corpus: entry.record.corpus,
                split: entry.record.split,
                encoding: CompositionalEncodingKind::WholeDense,
                dimension: Some(dimension),
            });
        }
    }
    shuffle_measurement_work_items(&mut work_items, mode.random_seed());

    let mut measurements = Vec::with_capacity(work_items.len());
    let mut aliases = Vec::new();
    let mut learned_stable = true;
    for key in work_items {
        let entry = work_entries
            .iter()
            .find(|entry| entry.record.corpus == key.corpus && entry.record.split == key.split)
            .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
        let measurement = measure_encoding(entry, key, mode)?;
        if matches!(
            key.encoding,
            CompositionalEncodingKind::FactoredDense | CompositionalEncodingKind::WholeDense
        ) {
            learned_stable &= measurement.coordinate_factor_alignment().is_finite();
        }
        if key.encoding == CompositionalEncodingKind::ProductState {
            aliases.push(CompositionalEncodingAliasRecord {
                corpus: key.corpus,
                split: key.split,
                alias: CompositionalEncodingKind::PackedFeatures,
                target: CompositionalEncodingKind::ProductState,
                feature_digest: measurement.feature_digest.clone(),
                output_digest: measurement.output_digest.clone(),
            });
        }
        measurements.push(measurement);
    }
    measurements.sort_by_key(|measurement| measurement.key);
    aliases.sort_by_key(|alias| (alias.corpus, alias.split, alias.alias, alias.target));

    let splits = work_entries
        .iter()
        .map(|entry| entry.record.clone())
        .collect::<Vec<_>>();
    let decision =
        compute_language_decision(&corpora, &splits, &measurements, &aliases, learned_stable)?;
    let acceptance =
        determine_compositional_language_encoding_acceptance(mode, &host, &decision, false);
    let benchmark_identity = benchmark_identity(
        mode,
        &host,
        &hyperparameters,
        &corpora,
        &splits,
        &measurements,
        BenchmarkIdentityInputs {
            tool_version: env!("CARGO_PKG_VERSION"),
            source_build_identity: &source_build_identity,
            executable_sha256: &executable_sha256,
            build_configuration: &build_configuration,
            cargo_lock_sha256: &cargo_lock_sha256,
        },
    )?;

    Ok(CompositionalLanguageEncodingReport {
        schema: COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION,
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
        host,
        hyperparameters,
        corpora,
        splits,
        measurements,
        aliases,
        decision,
        second_process_ready: false,
        second_process_reference_identity: None,
    })
}

pub fn serialize_compositional_language_encoding_report(
    report: &CompositionalLanguageEncodingReport,
) -> Result<String, CompositionalLanguageEncodingError> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "tool_version={}", report.tool_version)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "source_build_identity={}",
        report.source_build_identity
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "executable_sha256={}", report.executable_sha256)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "build_configuration={}",
        encode_value(&report.build_configuration)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "cargo_lock_sha256={}", report.cargo_lock_sha256)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "mode={}", report.mode.label())
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "report_acceptance={}",
        match report.acceptance {
            CompositionalLanguageEncodingAcceptance::Accepted => "accepted",
            CompositionalLanguageEncodingAcceptance::Held { .. } => "held",
        }
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if let CompositionalLanguageEncodingAcceptance::Held { reason } = &report.acceptance {
        writeln!(output, "report_hold_reason={}", encode_value(reason))
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    writeln!(output, "benchmark_identity={}", report.benchmark_identity)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "randomized_order_seed={:#018x}",
        report.randomized_order_seed
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "benchmark_threads={}", report.benchmark_threads)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "warmup_passes={}", report.warmup_passes)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "required_sample_ns={}", report.required_sample_ns)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "target_triple={}", report.host.target_triple)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "target_arch={}", report.host.target_arch)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "target_os={}", report.host.target_os)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "target_env={}", report.host.target_env)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "rustc_version={}",
        encode_value(&report.host.rustc_version)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "processor_identifier={}",
        encode_value(&report.host.processor_identifier)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "available_parallelism={}",
        report.host.available_parallelism
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "logical_processor_count={}",
        report.host.logical_processor_count
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "power_policy={}",
        encode_value(&report.host.power_policy)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "release_profile={}", report.host.release_profile)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "thread_affinity_pinned={}",
        report.host.thread_affinity_pinned
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if let Some(core) = report.host.pinned_logical_core {
        writeln!(output, "pinned_logical_core={core}")
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    writeln!(
        output,
        "learned_dimensions={}",
        join_usize_list(&report.hyperparameters.dimensions)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "decision_dense_dimension={}",
        report.hyperparameters.decision_dimension
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "training_epochs={}", report.hyperparameters.epochs)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "training_initialization_seed={:#018x}",
        report.hyperparameters.initialization_seed
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "training_learning_rate={}",
        report.hyperparameters.learning_rate_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "training_beta1={}",
        report.hyperparameters.beta1_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "training_beta2={}",
        report.hyperparameters.beta2_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "training_epsilon={}",
        report.hyperparameters.epsilon_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "second_process_ready={}",
        report.second_process_ready
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if let Some(identity) = &report.second_process_reference_identity {
        writeln!(output, "second_process_reference_identity={identity}")
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    for corpus in &report.corpora {
        writeln!(output, "[corpus={}]", corpus.corpus.label())
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "meaning_count={}", corpus.meaning_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "example_count={}", corpus.example_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "template_count={}", corpus.template_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "meaning_digest={}", corpus.meaning_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "surface_digest={}", corpus.surface_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    for split in &report.splits {
        writeln!(
            output,
            "[split={}]",
            encode_value(&format!("{}|{}", split.corpus.label(), split.split.label()))
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "train_meaning_count={}", split.train_meaning_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "test_meaning_count={}", split.test_meaning_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "train_example_count={}", split.train_example_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "test_example_count={}", split.test_example_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "train_digest={}", split.train_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "test_digest={}", split.test_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "all_atoms_in_train={}", split.all_atoms_in_train)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "pairwise_coverage_in_train={}",
            split.pairwise_coverage_in_train
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "holdout_meanings_unseen={}",
            split.holdout_meanings_unseen
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "semantic_first_membership={}",
            split.semantic_first_membership
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    for measurement in &report.measurements {
        writeln!(
            output,
            "[measurement={}]",
            encode_value(&measurement.key.label())
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "sample_count={}", measurement.sample_count)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "iterations_per_sample={}",
            measurement.iterations_per_sample
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "examples_per_call={}",
            measurement.examples_per_call
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        write_accuracy_counts(&mut output, "train", &measurement.train_accuracy)?;
        write_accuracy_counts(&mut output, "holdout", &measurement.holdout_accuracy)?;
        writeln!(
            output,
            "payload_bits_per_example={}",
            measurement.payload_bits_per_example
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "parameter_bits={}", measurement.parameter_bits)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "peak_temporary_bytes={}",
            measurement.peak_temporary_bytes
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        write_summary_u64(
            &mut output,
            "encode_latency_ns_per_example",
            &measurement.encode_latency_ns_per_example,
        )?;
        write_summary_u64(
            &mut output,
            "decode_latency_ns_per_example",
            &measurement.decode_latency_ns_per_example,
        )?;
        writeln!(
            output,
            "edit_meaning_count={}",
            measurement.edit_locality.meaning_count
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "edit_polarity_changed_coordinates_total={}",
            measurement.edit_locality.polarity_changed_coordinates_total
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "edit_middle_factor_changed_coordinates_total={}",
            measurement
                .edit_locality
                .middle_factor_changed_coordinates_total
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "edit_lexical_changed_coordinates_total={}",
            measurement.edit_locality.lexical_changed_coordinates_total
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "coordinate_factor_alignment_bits={:#018x}",
            measurement.coordinate_factor_alignment_bits
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "feature_digest={}", measurement.feature_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "output_digest={}", measurement.output_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    for alias in &report.aliases {
        writeln!(
            output,
            "[alias={}]",
            encode_value(&format!(
                "{}|{}|{}",
                alias.corpus.label(),
                alias.split.label(),
                alias.alias.label()
            ))
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "target={}", alias.target.label())
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "feature_digest={}", alias.feature_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "output_digest={}", alias.output_digest)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    writeln!(output, "[decision=global]")
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "both_corpora_present={}",
        report.decision.both_corpora_present
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_target_custody={}",
        report.decision.exact_target_custody
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "aliases_consistent={}",
        report.decision.aliases_consistent
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "learned_stable={}", report.decision.learned_stable)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "factorization_useful={}",
        report.decision.factorization_useful
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "squarebit_specific={}",
        report.decision.squarebit_specific
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "semantic_only={}", report.decision.semantic_only)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "classification={}",
        report.decision.classification.label()
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if let Some(reason) = &report.decision.hold_reason {
        writeln!(output, "hold_reason={}", encode_value(reason))
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    for decision in &report.decision.per_corpus {
        writeln!(output, "[decision={}]", decision.corpus.label())
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "exact_reconstruction_preserved={}",
            decision.exact_reconstruction_preserved
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "systematic_accuracy_strict_win={}",
            decision.systematic_accuracy_strict_win
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "edit_locality_strict_win={}",
            decision.edit_locality_strict_win
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(output, "beats_whole_symbol={}", decision.beats_whole_symbol)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        writeln!(
            output,
            "ties_strong_factored_accuracy={}",
            decision.ties_strong_factored_accuracy
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }

    Ok(output)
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
    mode: CompositionalLanguageEncodingMode,
    host: &CompositionalHostEnvironment,
    hyperparameters: &CompositionalLearningHyperparameters,
    corpora: &[CompositionalCorpusRecord],
    splits: &[CompositionalSplitRecord],
    measurements: &[CompositionalEncodingMeasurement],
    inputs: BenchmarkIdentityInputs<'_>,
) -> Result<String, CompositionalLanguageEncodingError> {
    let mut fingerprint = String::new();
    writeln!(
        fingerprint,
        "schema={COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION}"
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "tool_version={}", inputs.tool_version)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "source_build_identity={}",
        inputs.source_build_identity
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "executable_sha256={}",
        inputs.executable_sha256
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "build_configuration={}",
        encode_value(inputs.build_configuration)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "cargo_lock_sha256={}",
        inputs.cargo_lock_sha256
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "mode={}", mode.label())
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "release_profile={}", host.release_profile)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "target={}", host.target_triple)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "rustc={}", host.rustc_version)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "cpu={}", host.processor_identifier)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "power_policy={}", host.power_policy)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "thread_affinity_pinned={}",
        host.thread_affinity_pinned
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if let Some(core) = host.pinned_logical_core {
        writeln!(fingerprint, "pinned_logical_core={core}")
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    writeln!(fingerprint, "sample_count={}", mode.sample_count())
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "target_sample_ns={}", mode.target_sample_ns())
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "random_seed={:#018x}", mode.random_seed())
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "learned_dimensions={}",
        join_usize_list(&hyperparameters.dimensions)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "decision_dense_dimension={}",
        hyperparameters.decision_dimension
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "training_epochs={}", hyperparameters.epochs)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "training_initialization_seed={:#018x}",
        hyperparameters.initialization_seed
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "training_learning_rate={}",
        hyperparameters.learning_rate_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "training_beta1={}", hyperparameters.beta1_text)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(fingerprint, "training_beta2={}", hyperparameters.beta2_text)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "training_epsilon={}",
        hyperparameters.epsilon_text
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    for corpus in corpora {
        writeln!(
            fingerprint,
            "corpus={}|{}|{}|{}|{}|{}",
            corpus.corpus.label(),
            corpus.meaning_count,
            corpus.example_count,
            corpus.template_count,
            corpus.meaning_digest,
            corpus.surface_digest
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    for split in splits {
        writeln!(
            fingerprint,
            "split={}|{}|{}|{}|{}|{}|{}|{}|{}",
            split.corpus.label(),
            split.split.label(),
            split.train_meaning_count,
            split.test_meaning_count,
            split.train_example_count,
            split.test_example_count,
            split.train_digest,
            split.test_digest,
            split.semantic_first_membership
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    for measurement in measurements {
        writeln!(
            fingerprint,
            "measurement={}|{}|{}|{}|{}",
            measurement.key.label(),
            measurement.sample_count,
            measurement.examples_per_call,
            measurement.payload_bits_per_example,
            measurement.parameter_bits
        )
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    }
    Ok(sha256_hex(fingerprint.as_bytes()))
}

fn measure_encoding(
    entry: &CorpusWorkMatrixEntry,
    key: CompositionalMeasurementKey,
    mode: CompositionalLanguageEncodingMode,
) -> Result<CompositionalEncodingMeasurement, CompositionalLanguageEncodingError> {
    validate_measurement_key(key)?;
    let training_targets = entry
        .train_examples
        .iter()
        .map(CompositionalCorpusExample::factor_values)
        .collect::<Vec<_>>();
    let class_counts = key.corpus.factor_cardinalities();
    let trained_model = match key.encoding {
        CompositionalEncodingKind::ProductState => {
            let train_features = build_fixed_feature_matrix(
                &entry.train_examples,
                CompositionalEncodingKind::ProductState,
                None,
            )?;
            let holdout_features = build_fixed_feature_matrix(
                &entry.test_examples,
                CompositionalEncodingKind::ProductState,
                None,
            )?;
            let decoder = train_linear_decoder(
                &train_features,
                &training_targets,
                &class_counts,
                false,
                key,
            )?;
            TrainedRepresentationModel::Fixed {
                key,
                decoder: decoder.decoder,
                train_features,
                holdout_features,
            }
        }
        CompositionalEncodingKind::FactoredOneHot => {
            let train_features = build_fixed_feature_matrix(
                &entry.train_examples,
                CompositionalEncodingKind::FactoredOneHot,
                None,
            )?;
            let holdout_features = build_fixed_feature_matrix(
                &entry.test_examples,
                CompositionalEncodingKind::FactoredOneHot,
                None,
            )?;
            let decoder = train_linear_decoder(
                &train_features,
                &training_targets,
                &class_counts,
                false,
                key,
            )?;
            TrainedRepresentationModel::Fixed {
                key,
                decoder: decoder.decoder,
                train_features,
                holdout_features,
            }
        }
        CompositionalEncodingKind::WholeOneHot => {
            let train_features = build_fixed_feature_matrix(
                &entry.train_examples,
                CompositionalEncodingKind::WholeOneHot,
                None,
            )?;
            let holdout_features = build_fixed_feature_matrix(
                &entry.test_examples,
                CompositionalEncodingKind::WholeOneHot,
                None,
            )?;
            let decoder = train_linear_decoder(
                &train_features,
                &training_targets,
                &class_counts,
                false,
                key,
            )?;
            TrainedRepresentationModel::Fixed {
                key,
                decoder: decoder.decoder,
                train_features,
                holdout_features,
            }
        }
        CompositionalEncodingKind::FactoredDense => {
            let dimension = key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )?;
            let result = train_factored_dense_model(
                &entry.train_examples,
                &training_targets,
                &class_counts,
                dimension,
                key,
            )?;
            TrainedRepresentationModel::FactoredDense {
                model: result.model,
            }
        }
        CompositionalEncodingKind::WholeDense => {
            let dimension = key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )?;
            let result = train_whole_dense_model(
                &entry.train_examples,
                &training_targets,
                &class_counts,
                dimension,
                key,
            )?;
            TrainedRepresentationModel::WholeDense {
                model: result.model,
            }
        }
        CompositionalEncodingKind::PackedFeatures => {
            return Err(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )
        }
    };

    let train_accuracy = evaluate_accuracy(&trained_model, &entry.train_examples)?;
    let holdout_accuracy = evaluate_accuracy(&trained_model, &entry.test_examples)?;
    let feature_digest =
        measurement_feature_digest(&trained_model, &entry.train_examples, &entry.test_examples)?;
    let output_digest =
        measurement_output_digest(&trained_model, &entry.train_examples, &entry.test_examples)?;
    let edit_locality = evaluate_edit_locality(&trained_model, key.corpus)?;
    let coordinate_factor_alignment_bits =
        evaluate_alignment_bits(&trained_model, &entry.train_examples, &entry.test_examples)?;
    let payload_bits_per_example = payload_bits_per_example(&entry.record, key)?;
    let parameter_bits = parameter_bits(&entry.record, key)?;
    let peak_temporary_bytes = peak_temporary_bytes(key)?;
    let examples_per_call = entry.train_examples.len() + entry.test_examples.len();
    let encode_iterations = calibrate_measurement_iterations(
        &trained_model,
        &entry.train_examples,
        &entry.test_examples,
        Stage::Encode,
        mode.target_sample_ns(),
    )?;
    let decode_iterations = calibrate_measurement_iterations(
        &trained_model,
        &entry.train_examples,
        &entry.test_examples,
        Stage::Decode,
        mode.target_sample_ns(),
    )?;
    let iterations_per_sample = encode_iterations.max(decode_iterations);
    let encode_latency_ns_per_example = measure_latency_with_iterations(
        &trained_model,
        &entry.train_examples,
        &entry.test_examples,
        mode,
        Stage::Encode,
        iterations_per_sample,
    )?;
    let decode_latency_ns_per_example = measure_latency_with_iterations(
        &trained_model,
        &entry.train_examples,
        &entry.test_examples,
        mode,
        Stage::Decode,
        iterations_per_sample,
    )?;

    Ok(CompositionalEncodingMeasurement {
        key,
        sample_count: mode.sample_count(),
        iterations_per_sample,
        examples_per_call,
        train_accuracy,
        holdout_accuracy,
        payload_bits_per_example,
        parameter_bits,
        peak_temporary_bytes,
        encode_latency_ns_per_example,
        decode_latency_ns_per_example,
        edit_locality,
        coordinate_factor_alignment_bits,
        feature_digest,
        output_digest,
    })
}

#[derive(Clone, Copy)]
enum Stage {
    Encode,
    Decode,
}

fn build_work_matrix() -> Result<Vec<CorpusWorkMatrixEntry>, CompositionalLanguageEncodingError> {
    let mut entries = Vec::new();
    for corpus in CompositionalCorpusKind::ALL {
        for split in CompositionalSplitKind::for_corpus(corpus) {
            entries.push(build_split_entry(corpus, *split)?);
        }
    }
    Ok(entries)
}

fn build_corpus_record(
    corpus: CompositionalCorpusKind,
) -> Result<CompositionalCorpusRecord, CompositionalLanguageEncodingError> {
    let examples = build_examples(corpus)?;
    let meaning_digest = sha256_hex(
        examples
            .iter()
            .map(|example| {
                format!(
                    "{}|{}|{:?}\n",
                    example.meaning_ordinal(),
                    example.corpus.label(),
                    example.factor_values()
                )
            })
            .collect::<String>()
            .as_bytes(),
    );
    let surface_digest = sha256_hex(
        examples
            .iter()
            .map(|example| format!("{}|{}\n", example.example_id, example.surface))
            .collect::<String>()
            .as_bytes(),
    );
    Ok(CompositionalCorpusRecord {
        corpus,
        meaning_count: corpus.meaning_count(),
        example_count: examples.len(),
        template_count: corpus.template_count(),
        meaning_digest,
        surface_digest,
    })
}

fn build_split_entry(
    corpus: CompositionalCorpusKind,
    split: CompositionalSplitKind,
) -> Result<CorpusWorkMatrixEntry, CompositionalLanguageEncodingError> {
    let examples = build_examples(corpus)?;
    let (train_examples, test_examples) = split_examples(&examples, split)?;
    validate_split(corpus, split, &train_examples, &test_examples)?;
    let train_meanings = unique_meaning_ordinals(&train_examples);
    let test_meanings = unique_meaning_ordinals(&test_examples);
    let record = CompositionalSplitRecord {
        corpus,
        split,
        train_meaning_count: train_meanings.len(),
        test_meaning_count: test_meanings.len(),
        train_example_count: train_examples.len(),
        test_example_count: test_examples.len(),
        train_digest: digest_examples(&train_examples),
        test_digest: digest_examples(&test_examples),
        all_atoms_in_train: atoms_present(corpus, &train_examples),
        pairwise_coverage_in_train: pairwise_coverage(corpus, &train_examples),
        holdout_meanings_unseen: train_meanings.is_disjoint(&test_meanings),
        semantic_first_membership: true,
    };
    Ok(CorpusWorkMatrixEntry {
        record,
        train_examples,
        test_examples,
    })
}

fn build_examples(
    corpus: CompositionalCorpusKind,
) -> Result<Vec<CompositionalCorpusExample>, CompositionalLanguageEncodingError> {
    let mut examples = Vec::new();
    match corpus {
        CompositionalCorpusKind::Navigation => {
            for ordinal in 0..corpus.meaning_count() {
                let meaning = NavigationMeaning::from_ordinal(ordinal)?;
                let example_id = format!("navigation:m{ordinal:02}");
                examples.push(CompositionalCorpusExample {
                    corpus,
                    meaning: CompositionalMeaning::Navigation(meaning),
                    template: None,
                    example_id,
                    surface: meaning.surface(),
                });
            }
        }
        CompositionalCorpusKind::Event => {
            for ordinal in 0..corpus.meaning_count() {
                let meaning = EventMeaning::from_ordinal(ordinal)?;
                for template in EventTemplate::ALL {
                    let example_id = format!("event:m{ordinal:03}:{}", template.label());
                    examples.push(CompositionalCorpusExample {
                        corpus,
                        meaning: CompositionalMeaning::Event(meaning),
                        template: Some(template),
                        example_id,
                        surface: meaning.surface(template),
                    });
                }
            }
        }
    }
    Ok(examples)
}

fn split_examples(
    examples: &[CompositionalCorpusExample],
    split: CompositionalSplitKind,
) -> Result<
    (
        Vec<CompositionalCorpusExample>,
        Vec<CompositionalCorpusExample>,
    ),
    CompositionalLanguageEncodingError,
> {
    let Some(first) = examples.first() else {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejected);
    };
    let corpus = first.corpus;
    let mut train = Vec::new();
    let mut test = Vec::new();
    match split {
        CompositionalSplitKind::TemplateTransfer => {
            if corpus != CompositionalCorpusKind::Event {
                return Err(CompositionalLanguageEncodingError::SplitValidation(
                    "template transfer applies only to the event corpus".to_owned(),
                ));
            }
            for example in examples {
                if example.template == Some(EventTemplate::Active) {
                    train.push(example.clone());
                } else {
                    test.push(example.clone());
                }
            }
        }
        _ => {
            for example in examples {
                if split_holds_out_meaning(example.meaning, split) {
                    test.push(example.clone());
                } else {
                    train.push(example.clone());
                }
            }
        }
    }
    Ok((train, test))
}

fn split_holds_out_meaning(meaning: CompositionalMeaning, split: CompositionalSplitKind) -> bool {
    match (meaning, split) {
        (CompositionalMeaning::Navigation(meaning), CompositionalSplitKind::Iid) => {
            let lexical = meaning.primitive.ordinal();
            let subordinal = meaning.ordinal() >> 2;
            permutation_16(subordinal, lexical * 3 + 1) < 4
        }
        (
            CompositionalMeaning::Navigation(meaning),
            CompositionalSplitKind::LexicalRecombination,
        ) => {
            meaning.primitive == NavigationPrimitive::Pull
                && meaning.direction == NavigationDirection::Right
                && meaning.count == NavigationCount::Twice
        }
        (CompositionalMeaning::Navigation(meaning), CompositionalSplitKind::CrossFeature) => {
            meaning.direction == NavigationDirection::Right
                && meaning.count == NavigationCount::Twice
                && meaning.polarity == SemanticPolarity::Negative
        }
        (CompositionalMeaning::Event(meaning), CompositionalSplitKind::Iid) => {
            let lexical = meaning.agent.ordinal() * 7 + meaning.predicate.ordinal() * 5 + 1;
            let subordinal = meaning.ordinal() >> 4;
            permutation_8(subordinal, lexical) < 2
        }
        (CompositionalMeaning::Event(meaning), CompositionalSplitKind::LexicalRecombination) => {
            meaning.predicate == EventPredicate::Avoids
                && meaning.patient_class == EventPatientClass::Inanimate
                && meaning.tense == EventTense::Past
        }
        (CompositionalMeaning::Event(meaning), CompositionalSplitKind::CrossFeature) => {
            meaning.patient_class == EventPatientClass::Inanimate
                && meaning.tense == EventTense::Past
                && meaning.polarity == SemanticPolarity::Negative
        }
        (_, CompositionalSplitKind::TemplateTransfer) => false,
    }
}

fn validate_split(
    corpus: CompositionalCorpusKind,
    split: CompositionalSplitKind,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
) -> Result<(), CompositionalLanguageEncodingError> {
    if train_examples.is_empty() || test_examples.is_empty() {
        return Err(CompositionalLanguageEncodingError::SplitValidation(
            format!(
                "{} {} split must retain both train and test partitions",
                corpus.label(),
                split.label()
            ),
        ));
    }
    let train_ids = train_examples
        .iter()
        .map(|example| example.example_id.clone())
        .collect::<BTreeSet<_>>();
    let test_ids = test_examples
        .iter()
        .map(|example| example.example_id.clone())
        .collect::<BTreeSet<_>>();
    if !train_ids.is_disjoint(&test_ids) {
        return Err(CompositionalLanguageEncodingError::SplitValidation(
            format!(
                "{} {} split leaked example identity between train and test",
                corpus.label(),
                split.label()
            ),
        ));
    }
    if !atoms_present(corpus, train_examples) {
        return Err(CompositionalLanguageEncodingError::SplitValidation(
            format!(
                "{} {} split failed train atom coverage",
                corpus.label(),
                split.label()
            ),
        ));
    }
    if split == CompositionalSplitKind::CrossFeature && !pairwise_coverage(corpus, train_examples) {
        return Err(CompositionalLanguageEncodingError::SplitValidation(
            format!(
                "{} cross-feature split failed pairwise coverage",
                corpus.label()
            ),
        ));
    }
    if split.is_systematic() {
        let train_meanings = unique_meaning_ordinals(train_examples);
        let test_meanings = unique_meaning_ordinals(test_examples);
        if !train_meanings.is_disjoint(&test_meanings) {
            return Err(CompositionalLanguageEncodingError::SplitValidation(
                format!(
                    "{} {} split leaked complete meanings",
                    corpus.label(),
                    split.label()
                ),
            ));
        }
    }
    for example in train_examples {
        if split == CompositionalSplitKind::TemplateTransfer {
            if example.template != Some(EventTemplate::Active) {
                return Err(CompositionalLanguageEncodingError::SplitValidation(
                    "event template-transfer train partition must contain only active surfaces"
                        .to_owned(),
                ));
            }
        } else if split_holds_out_meaning(example.meaning, split) {
            return Err(CompositionalLanguageEncodingError::SplitValidation(
                format!(
                    "{} {} split misassigned a held-out meaning to train",
                    corpus.label(),
                    split.label()
                ),
            ));
        }
    }
    for example in test_examples {
        match split {
            CompositionalSplitKind::TemplateTransfer => {
                if example.template != Some(EventTemplate::RoleMarked) {
                    return Err(CompositionalLanguageEncodingError::SplitValidation(
                        "event template-transfer test partition must contain only role-marked surfaces"
                            .to_owned(),
                    ));
                }
            }
            _ if !split_holds_out_meaning(example.meaning, split) => {
                return Err(CompositionalLanguageEncodingError::SplitValidation(
                    format!(
                        "{} {} split misassigned a training meaning to test",
                        corpus.label(),
                        split.label()
                    ),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

fn atoms_present(corpus: CompositionalCorpusKind, examples: &[CompositionalCorpusExample]) -> bool {
    let cardinalities = corpus.factor_cardinalities();
    let mut seen = cardinalities
        .iter()
        .map(|&cardinality| vec![false; cardinality])
        .collect::<Vec<_>>();
    for example in examples {
        for (factor_index, value) in example.factor_values().into_iter().enumerate() {
            seen[factor_index][value] = true;
        }
    }
    seen.into_iter()
        .all(|values| values.into_iter().all(std::convert::identity))
}

fn pairwise_coverage(
    corpus: CompositionalCorpusKind,
    examples: &[CompositionalCorpusExample],
) -> bool {
    let cardinalities = corpus.factor_cardinalities();
    let mut seen = BTreeSet::new();
    for example in examples {
        let factors = example.factor_values();
        for left in 0..FACTOR_COUNT {
            for right in (left + 1)..FACTOR_COUNT {
                seen.insert((left, factors[left], right, factors[right]));
            }
        }
    }
    for left in 0..FACTOR_COUNT {
        for right in (left + 1)..FACTOR_COUNT {
            for left_value in 0..cardinalities[left] {
                for right_value in 0..cardinalities[right] {
                    if !seen.contains(&(left, left_value, right, right_value)) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn unique_meaning_ordinals(examples: &[CompositionalCorpusExample]) -> BTreeSet<usize> {
    examples
        .iter()
        .map(CompositionalCorpusExample::meaning_ordinal)
        .collect()
}

fn digest_examples(examples: &[CompositionalCorpusExample]) -> String {
    sha256_hex(
        examples
            .iter()
            .map(|example| {
                format!(
                    "{}|{}|{}|{:?}\n",
                    example.example_id,
                    example.meaning_ordinal(),
                    example.surface,
                    example.factor_values()
                )
            })
            .collect::<String>()
            .as_bytes(),
    )
}

fn permutation_16(index: usize, offset: usize) -> usize {
    (index * 5 + offset) & 15
}

fn permutation_8(index: usize, offset: usize) -> usize {
    (index * 5 + offset) & 7
}

fn validate_measurement_key(
    key: CompositionalMeasurementKey,
) -> Result<(), CompositionalLanguageEncodingError> {
    match key.encoding {
        CompositionalEncodingKind::PackedFeatures => Err(
            CompositionalLanguageEncodingError::InvalidEncodingDimension {
                encoding: key.encoding,
                value: key.dimension,
            },
        ),
        _ if key.encoding.requires_dimension() && key.dimension.is_none() => Err(
            CompositionalLanguageEncodingError::InvalidEncodingDimension {
                encoding: key.encoding,
                value: key.dimension,
            },
        ),
        _ if !key.encoding.requires_dimension() && key.dimension.is_some() => Err(
            CompositionalLanguageEncodingError::InvalidEncodingDimension {
                encoding: key.encoding,
                value: key.dimension,
            },
        ),
        _ => Ok(()),
    }
}

fn build_fixed_feature_matrix(
    examples: &[CompositionalCorpusExample],
    encoding: CompositionalEncodingKind,
    dimension: Option<usize>,
) -> Result<Vec<Vec<f64>>, CompositionalLanguageEncodingError> {
    examples
        .iter()
        .map(|example| build_fixed_feature_vector(example.clone(), encoding, dimension))
        .collect()
}

fn build_fixed_feature_vector(
    example: CompositionalCorpusExample,
    encoding: CompositionalEncodingKind,
    dimension: Option<usize>,
) -> Result<Vec<f64>, CompositionalLanguageEncodingError> {
    if dimension.is_some() {
        return Err(
            CompositionalLanguageEncodingError::InvalidEncodingDimension {
                encoding,
                value: dimension,
            },
        );
    }
    let corpus = example.corpus;
    match encoding {
        CompositionalEncodingKind::ProductState | CompositionalEncodingKind::PackedFeatures => {
            let bits = match example.meaning {
                CompositionalMeaning::Navigation(meaning) => meaning
                    .product_state()?
                    .coordinates()
                    .into_iter()
                    .map(f64::from)
                    .collect::<Vec<_>>(),
                CompositionalMeaning::Event(meaning) => meaning
                    .product_state()?
                    .coordinates()
                    .into_iter()
                    .map(f64::from)
                    .collect::<Vec<_>>(),
            };
            Ok(bits)
        }
        CompositionalEncodingKind::FactoredOneHot => {
            let cardinalities = corpus.factor_cardinalities();
            let mut vector = vec![0.0; corpus.one_hot_dimensions()];
            let mut offset = 0;
            for (factor_index, value) in example.factor_values().into_iter().enumerate() {
                vector[offset + value] = 1.0;
                offset += cardinalities[factor_index];
            }
            Ok(vector)
        }
        CompositionalEncodingKind::WholeOneHot => {
            let mut vector = vec![0.0; corpus.meaning_count()];
            vector[example.meaning_ordinal()] = 1.0;
            Ok(vector)
        }
        _ => Err(
            CompositionalLanguageEncodingError::InvalidEncodingDimension {
                encoding,
                value: dimension,
            },
        ),
    }
}

fn payload_bits_per_example(
    split: &CompositionalSplitRecord,
    key: CompositionalMeasurementKey,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let corpus = key.corpus;
    let value = match key.encoding {
        CompositionalEncodingKind::ProductState | CompositionalEncodingKind::PackedFeatures => {
            corpus.product_dimensions().div_ceil(8) * 8
        }
        CompositionalEncodingKind::FactoredOneHot => corpus.one_hot_dimensions(),
        CompositionalEncodingKind::WholeOneHot => corpus.meaning_count(),
        CompositionalEncodingKind::FactoredDense | CompositionalEncodingKind::WholeDense => {
            key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )? * std::mem::size_of::<f64>()
                * 8
        }
    };
    let _ = split;
    Ok(value)
}

fn parameter_bits(
    split: &CompositionalSplitRecord,
    key: CompositionalMeasurementKey,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let class_total: usize = key.corpus.factor_cardinalities().iter().sum();
    let parameter_count = match key.encoding {
        CompositionalEncodingKind::ProductState | CompositionalEncodingKind::PackedFeatures => {
            let input_dim = key.corpus.product_dimensions();
            class_total
                .checked_mul(input_dim)
                .and_then(|value| value.checked_add(class_total))
                .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
                    "product decoder parameter count",
                ))?
        }
        CompositionalEncodingKind::FactoredOneHot => {
            let input_dim = key.corpus.one_hot_dimensions();
            class_total
                .checked_mul(input_dim)
                .and_then(|value| value.checked_add(class_total))
                .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
                    "factored one-hot parameter count",
                ))?
        }
        CompositionalEncodingKind::WholeOneHot => {
            let input_dim = key.corpus.meaning_count();
            class_total
                .checked_mul(input_dim)
                .and_then(|value| value.checked_add(class_total))
                .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
                    "whole one-hot parameter count",
                ))?
        }
        CompositionalEncodingKind::FactoredDense => {
            let dimension = key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )?;
            let embedding_count: usize = key.corpus.factor_cardinalities().iter().sum();
            embedding_count
                .checked_mul(dimension)
                .and_then(|value| value.checked_add(class_total.checked_mul(dimension)?))
                .and_then(|value| value.checked_add(class_total))
                .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
                    "factored dense parameter count",
                ))?
        }
        CompositionalEncodingKind::WholeDense => {
            let dimension = key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )?;
            split
                .train_meaning_count
                .checked_add(1)
                .and_then(|value| value.checked_mul(dimension))
                .and_then(|value| value.checked_add(class_total.checked_mul(dimension)?))
                .and_then(|value| value.checked_add(class_total))
                .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
                    "whole dense parameter count",
                ))?
        }
    };
    parameter_count
        .checked_mul(std::mem::size_of::<f64>() * 8)
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "parameter bits",
        ))
}

fn peak_temporary_bytes(
    key: CompositionalMeasurementKey,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let latent_dim = match key.encoding {
        CompositionalEncodingKind::ProductState | CompositionalEncodingKind::PackedFeatures => {
            key.corpus.product_dimensions()
        }
        CompositionalEncodingKind::FactoredOneHot => key.corpus.one_hot_dimensions(),
        CompositionalEncodingKind::WholeOneHot => key.corpus.meaning_count(),
        CompositionalEncodingKind::FactoredDense | CompositionalEncodingKind::WholeDense => {
            key.dimension.ok_or(
                CompositionalLanguageEncodingError::InvalidEncodingDimension {
                    encoding: key.encoding,
                    value: key.dimension,
                },
            )?
        }
    };
    latent_dim
        .checked_add(4)
        .and_then(|value| value.checked_mul(std::mem::size_of::<f64>()))
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "peak temporary bytes",
        ))
}

fn train_linear_decoder(
    features: &[Vec<f64>],
    targets: &[[usize; FACTOR_COUNT]],
    class_counts: &[usize; FACTOR_COUNT],
    random_init: bool,
    key: CompositionalMeasurementKey,
) -> Result<LinearDecoderTrainingResult, CompositionalLanguageEncodingError> {
    let input_dim = features.first().map_or(0, Vec::len);
    let mut weights = class_counts
        .iter()
        .map(|&classes| vec![0.0; classes * input_dim])
        .collect::<Vec<_>>();
    let mut biases = class_counts
        .iter()
        .map(|&classes| vec![0.0; classes])
        .collect::<Vec<_>>();
    if random_init {
        let mut state = seed_for_key(key, 0x91d7_51c2_437f_07c1);
        for head in &mut weights {
            for value in head {
                *value = random_small_value(&mut state, input_dim.max(1));
            }
        }
        for bias in &mut biases {
            for value in bias {
                *value = random_small_value(&mut state, input_dim.max(1));
            }
        }
    }
    let mut weight_m = weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut weight_v = weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_m = biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_v = biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut logits = [0.0_f64; 4];
    let mut probabilities = [0.0_f64; 4];
    for epoch in 1..=TRAINING_EPOCHS {
        let mut gradient_weights = weights
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut gradient_biases = biases
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut loss = 0.0;
        for (example_index, feature) in features.iter().enumerate() {
            let target = targets[example_index];
            for factor_index in 0..FACTOR_COUNT {
                let classes = class_counts[factor_index];
                debug_assert!(classes <= 4);
                for class in 0..classes {
                    let mut sum = biases[factor_index][class];
                    let row_offset = class * input_dim;
                    for (dimension, value) in feature.iter().copied().enumerate() {
                        sum += weights[factor_index][row_offset + dimension] * value;
                    }
                    logits[class] = sum;
                }
                loss += softmax_loss_and_probabilities(
                    &mut probabilities,
                    &logits[..classes],
                    target[factor_index],
                )?;
                for class in 0..classes {
                    let delta = probabilities[class] - f64::from(class == target[factor_index]);
                    gradient_biases[factor_index][class] += delta;
                    let row_offset = class * input_dim;
                    for (dimension, value) in feature.iter().copied().enumerate() {
                        gradient_weights[factor_index][row_offset + dimension] += delta * value;
                    }
                }
            }
        }
        if !loss.is_finite() {
            return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
        }
        let normalizer = (features.len() * FACTOR_COUNT) as f64;
        for factor_index in 0..FACTOR_COUNT {
            scale_slice(&mut gradient_weights[factor_index], 1.0 / normalizer);
            scale_slice(&mut gradient_biases[factor_index], 1.0 / normalizer);
            adam_update(
                &mut weights[factor_index],
                &gradient_weights[factor_index],
                &mut weight_m[factor_index],
                &mut weight_v[factor_index],
                epoch,
            )?;
            adam_update(
                &mut biases[factor_index],
                &gradient_biases[factor_index],
                &mut bias_m[factor_index],
                &mut bias_v[factor_index],
                epoch,
            )?;
        }
    }
    Ok(LinearDecoderTrainingResult {
        decoder: TrainedLinearDecoder {
            input_dim,
            class_counts: *class_counts,
            weights,
            biases,
        },
    })
}

fn train_factored_dense_model(
    examples: &[CompositionalCorpusExample],
    targets: &[[usize; FACTOR_COUNT]],
    class_counts: &[usize; FACTOR_COUNT],
    dimension: usize,
    key: CompositionalMeasurementKey,
) -> Result<FactorDenseTrainingResult, CompositionalLanguageEncodingError> {
    let cardinalities = key.corpus.factor_cardinalities();
    let mut factor_embeddings = cardinalities
        .iter()
        .map(|&cardinality| vec![0.0; cardinality * dimension])
        .collect::<Vec<_>>();
    let mut embedding_m = factor_embeddings
        .iter()
        .map(|factor| vec![0.0; factor.len()])
        .collect::<Vec<_>>();
    let mut embedding_v = factor_embeddings
        .iter()
        .map(|factor| vec![0.0; factor.len()])
        .collect::<Vec<_>>();
    let mut state = seed_for_key(key, 0x1ef9_2294_b512_73e2);
    for factor in &mut factor_embeddings {
        for value in factor {
            *value = random_small_value(&mut state, dimension.max(1));
        }
    }
    let decoder_result = train_linear_decoder(
        &[vec![0.0; dimension]],
        &[[0, 0, 0, 0, 0]],
        class_counts,
        true,
        key,
    )?;
    let mut decoder = decoder_result.decoder;
    let mut weight_m = decoder
        .weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut weight_v = decoder
        .weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_m = decoder
        .biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_v = decoder
        .biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut latent = vec![0.0; dimension];
    let mut latent_gradient = vec![0.0; dimension];
    let mut logits = [0.0_f64; 4];
    let mut probabilities = [0.0_f64; 4];
    for epoch in 1..=TRAINING_EPOCHS {
        let mut gradient_embeddings = factor_embeddings
            .iter()
            .map(|factor| vec![0.0; factor.len()])
            .collect::<Vec<_>>();
        let mut gradient_weights = decoder
            .weights
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut gradient_biases = decoder
            .biases
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut loss = 0.0;
        for (example_index, example) in examples.iter().enumerate() {
            latent.fill(0.0);
            for factor_index in 0..FACTOR_COUNT {
                let value = example.factor_values()[factor_index];
                let row_offset = value * dimension;
                for lane in 0..dimension {
                    latent[lane] += factor_embeddings[factor_index][row_offset + lane];
                }
            }
            latent_gradient.fill(0.0);
            let target = targets[example_index];
            for factor_index in 0..FACTOR_COUNT {
                let classes = class_counts[factor_index];
                for class in 0..classes {
                    let row_offset = class * dimension;
                    let mut sum = decoder.biases[factor_index][class];
                    for lane in 0..dimension {
                        sum += decoder.weights[factor_index][row_offset + lane] * latent[lane];
                    }
                    logits[class] = sum;
                }
                loss += softmax_loss_and_probabilities(
                    &mut probabilities,
                    &logits[..classes],
                    target[factor_index],
                )?;
                for class in 0..classes {
                    let delta = probabilities[class] - f64::from(class == target[factor_index]);
                    gradient_biases[factor_index][class] += delta;
                    let row_offset = class * dimension;
                    for lane in 0..dimension {
                        gradient_weights[factor_index][row_offset + lane] += delta * latent[lane];
                        latent_gradient[lane] +=
                            decoder.weights[factor_index][row_offset + lane] * delta;
                    }
                }
            }
            for factor_index in 0..FACTOR_COUNT {
                let value = example.factor_values()[factor_index];
                let row_offset = value * dimension;
                for lane in 0..dimension {
                    gradient_embeddings[factor_index][row_offset + lane] += latent_gradient[lane];
                }
            }
        }
        if !loss.is_finite() {
            return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
        }
        let normalizer = (examples.len() * FACTOR_COUNT) as f64;
        for factor_index in 0..FACTOR_COUNT {
            scale_slice(&mut gradient_embeddings[factor_index], 1.0 / normalizer);
            scale_slice(&mut gradient_weights[factor_index], 1.0 / normalizer);
            scale_slice(&mut gradient_biases[factor_index], 1.0 / normalizer);
            adam_update(
                &mut factor_embeddings[factor_index],
                &gradient_embeddings[factor_index],
                &mut embedding_m[factor_index],
                &mut embedding_v[factor_index],
                epoch,
            )?;
            adam_update(
                &mut decoder.weights[factor_index],
                &gradient_weights[factor_index],
                &mut weight_m[factor_index],
                &mut weight_v[factor_index],
                epoch,
            )?;
            adam_update(
                &mut decoder.biases[factor_index],
                &gradient_biases[factor_index],
                &mut bias_m[factor_index],
                &mut bias_v[factor_index],
                epoch,
            )?;
        }
    }
    Ok(FactorDenseTrainingResult {
        model: DenseFactorModel {
            dimension,
            factor_embeddings,
            decoder,
        },
    })
}

fn train_whole_dense_model(
    examples: &[CompositionalCorpusExample],
    targets: &[[usize; FACTOR_COUNT]],
    class_counts: &[usize; FACTOR_COUNT],
    dimension: usize,
    key: CompositionalMeasurementKey,
) -> Result<WholeDenseTrainingResult, CompositionalLanguageEncodingError> {
    let mut seen_meanings = vec![None; key.corpus.meaning_count()];
    let mut seen_order = Vec::new();
    for example in examples {
        let ordinal = example.meaning_ordinal();
        if seen_meanings[ordinal].is_none() {
            seen_meanings[ordinal] = Some(seen_order.len());
            seen_order.push(ordinal);
        }
    }
    let mut embeddings = vec![0.0; seen_order.len() * dimension];
    let mut embedding_m = vec![0.0; embeddings.len()];
    let mut embedding_v = vec![0.0; embeddings.len()];
    let mut unknown_vector = vec![0.0; dimension];
    let mut state = seed_for_key(key, 0x83c1_0794_2bd5_1150);
    for value in &mut embeddings {
        *value = random_small_value(&mut state, dimension.max(1));
    }
    for value in &mut unknown_vector {
        *value = 0.0;
    }
    let decoder_result = train_linear_decoder(
        &[vec![0.0; dimension]],
        &[[0, 0, 0, 0, 0]],
        class_counts,
        true,
        key,
    )?;
    let mut decoder = decoder_result.decoder;
    let mut weight_m = decoder
        .weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut weight_v = decoder
        .weights
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_m = decoder
        .biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut bias_v = decoder
        .biases
        .iter()
        .map(|head| vec![0.0; head.len()])
        .collect::<Vec<_>>();
    let mut logits = [0.0_f64; 4];
    let mut probabilities = [0.0_f64; 4];
    let mut latent_gradient = vec![0.0; dimension];
    for epoch in 1..=TRAINING_EPOCHS {
        let mut gradient_embeddings = vec![0.0; embeddings.len()];
        let mut gradient_weights = decoder
            .weights
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut gradient_biases = decoder
            .biases
            .iter()
            .map(|head| vec![0.0; head.len()])
            .collect::<Vec<_>>();
        let mut loss = 0.0;
        for (example_index, example) in examples.iter().enumerate() {
            let row = seen_meanings[example.meaning_ordinal()]
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            let row_offset = row * dimension;
            latent_gradient.fill(0.0);
            let target = targets[example_index];
            for factor_index in 0..FACTOR_COUNT {
                let classes = class_counts[factor_index];
                for class in 0..classes {
                    let weight_offset = class * dimension;
                    let mut sum = decoder.biases[factor_index][class];
                    for lane in 0..dimension {
                        sum += decoder.weights[factor_index][weight_offset + lane]
                            * embeddings[row_offset + lane];
                    }
                    logits[class] = sum;
                }
                loss += softmax_loss_and_probabilities(
                    &mut probabilities,
                    &logits[..classes],
                    target[factor_index],
                )?;
                for class in 0..classes {
                    let delta = probabilities[class] - f64::from(class == target[factor_index]);
                    gradient_biases[factor_index][class] += delta;
                    let weight_offset = class * dimension;
                    for lane in 0..dimension {
                        gradient_weights[factor_index][weight_offset + lane] +=
                            delta * embeddings[row_offset + lane];
                        latent_gradient[lane] +=
                            decoder.weights[factor_index][weight_offset + lane] * delta;
                    }
                }
            }
            for lane in 0..dimension {
                gradient_embeddings[row_offset + lane] += latent_gradient[lane];
            }
        }
        if !loss.is_finite() {
            return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
        }
        let normalizer = (examples.len() * FACTOR_COUNT) as f64;
        scale_slice(&mut gradient_embeddings, 1.0 / normalizer);
        adam_update(
            &mut embeddings,
            &gradient_embeddings,
            &mut embedding_m,
            &mut embedding_v,
            epoch,
        )?;
        for factor_index in 0..FACTOR_COUNT {
            scale_slice(&mut gradient_weights[factor_index], 1.0 / normalizer);
            scale_slice(&mut gradient_biases[factor_index], 1.0 / normalizer);
            adam_update(
                &mut decoder.weights[factor_index],
                &gradient_weights[factor_index],
                &mut weight_m[factor_index],
                &mut weight_v[factor_index],
                epoch,
            )?;
            adam_update(
                &mut decoder.biases[factor_index],
                &gradient_biases[factor_index],
                &mut bias_m[factor_index],
                &mut bias_v[factor_index],
                epoch,
            )?;
        }
    }
    Ok(WholeDenseTrainingResult {
        model: DenseWholeModel {
            dimension,
            seen_embedding_rows: embeddings,
            seen_meanings,
            unknown_vector,
            decoder,
        },
    })
}

fn seed_for_key(key: CompositionalMeasurementKey, salt: u64) -> u64 {
    let mut state = TRAINING_INITIALIZATION_SEED ^ salt;
    for byte in key.label().bytes() {
        state = state
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(u64::from(byte) + 1);
    }
    state
}

fn random_small_value(state: &mut u64, width: usize) -> f64 {
    *state = next_random(*state);
    let unit = ((*state >> 11) as f64) / ((1_u64 << 53) as f64);
    let scale = 1.0 / (width as f64).sqrt();
    (unit * 2.0 - 1.0) * scale * 0.25
}

fn softmax_loss_and_probabilities(
    probabilities: &mut [f64; 4],
    logits: &[f64],
    target: usize,
) -> Result<f64, CompositionalLanguageEncodingError> {
    let max_logit = logits
        .iter()
        .copied()
        .reduce(f64::max)
        .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if !max_logit.is_finite() {
        return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
    }
    let mut normalizer = 0.0;
    for (index, value) in logits.iter().copied().enumerate() {
        probabilities[index] = (value - max_logit).exp();
        normalizer += probabilities[index];
    }
    if !normalizer.is_finite() || normalizer <= 0.0 {
        return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
    }
    for probability in probabilities.iter_mut().take(logits.len()) {
        *probability /= normalizer;
    }
    let target_probability = probabilities[target];
    if !target_probability.is_finite() || target_probability <= 0.0 {
        return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
    }
    Ok(-target_probability.ln())
}

fn adam_update(
    parameters: &mut [f64],
    gradients: &[f64],
    first_moment: &mut [f64],
    second_moment: &mut [f64],
    epoch: usize,
) -> Result<(), CompositionalLanguageEncodingError> {
    let bias_correction_1 = 1.0 - TRAINING_BETA1.powi(epoch as i32);
    let bias_correction_2 = 1.0 - TRAINING_BETA2.powi(epoch as i32);
    for index in 0..parameters.len() {
        first_moment[index] =
            TRAINING_BETA1 * first_moment[index] + (1.0 - TRAINING_BETA1) * gradients[index];
        second_moment[index] = TRAINING_BETA2 * second_moment[index]
            + (1.0 - TRAINING_BETA2) * gradients[index] * gradients[index];
        let corrected_m = first_moment[index] / bias_correction_1;
        let corrected_v = second_moment[index] / bias_correction_2;
        let update = TRAINING_LEARNING_RATE * corrected_m / (corrected_v.sqrt() + TRAINING_EPSILON);
        parameters[index] -= update;
        if !parameters[index].is_finite() {
            return Err(CompositionalLanguageEncodingError::NonFiniteLoss);
        }
    }
    Ok(())
}

fn scale_slice(values: &mut [f64], factor: f64) {
    for value in values {
        *value *= factor;
    }
}

fn evaluate_accuracy(
    model: &TrainedRepresentationModel,
    examples: &[CompositionalCorpusExample],
) -> Result<CompositionalAccuracyCounts, CompositionalLanguageEncodingError> {
    let mut exact_correct = 0_usize;
    let mut factor_correct = [0_usize; FACTOR_COUNT];
    for example in examples {
        let prediction = predict_example(model, example)?;
        let target = example.factor_values();
        if prediction == target {
            exact_correct += 1;
        }
        for factor_index in 0..FACTOR_COUNT {
            if prediction[factor_index] == target[factor_index] {
                factor_correct[factor_index] += 1;
            }
        }
    }
    Ok(CompositionalAccuracyCounts {
        total_examples: examples.len(),
        exact_correct,
        factor_correct,
    })
}

fn predict_example(
    model: &TrainedRepresentationModel,
    example: &CompositionalCorpusExample,
) -> Result<[usize; FACTOR_COUNT], CompositionalLanguageEncodingError> {
    let latent = match model {
        TrainedRepresentationModel::Fixed {
            key,
            train_features,
            holdout_features,
            ..
        } => {
            let partition = work_entry_for_example(*key)?;
            let (is_train, index) = example_partition_index(example, key.split, &partition)?;
            if is_train {
                train_features
                    .get(index)
                    .cloned()
                    .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?
            } else {
                holdout_features
                    .get(index)
                    .cloned()
                    .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?
            }
        }
        TrainedRepresentationModel::FactoredDense { model, .. } => {
            encode_factored_dense(model, example)
        }
        TrainedRepresentationModel::WholeDense { model, .. } => encode_whole_dense(model, example),
    };
    let decoder = match model {
        TrainedRepresentationModel::Fixed { decoder, .. } => decoder,
        TrainedRepresentationModel::FactoredDense { model, .. } => &model.decoder,
        TrainedRepresentationModel::WholeDense { model, .. } => &model.decoder,
    };
    Ok(predict_latent(decoder, &latent))
}

fn predict_latent(decoder: &TrainedLinearDecoder, latent: &[f64]) -> [usize; FACTOR_COUNT] {
    let mut prediction = [0_usize; FACTOR_COUNT];
    for factor_index in 0..FACTOR_COUNT {
        let classes = decoder.class_counts[factor_index];
        let mut best_class = 0_usize;
        let mut best_value = f64::NEG_INFINITY;
        for class in 0..classes {
            let row_offset = class * decoder.input_dim;
            let mut sum = decoder.biases[factor_index][class];
            for (dimension, value) in latent.iter().copied().enumerate() {
                sum += decoder.weights[factor_index][row_offset + dimension] * value;
            }
            if sum > best_value {
                best_value = sum;
                best_class = class;
            }
        }
        prediction[factor_index] = best_class;
    }
    prediction
}

fn encode_factored_dense(
    model: &DenseFactorModel,
    example: &CompositionalCorpusExample,
) -> Vec<f64> {
    let mut latent = vec![0.0; model.dimension];
    let factors = example.factor_values();
    for (factor_index, value) in factors.into_iter().enumerate() {
        let row_offset = value * model.dimension;
        for lane in 0..model.dimension {
            latent[lane] += model.factor_embeddings[factor_index][row_offset + lane];
        }
    }
    latent
}

fn encode_whole_dense(model: &DenseWholeModel, example: &CompositionalCorpusExample) -> Vec<f64> {
    if let Some(row) = model.seen_meanings[example.meaning_ordinal()] {
        let row_offset = row * model.dimension;
        model.seen_embedding_rows[row_offset..row_offset + model.dimension].to_vec()
    } else {
        model.unknown_vector.clone()
    }
}

fn measurement_feature_digest(
    model: &TrainedRepresentationModel,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
) -> Result<String, CompositionalLanguageEncodingError> {
    let mut bytes = Vec::new();
    for example in train_examples.iter().chain(test_examples) {
        let latent = match model {
            TrainedRepresentationModel::Fixed { key, .. } => {
                build_fixed_feature_vector(example.clone(), key.encoding, key.dimension)?
            }
            TrainedRepresentationModel::FactoredDense { model, .. } => {
                encode_factored_dense(model, example)
            }
            TrainedRepresentationModel::WholeDense { model, .. } => {
                encode_whole_dense(model, example)
            }
        };
        append_f64_slice_bytes(&mut bytes, &latent);
    }
    Ok(sha256_hex(&bytes))
}

fn measurement_output_digest(
    model: &TrainedRepresentationModel,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
) -> Result<String, CompositionalLanguageEncodingError> {
    let mut bytes = Vec::new();
    for example in train_examples.iter().chain(test_examples) {
        let prediction = predict_example(model, example)?;
        for value in prediction {
            bytes.extend_from_slice(&(value as u64).to_le_bytes());
        }
    }
    bytes.extend(model.parameter_digest_bytes());
    Ok(sha256_hex(&bytes))
}

fn evaluate_edit_locality(
    model: &TrainedRepresentationModel,
    corpus: CompositionalCorpusKind,
) -> Result<CompositionalEditLocality, CompositionalLanguageEncodingError> {
    let meaning_count = corpus.meaning_count();
    let mut polarity_total = 0_usize;
    let mut middle_total = 0_usize;
    let mut lexical_total = 0_usize;
    for ordinal in 0..meaning_count {
        let meaning = meaning_for_ordinal(corpus, ordinal)?;
        let base_example = canonical_example_for_meaning(meaning, None);
        let polarity_example = canonical_example_for_meaning(meaning.toggled_polarity(), None);
        let middle_example = canonical_example_for_meaning(meaning.toggled_middle_factor(), None);
        let lexical_example = canonical_example_for_meaning(meaning.lexical_successor(), None);
        let base = encode_for_locality(model, &base_example)?;
        let polarity = encode_for_locality(model, &polarity_example)?;
        let middle = encode_for_locality(model, &middle_example)?;
        let lexical = encode_for_locality(model, &lexical_example)?;
        polarity_total += changed_coordinate_count(&base, &polarity);
        middle_total += changed_coordinate_count(&base, &middle);
        lexical_total += changed_coordinate_count(&base, &lexical);
    }
    Ok(CompositionalEditLocality {
        meaning_count,
        polarity_changed_coordinates_total: polarity_total,
        middle_factor_changed_coordinates_total: middle_total,
        lexical_changed_coordinates_total: lexical_total,
    })
}

fn encode_for_locality(
    model: &TrainedRepresentationModel,
    example: &CompositionalCorpusExample,
) -> Result<Vec<f64>, CompositionalLanguageEncodingError> {
    match model {
        TrainedRepresentationModel::Fixed { key, .. } => {
            build_fixed_feature_vector(example.clone(), key.encoding, key.dimension)
        }
        TrainedRepresentationModel::FactoredDense { model, .. } => {
            Ok(encode_factored_dense(model, example))
        }
        TrainedRepresentationModel::WholeDense { model, .. } => {
            Ok(encode_whole_dense(model, example))
        }
    }
}

fn changed_coordinate_count(left: &[f64], right: &[f64]) -> usize {
    left.iter()
        .zip(right)
        .filter(|(left_value, right_value)| {
            (*left_value - *right_value).abs() > EDIT_CHANGE_EPSILON
        })
        .count()
}

fn canonical_example_for_meaning(
    meaning: CompositionalMeaning,
    template: Option<EventTemplate>,
) -> CompositionalCorpusExample {
    match meaning {
        CompositionalMeaning::Navigation(meaning) => CompositionalCorpusExample {
            corpus: CompositionalCorpusKind::Navigation,
            meaning: CompositionalMeaning::Navigation(meaning),
            template: None,
            example_id: format!("navigation:locality:{:02}", meaning.ordinal()),
            surface: meaning.surface(),
        },
        CompositionalMeaning::Event(meaning) => {
            let chosen = template.unwrap_or(EventTemplate::Active);
            CompositionalCorpusExample {
                corpus: CompositionalCorpusKind::Event,
                meaning: CompositionalMeaning::Event(meaning),
                template: Some(chosen),
                example_id: format!("event:locality:{:03}:{}", meaning.ordinal(), chosen.label()),
                surface: meaning.surface(chosen),
            }
        }
    }
}

fn meaning_for_ordinal(
    corpus: CompositionalCorpusKind,
    ordinal: usize,
) -> Result<CompositionalMeaning, CompositionalLanguageEncodingError> {
    match corpus {
        CompositionalCorpusKind::Navigation => Ok(CompositionalMeaning::Navigation(
            NavigationMeaning::from_ordinal(ordinal)?,
        )),
        CompositionalCorpusKind::Event => Ok(CompositionalMeaning::Event(
            EventMeaning::from_ordinal(ordinal)?,
        )),
    }
}

fn evaluate_alignment_bits(
    model: &TrainedRepresentationModel,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
) -> Result<u64, CompositionalLanguageEncodingError> {
    let examples = train_examples
        .iter()
        .chain(test_examples)
        .cloned()
        .collect::<Vec<_>>();
    let encoded = examples
        .iter()
        .map(|example| encode_for_locality(model, example))
        .collect::<Result<Vec<_>, _>>()?;
    if encoded.is_empty() {
        return Ok(0.0_f64.to_bits());
    }
    let dimension = encoded[0].len();
    let corpus = examples[0].corpus;
    let cardinalities = corpus.factor_cardinalities();
    let mut alignment = 0.0;
    for lane in 0..dimension {
        let values = encoded
            .iter()
            .map(|vector| vector[lane])
            .collect::<Vec<_>>();
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let total_variance = values
            .iter()
            .map(|value| {
                let centered = *value - mean;
                centered * centered
            })
            .sum::<f64>()
            / values.len() as f64;
        if total_variance <= ALIGNMENT_EPSILON {
            continue;
        }
        let mut best_factor = 0.0_f64;
        for factor_index in 0..FACTOR_COUNT {
            let mut between_group = 0.0;
            for value in 0..cardinalities[factor_index] {
                let group = examples
                    .iter()
                    .zip(&values)
                    .filter_map(|(example, coordinate)| {
                        (example.factor_values()[factor_index] == value).then_some(*coordinate)
                    })
                    .collect::<Vec<_>>();
                let group_mean = group.iter().sum::<f64>() / group.len() as f64;
                let weight = group.len() as f64 / values.len() as f64;
                between_group += weight * (group_mean - mean).powi(2);
            }
            best_factor = best_factor.max((between_group / total_variance).min(1.0));
        }
        alignment += best_factor;
    }
    Ok((alignment / dimension as f64).to_bits())
}

fn calibrate_measurement_iterations(
    model: &TrainedRepresentationModel,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
    stage: Stage,
    target_sample_ns: u64,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let examples = train_examples
        .iter()
        .chain(test_examples)
        .cloned()
        .collect::<Vec<_>>();
    let _warmup = run_timed_stage(model, &examples, stage, 1)?;
    calibrate_latency_iterations(model, &examples, stage, target_sample_ns)
}

fn measure_latency_with_iterations(
    model: &TrainedRepresentationModel,
    train_examples: &[CompositionalCorpusExample],
    test_examples: &[CompositionalCorpusExample],
    mode: CompositionalLanguageEncodingMode,
    stage: Stage,
    iterations: usize,
) -> Result<CompositionalDistributionSummaryU64, CompositionalLanguageEncodingError> {
    let examples = train_examples
        .iter()
        .chain(test_examples)
        .cloned()
        .collect::<Vec<_>>();
    let mut samples = Vec::with_capacity(mode.sample_count());
    for _ in 0..mode.sample_count() {
        let sample = run_timed_stage(model, &examples, stage, iterations)?;
        let units = iterations.checked_mul(examples.len()).ok_or(
            CompositionalLanguageEncodingError::ArithmeticOverflow("timing units"),
        )?;
        samples.push(normalize_ns_per_unit(sample.total_latency_ns, units)?);
    }
    summarize_u64(&samples)
}

struct TimedStageSample {
    total_latency_ns: u64,
}

fn run_timed_stage(
    model: &TrainedRepresentationModel,
    examples: &[CompositionalCorpusExample],
    stage: Stage,
    iterations: usize,
) -> Result<TimedStageSample, CompositionalLanguageEncodingError> {
    let mut total_latency = 0_u128;
    let mut observable = 0_u64;
    let cached = if matches!(stage, Stage::Decode) {
        Some(
            examples
                .iter()
                .map(|example| encode_for_locality(model, example))
                .collect::<Result<Vec<_>, _>>()?,
        )
    } else {
        None
    };
    for _ in 0..iterations {
        let started = Instant::now();
        match stage {
            Stage::Encode => {
                for example in examples {
                    let encoded = encode_for_locality(model, example)?;
                    observable = observable.wrapping_add(encoded.len() as u64);
                    if let Some(first) = encoded.first() {
                        observable = observable.wrapping_add(first.to_bits());
                    }
                }
            }
            Stage::Decode => {
                let latents = cached
                    .as_ref()
                    .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
                let decoder = match model {
                    TrainedRepresentationModel::Fixed { decoder, .. } => decoder,
                    TrainedRepresentationModel::FactoredDense { model, .. } => &model.decoder,
                    TrainedRepresentationModel::WholeDense { model, .. } => &model.decoder,
                };
                for latent in latents {
                    let prediction = predict_latent(decoder, latent);
                    for value in prediction {
                        observable = observable.wrapping_add(value as u64);
                    }
                }
            }
        }
        total_latency += started.elapsed().as_nanos();
    }
    black_box(observable);
    Ok(TimedStageSample {
        total_latency_ns: duration_ns(total_latency)?,
    })
}

fn calibrate_latency_iterations(
    model: &TrainedRepresentationModel,
    examples: &[CompositionalCorpusExample],
    stage: Stage,
    target_sample_ns: u64,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let calibration_target_ns = calibration_target_ns(target_sample_ns)?;
    let mut iterations = 1_usize;
    loop {
        let sample = run_timed_stage(model, examples, stage, iterations)?;
        if sample.total_latency_ns >= calibration_target_ns {
            return Ok(iterations);
        }
        iterations = next_calibration_iterations(
            sample.total_latency_ns,
            calibration_target_ns,
            iterations,
        )?;
    }
}

fn compute_language_decision(
    corpora: &[CompositionalCorpusRecord],
    splits: &[CompositionalSplitRecord],
    measurements: &[CompositionalEncodingMeasurement],
    aliases: &[CompositionalEncodingAliasRecord],
    learned_stable: bool,
) -> Result<CompositionalLanguageDecision, CompositionalLanguageEncodingError> {
    let corpus_map = corpora
        .iter()
        .map(|record| (record.corpus, record.clone()))
        .collect::<BTreeMap<_, _>>();
    let split_map = splits
        .iter()
        .map(|record| ((record.corpus, record.split), record.clone()))
        .collect::<BTreeMap<_, _>>();
    let measurement_map = measurements
        .iter()
        .map(|measurement| (measurement.key, measurement.clone()))
        .collect::<BTreeMap<_, _>>();
    let alias_map = aliases
        .iter()
        .map(|alias| ((alias.corpus, alias.split, alias.alias), alias.clone()))
        .collect::<BTreeMap<_, _>>();
    let exact_target_custody = validate_target_custody(&corpus_map, &split_map)?;
    let aliases_consistent = validate_alias_identity(&measurement_map, &alias_map)?;
    let mut per_corpus = Vec::new();
    for corpus in CompositionalCorpusKind::ALL {
        let product_roundtrip = validate_product_roundtrip(corpus)?;
        let systematic_splits = CompositionalSplitKind::for_corpus(corpus)
            .iter()
            .copied()
            .filter(|split| split.is_systematic())
            .collect::<Vec<_>>();
        let mut accuracy_no_worse = true;
        let mut accuracy_strict = false;
        let mut tied_factored = true;
        let mut locality_no_worse = true;
        let mut locality_strict = false;
        for split in systematic_splits {
            let product = measurement_map
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::ProductState,
                    dimension: None,
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            let factored_one_hot = measurement_map
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::FactoredOneHot,
                    dimension: None,
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            let whole_one_hot = measurement_map
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::WholeOneHot,
                    dimension: None,
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            let factored_dense = measurement_map
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::FactoredDense,
                    dimension: Some(DECISION_DENSE_DIMENSION),
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            let whole_dense = measurement_map
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::WholeDense,
                    dimension: Some(DECISION_DENSE_DIMENSION),
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            accuracy_no_worse &= product.holdout_accuracy.exact_correct
                >= whole_one_hot.holdout_accuracy.exact_correct
                && product.holdout_accuracy.exact_correct
                    >= whole_dense.holdout_accuracy.exact_correct;
            accuracy_strict |= product.holdout_accuracy.exact_correct
                > whole_one_hot.holdout_accuracy.exact_correct
                && product.holdout_accuracy.exact_correct
                    > whole_dense.holdout_accuracy.exact_correct;
            tied_factored &= product.holdout_accuracy.exact_correct
                == factored_one_hot.holdout_accuracy.exact_correct
                && product.holdout_accuracy.exact_correct
                    == factored_dense.holdout_accuracy.exact_correct;
            locality_no_worse &= edit_locality_no_worse(product, whole_one_hot)
                && edit_locality_no_worse(product, whole_dense);
            locality_strict |= edit_locality_strict(product, whole_one_hot)
                && edit_locality_strict(product, whole_dense);
        }
        let systematic_accuracy_strict_win = accuracy_no_worse && accuracy_strict;
        let edit_locality_strict_win = locality_no_worse && locality_strict;
        let beats_whole_symbol =
            product_roundtrip && (systematic_accuracy_strict_win || edit_locality_strict_win);
        per_corpus.push(CompositionalCorpusDecision {
            corpus,
            exact_reconstruction_preserved: product_roundtrip,
            systematic_accuracy_strict_win,
            edit_locality_strict_win,
            beats_whole_symbol,
            ties_strong_factored_accuracy: tied_factored,
        });
    }
    let both_corpora_present = per_corpus.len() == CompositionalCorpusKind::ALL.len();
    let factorization_useful = both_corpora_present
        && per_corpus
            .iter()
            .all(|decision| decision.beats_whole_symbol && decision.exact_reconstruction_preserved);
    let semantic_only = factorization_useful
        && per_corpus
            .iter()
            .all(|decision| decision.ties_strong_factored_accuracy);
    let squarebit_specific = false;
    let hold_reason = if !exact_target_custody {
        Some("exact corpus or split custody failed".to_owned())
    } else if !aliases_consistent {
        Some("product and packed alias records diverged".to_owned())
    } else if !learned_stable {
        Some("learned controls were unstable".to_owned())
    } else if !both_corpora_present {
        Some("both corpora are required".to_owned())
    } else {
        None
    };
    let classification = derive_language_classification(
        exact_target_custody,
        aliases_consistent,
        learned_stable,
        both_corpora_present,
        factorization_useful,
        squarebit_specific,
        semantic_only,
    );
    Ok(CompositionalLanguageDecision {
        both_corpora_present,
        exact_target_custody,
        aliases_consistent,
        learned_stable,
        factorization_useful,
        squarebit_specific,
        semantic_only,
        classification,
        hold_reason,
        per_corpus,
    })
}

pub fn derive_language_classification(
    exact_target_custody: bool,
    aliases_consistent: bool,
    learned_stable: bool,
    both_corpora_present: bool,
    factorization_useful: bool,
    squarebit_specific: bool,
    semantic_only: bool,
) -> CompositionalLanguageClassification {
    if !exact_target_custody || !aliases_consistent || !learned_stable || !both_corpora_present {
        CompositionalLanguageClassification::Held
    } else if squarebit_specific {
        CompositionalLanguageClassification::SquarebitSpecific
    } else if semantic_only {
        CompositionalLanguageClassification::SemanticOnly
    } else if factorization_useful {
        CompositionalLanguageClassification::FactorizationUseful
    } else {
        CompositionalLanguageClassification::Null
    }
}

fn infer_learned_stability(
    measurements: &BTreeMap<CompositionalMeasurementKey, CompositionalEncodingMeasurement>,
) -> bool {
    measurements
        .iter()
        .filter(|(key, _)| {
            matches!(
                key.encoding,
                CompositionalEncodingKind::FactoredDense | CompositionalEncodingKind::WholeDense
            )
        })
        .all(|(_, measurement)| measurement.coordinate_factor_alignment().is_finite())
}

fn validate_target_custody(
    corpora: &BTreeMap<CompositionalCorpusKind, CompositionalCorpusRecord>,
    splits: &BTreeMap<(CompositionalCorpusKind, CompositionalSplitKind), CompositionalSplitRecord>,
) -> Result<bool, CompositionalLanguageEncodingError> {
    for corpus in CompositionalCorpusKind::ALL {
        let rebuilt = build_corpus_record(corpus)?;
        if corpora.get(&corpus) != Some(&rebuilt) {
            return Ok(false);
        }
        for split in CompositionalSplitKind::for_corpus(corpus) {
            let rebuilt_split = build_split_entry(corpus, *split)?.record;
            if splits.get(&(corpus, *split)) != Some(&rebuilt_split) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn validate_alias_identity(
    measurements: &BTreeMap<CompositionalMeasurementKey, CompositionalEncodingMeasurement>,
    aliases: &BTreeMap<
        (
            CompositionalCorpusKind,
            CompositionalSplitKind,
            CompositionalEncodingKind,
        ),
        CompositionalEncodingAliasRecord,
    >,
) -> Result<bool, CompositionalLanguageEncodingError> {
    let expected_alias_count = CompositionalCorpusKind::ALL
        .into_iter()
        .map(|corpus| CompositionalSplitKind::for_corpus(corpus).len())
        .sum::<usize>();
    if aliases.len() != expected_alias_count {
        return Ok(false);
    }
    for corpus in CompositionalCorpusKind::ALL {
        for split in CompositionalSplitKind::for_corpus(corpus) {
            let alias = aliases
                .get(&(corpus, *split, CompositionalEncodingKind::PackedFeatures))
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            if alias.target != CompositionalEncodingKind::ProductState {
                return Ok(false);
            }
            let target = measurements
                .get(&CompositionalMeasurementKey {
                    corpus,
                    split: *split,
                    encoding: alias.target,
                    dimension: None,
                })
                .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?;
            if alias.feature_digest != target.feature_digest
                || alias.output_digest != target.output_digest
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn validate_product_roundtrip(
    corpus: CompositionalCorpusKind,
) -> Result<bool, CompositionalLanguageEncodingError> {
    for ordinal in 0..corpus.meaning_count() {
        match meaning_for_ordinal(corpus, ordinal)? {
            CompositionalMeaning::Navigation(meaning) => {
                if NavigationMeaning::from_product_state(meaning.product_state()?)? != meaning
                    || NavigationMeaning::from_packed_features(meaning.packed_features())?
                        != meaning
                {
                    return Ok(false);
                }
            }
            CompositionalMeaning::Event(meaning) => {
                if EventMeaning::from_product_state(meaning.product_state()?)? != meaning
                    || EventMeaning::from_packed_features(meaning.packed_features())? != meaning
                {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

fn edit_locality_no_worse(
    left: &CompositionalEncodingMeasurement,
    right: &CompositionalEncodingMeasurement,
) -> bool {
    left.edit_locality.polarity_changed_coordinates_total
        <= right.edit_locality.polarity_changed_coordinates_total
        && left.edit_locality.middle_factor_changed_coordinates_total
            <= right.edit_locality.middle_factor_changed_coordinates_total
        && left.edit_locality.lexical_changed_coordinates_total
            <= right.edit_locality.lexical_changed_coordinates_total
}

fn edit_locality_strict(
    left: &CompositionalEncodingMeasurement,
    right: &CompositionalEncodingMeasurement,
) -> bool {
    left.edit_locality.polarity_changed_coordinates_total
        < right.edit_locality.polarity_changed_coordinates_total
        || left.edit_locality.middle_factor_changed_coordinates_total
            < right.edit_locality.middle_factor_changed_coordinates_total
        || left.edit_locality.lexical_changed_coordinates_total
            < right.edit_locality.lexical_changed_coordinates_total
}

pub fn compositional_latency_noise_fraction(
    left: &CompositionalDistributionSummaryU64,
    right: &CompositionalDistributionSummaryU64,
) -> Result<f64, CompositionalLanguageEncodingError> {
    if left.median == 0 || right.median == 0 {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "zero latency medians reject the report".to_owned(),
        ));
    }
    Ok((left.mad as f64 / left.median as f64 + right.mad as f64 / right.median as f64).max(0.01))
}

fn summarize_u64(
    values: &[u64],
) -> Result<CompositionalDistributionSummaryU64, CompositionalLanguageEncodingError> {
    if values.is_empty() {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejected);
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let median = percentile_u64(&sorted, 50)?;
    let mut deviations = sorted
        .iter()
        .map(|value| value.abs_diff(median))
        .collect::<Vec<_>>();
    deviations.sort_unstable();
    Ok(CompositionalDistributionSummaryU64 {
        sample_count: sorted.len(),
        median,
        p5: percentile_u64(&sorted, 5)?,
        p95: percentile_u64(&sorted, 95)?,
        minimum: *sorted
            .first()
            .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)?,
        mad: percentile_u64(&deviations, 50)?,
    })
}

fn percentile_u64(
    sorted: &[u64],
    percentile: usize,
) -> Result<u64, CompositionalLanguageEncodingError> {
    let index = nearest_rank_index(sorted.len(), percentile)?;
    sorted
        .get(index)
        .copied()
        .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)
}

fn nearest_rank_index(
    length: usize,
    percentile: usize,
) -> Result<usize, CompositionalLanguageEncodingError> {
    if length == 0 || percentile == 0 || percentile > 100 {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejected);
    }
    percentile
        .checked_mul(length)
        .and_then(|value| value.checked_add(99))
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "percentile rank",
        ))?
        .checked_div(100)
        .and_then(|rank| rank.checked_sub(1))
        .ok_or(CompositionalLanguageEncodingError::BenchmarkRejected)
}

fn normalize_ns_per_unit(
    total_ns: u64,
    units: usize,
) -> Result<u64, CompositionalLanguageEncodingError> {
    let units = u128::try_from(units)
        .map_err(|_| CompositionalLanguageEncodingError::ArithmeticOverflow("units to u128"))?;
    if units == 0 {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejected);
    }
    duration_ns((u128::from(total_ns) + units / 2) / units)
}

fn next_calibration_iterations(
    total_ns: u64,
    target_sample_ns: u64,
    iterations: usize,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let growth = if total_ns == 0 {
        2_u64
    } else {
        u64::max(2, target_sample_ns.div_ceil(total_ns))
    };
    iterations
        .checked_mul(usize::try_from(growth).map_err(|_| {
            CompositionalLanguageEncodingError::ArithmeticOverflow("growth to usize")
        })?)
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "iterations per sample",
        ))
}

fn calibration_target_ns(target_sample_ns: u64) -> Result<u64, CompositionalLanguageEncodingError> {
    target_sample_ns
        .checked_mul(CALIBRATION_HEADROOM_NUMERATOR)
        .and_then(|value| value.checked_div(CALIBRATION_HEADROOM_DENOMINATOR))
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "calibration target",
        ))
}

fn write_summary_u64(
    output: &mut String,
    label: &str,
    summary: &CompositionalDistributionSummaryU64,
) -> Result<(), CompositionalLanguageEncodingError> {
    writeln!(output, "{label}_median={}", summary.median)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "{label}_p5={}", summary.p5)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "{label}_p95={}", summary.p95)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "{label}_minimum={}", summary.minimum)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "{label}_mad={}", summary.mad)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    Ok(())
}

fn write_accuracy_counts(
    output: &mut String,
    label: &str,
    accuracy: &CompositionalAccuracyCounts,
) -> Result<(), CompositionalLanguageEncodingError> {
    writeln!(output, "{label}_total_examples={}", accuracy.total_examples)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(output, "{label}_exact_correct={}", accuracy.exact_correct)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    writeln!(
        output,
        "{label}_factor_correct={}",
        join_usize_list(&accuracy.factor_correct)
    )
    .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    Ok(())
}

fn join_usize_list(values: &[usize]) -> String {
    values
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_usize_list(value: &str) -> Result<Vec<usize>, CompositionalLanguageEncodingError> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(',')
        .map(|part| {
            part.parse::<usize>().map_err(|_| {
                CompositionalLanguageEncodingError::InvalidSerializedReportField {
                    field: "usize-list",
                    value: value.to_owned(),
                }
            })
        })
        .collect()
}

fn average_count(total: usize, count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        total as f64 / count as f64
    }
}

fn work_entry_for_example(
    key: CompositionalMeasurementKey,
) -> Result<CorpusWorkMatrixEntry, CompositionalLanguageEncodingError> {
    build_split_entry(key.corpus, key.split)
}

fn example_partition_index(
    example: &CompositionalCorpusExample,
    _split: CompositionalSplitKind,
    entry: &CorpusWorkMatrixEntry,
) -> Result<(bool, usize), CompositionalLanguageEncodingError> {
    if let Some(index) = entry
        .train_examples
        .iter()
        .position(|candidate| candidate.example_id == example.example_id)
    {
        return Ok((true, index));
    }
    if let Some(index) = entry
        .test_examples
        .iter()
        .position(|candidate| candidate.example_id == example.example_id)
    {
        return Ok((false, index));
    }
    Err(CompositionalLanguageEncodingError::BenchmarkRejected)
}

fn gather_host_environment(
) -> Result<CompositionalHostEnvironment, CompositionalLanguageEncodingError> {
    if std::env::consts::ARCH != "x86_64"
        || std::env::consts::OS != "windows"
        || std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_else(|_| "msvc".to_owned()) != "msvc"
    {
        return Err(CompositionalLanguageEncodingError::UnsupportedHostTarget);
    }
    let available_parallelism = std::thread::available_parallelism()
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?
        .get();
    let logical_processor_count = core_affinity::get_core_ids()
        .map_or(available_parallelism, |ids| {
            ids.len().max(available_parallelism)
        });
    Ok(CompositionalHostEnvironment {
        target_triple: "x86_64-pc-windows-msvc".to_owned(),
        target_arch: "x86_64".to_owned(),
        target_os: "windows".to_owned(),
        target_env: "msvc".to_owned(),
        rustc_version: command_output_text("rustc", &["-Vv"])
            .unwrap_or_else(|_| "unavailable".to_owned()),
        processor_identifier: std::env::var("PROCESSOR_IDENTIFIER")
            .unwrap_or_else(|_| "unknown".to_owned()),
        available_parallelism,
        logical_processor_count,
        power_policy: command_output_text("powercfg", &["/GETACTIVESCHEME"])
            .unwrap_or_else(|_| "unavailable".to_owned()),
        release_profile: !cfg!(debug_assertions),
        thread_affinity_pinned: false,
        pinned_logical_core: None,
    })
}

fn pin_benchmark_thread(host: &mut CompositionalHostEnvironment) {
    if let Some(core) = core_affinity::get_core_ids().and_then(|ids| ids.into_iter().next()) {
        if core_affinity::set_for_current(core) {
            host.thread_affinity_pinned = true;
            host.pinned_logical_core = Some(core.id);
        }
    }
}

fn cargo_lock_sha256(repo_root: &Path) -> Result<String, CompositionalLanguageEncodingError> {
    let bytes = fs::read(repo_root.join("Cargo.lock"))
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    Ok(sha256_hex(&bytes))
}

fn current_executable_sha256() -> Result<String, CompositionalLanguageEncodingError> {
    let path = std::env::current_exe()
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    let bytes =
        fs::read(path).map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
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
    push_build_configuration_env(&mut lines, "PROFILE", option_env!("PROFILE"));
    push_build_configuration_env(&mut lines, "DEBUG", option_env!("DEBUG"));
    push_build_configuration_env(&mut lines, "OPT_LEVEL", option_env!("OPT_LEVEL"));
    push_build_configuration_env(&mut lines, "RUSTFLAGS", option_env!("RUSTFLAGS"));
    push_build_configuration_env(
        &mut lines,
        "CARGO_ENCODED_RUSTFLAGS",
        option_env!("CARGO_ENCODED_RUSTFLAGS"),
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

fn source_build_identity(repo_root: &Path) -> Result<String, CompositionalLanguageEncodingError> {
    let mut files = vec![repo_root.join("Cargo.toml")];
    collect_source_identity_files(&repo_root.join("src"), &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for file in files {
        let relative = file
            .strip_prefix(repo_root)
            .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        hasher.update(relative.to_string_lossy().replace('/', "\\").as_bytes());
        hasher.update([0_u8]);
        hasher.update(
            fs::read(file).map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?,
        );
        hasher.update([0_u8]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn collect_source_identity_files(
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), CompositionalLanguageEncodingError> {
    for entry in fs::read_dir(directory)
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?
    {
        let entry = entry.map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
        let path = entry.path();
        if path.is_dir() {
            collect_source_identity_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn shuffle_measurement_work_items(items: &mut [CompositionalMeasurementKey], mut state: u64) {
    for index in (1..items.len()).rev() {
        state = next_random(state);
        let swap = usize::try_from(state % u64::try_from(index + 1).unwrap_or(1)).unwrap_or(0);
        items.swap(index, swap);
    }
}

fn next_random(mut state: u64) -> u64 {
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    state.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

fn encode_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace(']', "\\]")
}

fn decode_value(value: &str) -> Result<String, CompositionalLanguageEncodingError> {
    let mut decoded = String::new();
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            match character {
                '\\' => decoded.push('\\'),
                'n' => decoded.push('\n'),
                'r' => decoded.push('\r'),
                ']' => decoded.push(']'),
                _ => {
                    return Err(
                        CompositionalLanguageEncodingError::InvalidSerializedReportField {
                            field: "encoded_value",
                            value: value.to_owned(),
                        },
                    )
                }
            }
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            decoded.push(character);
        }
    }
    if escaped {
        return Err(
            CompositionalLanguageEncodingError::InvalidSerializedReportField {
                field: "encoded_value",
                value: value.to_owned(),
            },
        );
    }
    Ok(decoded)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn validate_sha256_text(text: &str, field: &str) -> Result<(), CompositionalLanguageEncodingError> {
    if text.len() != 64 || text.chars().any(|character| !character.is_ascii_hexdigit()) {
        Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            format!("{field} must be a 64-character hexadecimal digest"),
        ))
    } else {
        Ok(())
    }
}

fn command_output_text(
    program: &str,
    args: &[&str],
) -> Result<String, CompositionalLanguageEncodingError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|_| CompositionalLanguageEncodingError::BenchmarkRejected)?;
    if !output.status.success() {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejected);
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn duration_ns(nanos: u128) -> Result<u64, CompositionalLanguageEncodingError> {
    u64::try_from(nanos)
        .map_err(|_| CompositionalLanguageEncodingError::ArithmeticOverflow("timing to u64"))
}

#[derive(Clone)]
struct ReportReproductionSummary {
    tool_version: String,
    source_build_identity: String,
    executable_sha256: String,
    build_configuration: String,
    cargo_lock_sha256: String,
    mode: CompositionalLanguageEncodingMode,
    benchmark_identity: String,
    randomized_order_seed: u64,
    benchmark_threads: usize,
    warmup_passes: usize,
    required_sample_ns: u64,
    host: CompositionalHostEnvironment,
    hyperparameters: CompositionalLearningHyperparameters,
    corpora: BTreeMap<CompositionalCorpusKind, CompositionalCorpusRecord>,
    splits: BTreeMap<(CompositionalCorpusKind, CompositionalSplitKind), CompositionalSplitRecord>,
    measurements: BTreeMap<CompositionalMeasurementKey, CompositionalEncodingMeasurement>,
    aliases: BTreeMap<
        (
            CompositionalCorpusKind,
            CompositionalSplitKind,
            CompositionalEncodingKind,
        ),
        CompositionalEncodingAliasRecord,
    >,
    decision: CompositionalLanguageDecision,
}

fn build_report_reproduction_summary(
    report: &CompositionalLanguageEncodingReport,
) -> Result<ReportReproductionSummary, CompositionalLanguageEncodingError> {
    let corpora = report
        .corpora
        .iter()
        .map(|record| (record.corpus, record.clone()))
        .collect::<BTreeMap<_, _>>();
    let splits = report
        .splits
        .iter()
        .map(|record| ((record.corpus, record.split), record.clone()))
        .collect::<BTreeMap<_, _>>();
    let measurements = report
        .measurements
        .iter()
        .map(|measurement| (measurement.key, measurement.clone()))
        .collect::<BTreeMap<_, _>>();
    let aliases = report
        .aliases
        .iter()
        .map(|alias| ((alias.corpus, alias.split, alias.alias), alias.clone()))
        .collect::<BTreeMap<_, _>>();
    if !validate_target_custody(&corpora, &splits)? {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized corpus or split custody did not match the frozen generator".to_owned(),
        ));
    }
    validate_measurement_map(report.mode, report.required_sample_ns, &measurements)?;
    if !validate_alias_identity(&measurements, &aliases)? {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized alias sections did not match the product measurement".to_owned(),
        ));
    }
    let learned_stable = infer_learned_stability(&measurements);
    let recomputed_decision = compute_language_decision(
        &report.corpora,
        &report.splits,
        &report.measurements,
        &report.aliases,
        learned_stable,
    )?;
    if recomputed_decision != report.decision {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized decision summary did not match recomputed classification".to_owned(),
        ));
    }
    Ok(ReportReproductionSummary {
        tool_version: report.tool_version.to_owned(),
        source_build_identity: report.source_build_identity.clone(),
        executable_sha256: report.executable_sha256.clone(),
        build_configuration: report.build_configuration.clone(),
        cargo_lock_sha256: report.cargo_lock_sha256.clone(),
        mode: report.mode,
        benchmark_identity: report.benchmark_identity.clone(),
        randomized_order_seed: report.randomized_order_seed,
        benchmark_threads: report.benchmark_threads,
        warmup_passes: report.warmup_passes,
        required_sample_ns: report.required_sample_ns,
        host: report.host.clone(),
        hyperparameters: report.hyperparameters.clone(),
        corpora,
        splits,
        measurements,
        aliases,
        decision: recomputed_decision,
    })
}

fn parse_report_reproduction_summary(
    text: &str,
) -> Result<ReportReproductionSummary, CompositionalLanguageEncodingError> {
    #[derive(Clone)]
    enum ActiveSection {
        Root,
        Corpus(String),
        Split(String),
        Measurement(String),
        Alias(String),
        Decision(String),
    }

    let mut root = BTreeMap::<String, String>::new();
    let mut corpus_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut split_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut measurement_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut alias_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut decision_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut active = ActiveSection::Root;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            let header = line
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?;
            let (kind, label) = header
                .split_once('=')
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?;
            let decoded = decode_value(label)?;
            active = match kind {
                "corpus" => ActiveSection::Corpus(decoded),
                "split" => ActiveSection::Split(decoded),
                "measurement" => ActiveSection::Measurement(decoded),
                "alias" => ActiveSection::Alias(decoded),
                "decision" => ActiveSection::Decision(decoded),
                _ => {
                    return Err(
                        CompositionalLanguageEncodingError::InvalidSerializedReportField {
                            field: "section",
                            value: header.to_owned(),
                        },
                    )
                }
            };
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?;
        let decoded = decode_value(value)?;
        match &active {
            ActiveSection::Root => {
                root.insert(key.to_owned(), decoded);
            }
            ActiveSection::Corpus(label) => {
                corpus_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Split(label) => {
                split_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Measurement(label) => {
                measurement_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Alias(label) => {
                alias_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Decision(label) => {
                decision_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
        }
    }

    let schema = required_field(&root, "schema")?;
    if schema != COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION {
        return Err(
            CompositionalLanguageEncodingError::InvalidSerializedReportField {
                field: "schema",
                value: schema.clone(),
            },
        );
    }
    let tool_version = required_field(&root, "tool_version")?.clone();
    let source_build_identity = parse_report_sha256(&root, "source_build_identity")?;
    let executable_sha256 = parse_report_sha256(&root, "executable_sha256")?;
    let build_configuration = required_field(&root, "build_configuration")?.clone();
    let cargo_lock_sha256 = parse_report_sha256(&root, "cargo_lock_sha256")?;
    let mode = CompositionalLanguageEncodingMode::from_label(required_field(&root, "mode")?)?;
    let benchmark_identity = parse_report_sha256(&root, "benchmark_identity")?;
    let randomized_order_seed = parse_report_u64_hex(&root, "randomized_order_seed")?;
    let benchmark_threads = parse_report_usize(&root, "benchmark_threads")?;
    let warmup_passes = parse_report_usize(&root, "warmup_passes")?;
    let required_sample_ns = parse_report_u64(&root, "required_sample_ns")?;
    let host = CompositionalHostEnvironment {
        target_triple: required_field(&root, "target_triple")?.clone(),
        target_arch: required_field(&root, "target_arch")?.clone(),
        target_os: required_field(&root, "target_os")?.clone(),
        target_env: required_field(&root, "target_env")?.clone(),
        rustc_version: required_field(&root, "rustc_version")?.clone(),
        processor_identifier: required_field(&root, "processor_identifier")?.clone(),
        available_parallelism: parse_report_usize(&root, "available_parallelism")?,
        logical_processor_count: parse_report_usize(&root, "logical_processor_count")?,
        power_policy: required_field(&root, "power_policy")?.clone(),
        release_profile: parse_report_bool(&root, "release_profile")?,
        thread_affinity_pinned: parse_report_bool(&root, "thread_affinity_pinned")?,
        pinned_logical_core: optional_report_usize(&root, "pinned_logical_core")?,
    };
    let hyperparameters = CompositionalLearningHyperparameters {
        dimensions: parse_usize_list(required_field(&root, "learned_dimensions")?)?,
        decision_dimension: parse_report_usize(&root, "decision_dense_dimension")?,
        epochs: parse_report_usize(&root, "training_epochs")?,
        initialization_seed: parse_report_u64_hex(&root, "training_initialization_seed")?,
        learning_rate_text: required_field(&root, "training_learning_rate")?.clone(),
        beta1_text: required_field(&root, "training_beta1")?.clone(),
        beta2_text: required_field(&root, "training_beta2")?.clone(),
        epsilon_text: required_field(&root, "training_epsilon")?.clone(),
    };

    let mut corpora = BTreeMap::new();
    for corpus in CompositionalCorpusKind::ALL {
        let section = corpus_sections
            .get(corpus.label())
            .ok_or(CompositionalLanguageEncodingError::MissingSerializedReportField("corpus"))?;
        let record = CompositionalCorpusRecord {
            corpus,
            meaning_count: parse_report_usize(section, "meaning_count")?,
            example_count: parse_report_usize(section, "example_count")?,
            template_count: parse_report_usize(section, "template_count")?,
            meaning_digest: parse_report_sha256(section, "meaning_digest")?,
            surface_digest: parse_report_sha256(section, "surface_digest")?,
        };
        corpora.insert(corpus, record);
    }
    let mut splits = BTreeMap::new();
    for corpus in CompositionalCorpusKind::ALL {
        for split in CompositionalSplitKind::for_corpus(corpus) {
            let label = format!("{}|{}", corpus.label(), split.label());
            let section = split_sections
                .get(&label)
                .ok_or(CompositionalLanguageEncodingError::MissingSerializedReportField("split"))?;
            let record = CompositionalSplitRecord {
                corpus,
                split: *split,
                train_meaning_count: parse_report_usize(section, "train_meaning_count")?,
                test_meaning_count: parse_report_usize(section, "test_meaning_count")?,
                train_example_count: parse_report_usize(section, "train_example_count")?,
                test_example_count: parse_report_usize(section, "test_example_count")?,
                train_digest: parse_report_sha256(section, "train_digest")?,
                test_digest: parse_report_sha256(section, "test_digest")?,
                all_atoms_in_train: parse_report_bool(section, "all_atoms_in_train")?,
                pairwise_coverage_in_train: parse_report_bool(
                    section,
                    "pairwise_coverage_in_train",
                )?,
                holdout_meanings_unseen: parse_report_bool(section, "holdout_meanings_unseen")?,
                semantic_first_membership: parse_report_bool(section, "semantic_first_membership")?,
            };
            splits.insert((corpus, *split), record);
        }
    }
    if !validate_target_custody(&corpora, &splits)? {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized corpus or split custody did not match the frozen generator".to_owned(),
        ));
    }

    let mut measurements = BTreeMap::new();
    for (label, section) in &measurement_sections {
        let key = CompositionalMeasurementKey::from_label(label)?;
        let measurement = build_measurement_from_section(key, section)?;
        measurements.insert(key, measurement);
    }
    validate_measurement_map(mode, required_sample_ns, &measurements)?;
    let mut aliases = BTreeMap::new();
    for (label, section) in &alias_sections {
        let mut parts = label.split('|');
        let corpus = CompositionalCorpusKind::from_label(
            parts
                .next()
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?,
        )?;
        let split = CompositionalSplitKind::from_label(
            parts
                .next()
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?,
        )?;
        let alias = CompositionalEncodingKind::from_label(
            parts
                .next()
                .ok_or(CompositionalLanguageEncodingError::MalformedSerializedReport)?,
        )?;
        if parts.next().is_some() {
            return Err(CompositionalLanguageEncodingError::MalformedSerializedReport);
        }
        let record = CompositionalEncodingAliasRecord {
            corpus,
            split,
            alias,
            target: CompositionalEncodingKind::from_label(required_field(section, "target")?)?,
            feature_digest: parse_report_sha256(section, "feature_digest")?,
            output_digest: parse_report_sha256(section, "output_digest")?,
        };
        aliases.insert((corpus, split, alias), record);
    }
    if !validate_alias_identity(&measurements, &aliases)? {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized alias sections did not match the product measurement".to_owned(),
        ));
    }
    let parsed_decision = build_decision_summary(&decision_sections)?;
    let learned_stable = infer_learned_stability(&measurements);
    let decision = compute_language_decision(
        &corpora.values().cloned().collect::<Vec<_>>(),
        &splits.values().cloned().collect::<Vec<_>>(),
        &measurements.values().cloned().collect::<Vec<_>>(),
        &aliases.values().cloned().collect::<Vec<_>>(),
        learned_stable,
    )?;
    if decision != parsed_decision {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "serialized decision summary did not match recomputed classification".to_owned(),
        ));
    }
    Ok(ReportReproductionSummary {
        tool_version,
        source_build_identity,
        executable_sha256,
        build_configuration,
        cargo_lock_sha256,
        mode,
        benchmark_identity,
        randomized_order_seed,
        benchmark_threads,
        warmup_passes,
        required_sample_ns,
        host,
        hyperparameters,
        corpora,
        splits,
        measurements,
        aliases,
        decision,
    })
}

fn compare_report_reproduction_summary(
    current: &ReportReproductionSummary,
    reference: &ReportReproductionSummary,
) -> Option<String> {
    if !current.mode.allows_admission() {
        return Some(
            "second-process reproduction applies only to accepted-release reports".to_owned(),
        );
    }
    if reference.mode != current.mode {
        return Some(format!(
            "reference mode {} did not match current mode {}",
            reference.mode.label(),
            current.mode.label()
        ));
    }
    if reference.tool_version != current.tool_version {
        return Some(format!(
            "tool version mismatch: current={} reference={}",
            current.tool_version, reference.tool_version
        ));
    }
    if reference.source_build_identity != current.source_build_identity {
        return Some(format!(
            "source build identity mismatch: current={} reference={}",
            current.source_build_identity, reference.source_build_identity
        ));
    }
    if reference.executable_sha256 != current.executable_sha256 {
        return Some(format!(
            "executable SHA-256 mismatch: current={} reference={}",
            current.executable_sha256, reference.executable_sha256
        ));
    }
    if reference.build_configuration != current.build_configuration {
        return Some(
            "build configuration mismatch between current and reference reports".to_owned(),
        );
    }
    if reference.cargo_lock_sha256 != current.cargo_lock_sha256 {
        return Some(format!(
            "Cargo.lock SHA-256 mismatch: current={} reference={}",
            current.cargo_lock_sha256, reference.cargo_lock_sha256
        ));
    }
    if reference.randomized_order_seed != current.randomized_order_seed
        || reference.benchmark_threads != current.benchmark_threads
        || reference.warmup_passes != current.warmup_passes
        || reference.required_sample_ns != current.required_sample_ns
    {
        return Some("benchmark parameter mismatch between reports".to_owned());
    }
    if reference.host != current.host {
        return Some("host identity mismatch between current and reference reports".to_owned());
    }
    if reference.hyperparameters != current.hyperparameters {
        return Some("learned hyperparameter mismatch between reports".to_owned());
    }
    if reference.corpora != current.corpora {
        return Some("corpus custody fields did not reproduce".to_owned());
    }
    if reference.splits != current.splits {
        return Some("split custody fields did not reproduce".to_owned());
    }
    if reference.aliases != current.aliases {
        return Some("alias records did not reproduce".to_owned());
    }
    if reference.measurements.keys().collect::<Vec<_>>()
        != current.measurements.keys().collect::<Vec<_>>()
    {
        return Some("measurement keys did not reproduce".to_owned());
    }
    for (key, current_measurement) in &current.measurements {
        let reference_measurement = reference.measurements.get(key)?;
        if current_measurement.sample_count != reference_measurement.sample_count
            || current_measurement.examples_per_call != reference_measurement.examples_per_call
            || current_measurement.train_accuracy != reference_measurement.train_accuracy
            || current_measurement.holdout_accuracy != reference_measurement.holdout_accuracy
            || current_measurement.payload_bits_per_example
                != reference_measurement.payload_bits_per_example
            || current_measurement.parameter_bits != reference_measurement.parameter_bits
            || current_measurement.peak_temporary_bytes
                != reference_measurement.peak_temporary_bytes
            || current_measurement.edit_locality != reference_measurement.edit_locality
            || current_measurement.coordinate_factor_alignment_bits
                != reference_measurement.coordinate_factor_alignment_bits
            || current_measurement.feature_digest != reference_measurement.feature_digest
            || current_measurement.output_digest != reference_measurement.output_digest
        {
            return Some(format!(
                "non-timing fields did not reproduce for {}",
                key.label()
            ));
        }
    }
    if reference.decision != current.decision {
        return Some("classification decision did not reproduce".to_owned());
    }
    if reference.benchmark_identity != current.benchmark_identity {
        return Some(format!(
            "benchmark identity mismatch: current={} reference={}",
            current.benchmark_identity, reference.benchmark_identity
        ));
    }
    None
}

fn build_measurement_from_section(
    key: CompositionalMeasurementKey,
    section: &BTreeMap<String, String>,
) -> Result<CompositionalEncodingMeasurement, CompositionalLanguageEncodingError> {
    Ok(CompositionalEncodingMeasurement {
        key,
        sample_count: parse_report_usize(section, "sample_count")?,
        iterations_per_sample: parse_report_usize(section, "iterations_per_sample")?,
        examples_per_call: parse_report_usize(section, "examples_per_call")?,
        train_accuracy: parse_accuracy_counts(section, "train")?,
        holdout_accuracy: parse_accuracy_counts(section, "holdout")?,
        payload_bits_per_example: parse_report_usize(section, "payload_bits_per_example")?,
        parameter_bits: parse_report_usize(section, "parameter_bits")?,
        peak_temporary_bytes: parse_report_usize(section, "peak_temporary_bytes")?,
        encode_latency_ns_per_example: parse_summary_u64(section, "encode_latency_ns_per_example")?,
        decode_latency_ns_per_example: parse_summary_u64(section, "decode_latency_ns_per_example")?,
        edit_locality: CompositionalEditLocality {
            meaning_count: parse_report_usize(section, "edit_meaning_count")?,
            polarity_changed_coordinates_total: parse_report_usize(
                section,
                "edit_polarity_changed_coordinates_total",
            )?,
            middle_factor_changed_coordinates_total: parse_report_usize(
                section,
                "edit_middle_factor_changed_coordinates_total",
            )?,
            lexical_changed_coordinates_total: parse_report_usize(
                section,
                "edit_lexical_changed_coordinates_total",
            )?,
        },
        coordinate_factor_alignment_bits: parse_report_u64_hex(
            section,
            "coordinate_factor_alignment_bits",
        )?,
        feature_digest: parse_report_sha256(section, "feature_digest")?,
        output_digest: parse_report_sha256(section, "output_digest")?,
    })
}

fn build_decision_summary(
    sections: &BTreeMap<String, BTreeMap<String, String>>,
) -> Result<CompositionalLanguageDecision, CompositionalLanguageEncodingError> {
    let global = sections.get("global").ok_or(
        CompositionalLanguageEncodingError::MissingSerializedReportField("decision-global"),
    )?;
    let mut per_corpus = Vec::new();
    for corpus in CompositionalCorpusKind::ALL {
        let section = sections.get(corpus.label()).ok_or(
            CompositionalLanguageEncodingError::MissingSerializedReportField("decision-corpus"),
        )?;
        per_corpus.push(CompositionalCorpusDecision {
            corpus,
            exact_reconstruction_preserved: parse_report_bool(
                section,
                "exact_reconstruction_preserved",
            )?,
            systematic_accuracy_strict_win: parse_report_bool(
                section,
                "systematic_accuracy_strict_win",
            )?,
            edit_locality_strict_win: parse_report_bool(section, "edit_locality_strict_win")?,
            beats_whole_symbol: parse_report_bool(section, "beats_whole_symbol")?,
            ties_strong_factored_accuracy: parse_report_bool(
                section,
                "ties_strong_factored_accuracy",
            )?,
        });
    }
    Ok(CompositionalLanguageDecision {
        both_corpora_present: parse_report_bool(global, "both_corpora_present")?,
        exact_target_custody: parse_report_bool(global, "exact_target_custody")?,
        aliases_consistent: parse_report_bool(global, "aliases_consistent")?,
        learned_stable: parse_report_bool(global, "learned_stable")?,
        factorization_useful: parse_report_bool(global, "factorization_useful")?,
        squarebit_specific: parse_report_bool(global, "squarebit_specific")?,
        semantic_only: parse_report_bool(global, "semantic_only")?,
        classification: CompositionalLanguageClassification::from_label(required_field(
            global,
            "classification",
        )?)?,
        hold_reason: optional_decoded_field(global, "hold_reason"),
        per_corpus,
    })
}

fn parse_accuracy_counts(
    section: &BTreeMap<String, String>,
    prefix: &str,
) -> Result<CompositionalAccuracyCounts, CompositionalLanguageEncodingError> {
    let factor_field = format!("{prefix}_factor_correct");
    let factor_text = required_dynamic_field(section, &factor_field)?.clone();
    let factor_list = parse_usize_list(&factor_text)?;
    let factor_correct = factor_list.clone().try_into().map_err(|_| {
        CompositionalLanguageEncodingError::InvalidSerializedReportField {
            field: "factor_correct",
            value: factor_text.clone(),
        }
    })?;
    Ok(CompositionalAccuracyCounts {
        total_examples: parse_dynamic_usize(section, &format!("{prefix}_total_examples"))?,
        exact_correct: parse_dynamic_usize(section, &format!("{prefix}_exact_correct"))?,
        factor_correct,
    })
}

fn validate_measurement_map(
    mode: CompositionalLanguageEncodingMode,
    required_sample_ns: u64,
    measurements: &BTreeMap<CompositionalMeasurementKey, CompositionalEncodingMeasurement>,
) -> Result<(), CompositionalLanguageEncodingError> {
    let mut expected_count = 0_usize;
    for corpus in CompositionalCorpusKind::ALL {
        expected_count +=
            CompositionalSplitKind::for_corpus(corpus).len() * (3 + 2 * LEARNED_DIMENSIONS.len());
    }
    if measurements.len() != expected_count {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            format!(
                "measurement count {} did not match expected {}",
                measurements.len(),
                expected_count
            ),
        ));
    }
    for measurement in measurements.values() {
        validate_measurement(mode, required_sample_ns, measurement)?;
    }
    Ok(())
}

fn validate_measurement(
    mode: CompositionalLanguageEncodingMode,
    required_sample_ns: u64,
    measurement: &CompositionalEncodingMeasurement,
) -> Result<(), CompositionalLanguageEncodingError> {
    if measurement.sample_count != mode.sample_count() || measurement.iterations_per_sample == 0 {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            format!(
                "measurement {} has invalid sample or iteration count",
                measurement.key.label()
            ),
        ));
    }
    validate_accuracy_counts(&measurement.train_accuracy)?;
    validate_accuracy_counts(&measurement.holdout_accuracy)?;
    validate_summary_sample_count(
        &measurement.encode_latency_ns_per_example,
        measurement.sample_count,
    )?;
    validate_summary_sample_count(
        &measurement.decode_latency_ns_per_example,
        measurement.sample_count,
    )?;
    validate_positive_summary(&measurement.encode_latency_ns_per_example)?;
    validate_positive_summary(&measurement.decode_latency_ns_per_example)?;
    validate_summary_reaches_target(
        &measurement.encode_latency_ns_per_example,
        measurement.iterations_per_sample,
        measurement.examples_per_call,
        required_sample_ns,
    )?;
    validate_summary_reaches_target(
        &measurement.decode_latency_ns_per_example,
        measurement.iterations_per_sample,
        measurement.examples_per_call,
        required_sample_ns,
    )?;
    validate_sha256_text(&measurement.feature_digest, "feature digest")?;
    validate_sha256_text(&measurement.output_digest, "output digest")?;
    let split_record = build_split_entry(measurement.key.corpus, measurement.key.split)?.record;
    if measurement.payload_bits_per_example
        != payload_bits_per_example(&split_record, measurement.key)?
        || measurement.parameter_bits != parameter_bits(&split_record, measurement.key)?
        || measurement.peak_temporary_bytes != peak_temporary_bytes(measurement.key)?
    {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            format!(
                "measurement {} structural accounting did not match the frozen representation",
                measurement.key.label()
            ),
        ));
    }
    if !measurement.coordinate_factor_alignment().is_finite() {
        return Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "coordinate-factor alignment must be finite".to_owned(),
        ));
    }
    Ok(())
}

fn validate_accuracy_counts(
    accuracy: &CompositionalAccuracyCounts,
) -> Result<(), CompositionalLanguageEncodingError> {
    if accuracy.exact_correct > accuracy.total_examples
        || accuracy
            .factor_correct
            .into_iter()
            .any(|count| count > accuracy.total_examples)
    {
        Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "accuracy counts exceeded the example denominator".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_summary_sample_count(
    summary: &CompositionalDistributionSummaryU64,
    expected_sample_count: usize,
) -> Result<(), CompositionalLanguageEncodingError> {
    if summary.sample_count != expected_sample_count {
        Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "summary sample count did not match the measurement sample count".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_positive_summary(
    summary: &CompositionalDistributionSummaryU64,
) -> Result<(), CompositionalLanguageEncodingError> {
    if [summary.median, summary.p5, summary.p95, summary.minimum]
        .into_iter()
        .any(|value| value == 0)
        || summary.p5 > summary.p95
        || summary.minimum > summary.p95
    {
        Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(
            "latency summaries were malformed".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_summary_reaches_target(
    summary: &CompositionalDistributionSummaryU64,
    iterations_per_sample: usize,
    examples_per_call: usize,
    required_sample_ns: u64,
) -> Result<(), CompositionalLanguageEncodingError> {
    let reconstructed = u128::from(summary.median)
        .checked_mul(
            u128::try_from(iterations_per_sample.checked_mul(examples_per_call).ok_or(
                CompositionalLanguageEncodingError::ArithmeticOverflow("timing units to u128"),
            )?)
            .map_err(|_| {
                CompositionalLanguageEncodingError::ArithmeticOverflow("timing units to u128")
            })?,
        )
        .ok_or(CompositionalLanguageEncodingError::ArithmeticOverflow(
            "sample elapsed",
        ))?;
    if reconstructed < u128::from(required_sample_ns) {
        Err(CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "calibrated median sample timing {reconstructed} ns stayed below the required sample target {required_sample_ns} ns"
        )))
    } else {
        Ok(())
    }
}

fn required_field<'a>(
    section: &'a BTreeMap<String, String>,
    field: &'static str,
) -> Result<&'a String, CompositionalLanguageEncodingError> {
    section
        .get(field)
        .ok_or(CompositionalLanguageEncodingError::MissingSerializedReportField(field))
}

fn required_dynamic_field<'a>(
    section: &'a BTreeMap<String, String>,
    field: &str,
) -> Result<&'a String, CompositionalLanguageEncodingError> {
    section.get(field).ok_or_else(|| {
        CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "serialized report is missing required field {field}"
        ))
    })
}

fn optional_decoded_field(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Option<String> {
    section.get(field).cloned()
}

fn parse_report_bool(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<bool, CompositionalLanguageEncodingError> {
    match required_field(section, field)?.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        value => Err(
            CompositionalLanguageEncodingError::InvalidSerializedReportField {
                field,
                value: value.to_owned(),
            },
        ),
    }
}

fn parse_report_usize(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<usize, CompositionalLanguageEncodingError> {
    required_field(section, field)?
        .parse::<usize>()
        .map_err(
            |_| CompositionalLanguageEncodingError::InvalidSerializedReportField {
                field,
                value: section.get(field).cloned().unwrap_or_default(),
            },
        )
}

fn optional_report_usize(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<Option<usize>, CompositionalLanguageEncodingError> {
    if let Some(value) = section.get(field) {
        value.parse::<usize>().map(Some).map_err(|_| {
            CompositionalLanguageEncodingError::InvalidSerializedReportField {
                field,
                value: value.clone(),
            }
        })
    } else {
        Ok(None)
    }
}

fn parse_report_u64(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<u64, CompositionalLanguageEncodingError> {
    required_field(section, field)?.parse::<u64>().map_err(|_| {
        CompositionalLanguageEncodingError::InvalidSerializedReportField {
            field,
            value: section.get(field).cloned().unwrap_or_default(),
        }
    })
}

fn parse_report_u64_hex(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<u64, CompositionalLanguageEncodingError> {
    let value = required_field(section, field)?;
    u64::from_str_radix(value.trim_start_matches("0x"), 16).map_err(|_| {
        CompositionalLanguageEncodingError::InvalidSerializedReportField {
            field,
            value: value.clone(),
        }
    })
}

fn parse_report_sha256(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<String, CompositionalLanguageEncodingError> {
    let value = required_field(section, field)?.clone();
    validate_sha256_text(&value, field)?;
    Ok(value)
}

fn parse_dynamic_usize(
    section: &BTreeMap<String, String>,
    field: &str,
) -> Result<usize, CompositionalLanguageEncodingError> {
    let value = section.get(field).ok_or_else(|| {
        CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "serialized report is missing required field {field}"
        ))
    })?;
    value.parse::<usize>().map_err(|_| {
        CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "serialized report field {field} is invalid"
        ))
    })
}

fn parse_dynamic_u64(
    section: &BTreeMap<String, String>,
    field: &str,
) -> Result<u64, CompositionalLanguageEncodingError> {
    let value = section.get(field).ok_or_else(|| {
        CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "serialized report is missing required field {field}"
        ))
    })?;
    value.parse::<u64>().map_err(|_| {
        CompositionalLanguageEncodingError::BenchmarkRejectedReason(format!(
            "serialized report field {field} is invalid"
        ))
    })
}

fn parse_summary_u64(
    section: &BTreeMap<String, String>,
    prefix: &str,
) -> Result<CompositionalDistributionSummaryU64, CompositionalLanguageEncodingError> {
    Ok(CompositionalDistributionSummaryU64 {
        sample_count: parse_report_usize(section, "sample_count")?,
        median: parse_dynamic_u64(section, &format!("{prefix}_median"))?,
        p5: parse_dynamic_u64(section, &format!("{prefix}_p5"))?,
        p95: parse_dynamic_u64(section, &format!("{prefix}_p95"))?,
        minimum: parse_dynamic_u64(section, &format!("{prefix}_minimum"))?,
        mad: parse_dynamic_u64(section, &format!("{prefix}_mad"))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_summary(median: u64, mad: u64) -> CompositionalDistributionSummaryU64 {
        CompositionalDistributionSummaryU64 {
            sample_count: ACCEPTED_SAMPLE_COUNT,
            median,
            p5: median,
            p95: median,
            minimum: median,
            mad,
        }
    }

    fn fake_measurement(
        corpus: CompositionalCorpusKind,
        split: CompositionalSplitKind,
        encoding: CompositionalEncodingKind,
        dimension: Option<usize>,
        holdout_exact_correct: usize,
        holdout_total: usize,
        polarity_locality: usize,
        middle_locality: usize,
        lexical_locality: usize,
        encode_median: u64,
        decode_median: u64,
    ) -> CompositionalEncodingMeasurement {
        let key = CompositionalMeasurementKey {
            corpus,
            split,
            encoding,
            dimension,
        };
        let split_record = build_split_entry(corpus, split)
            .expect("split record")
            .record;
        CompositionalEncodingMeasurement {
            key,
            sample_count: ACCEPTED_SAMPLE_COUNT,
            iterations_per_sample: 8,
            examples_per_call: split_record.train_example_count + split_record.test_example_count,
            train_accuracy: CompositionalAccuracyCounts {
                total_examples: split_record.train_example_count,
                exact_correct: split_record.train_example_count,
                factor_correct: [split_record.train_example_count; FACTOR_COUNT],
            },
            holdout_accuracy: CompositionalAccuracyCounts {
                total_examples: holdout_total,
                exact_correct: holdout_exact_correct,
                factor_correct: [holdout_exact_correct; FACTOR_COUNT],
            },
            payload_bits_per_example: payload_bits_per_example(&split_record, key)
                .expect("payload bits"),
            parameter_bits: parameter_bits(&split_record, key).expect("parameter bits"),
            peak_temporary_bytes: peak_temporary_bytes(key).expect("peak temp"),
            encode_latency_ns_per_example: fake_summary(encode_median, 1),
            decode_latency_ns_per_example: fake_summary(decode_median, 1),
            edit_locality: CompositionalEditLocality {
                meaning_count: corpus.meaning_count(),
                polarity_changed_coordinates_total: polarity_locality,
                middle_factor_changed_coordinates_total: middle_locality,
                lexical_changed_coordinates_total: lexical_locality,
            },
            coordinate_factor_alignment_bits: 1.0_f64.to_bits(),
            feature_digest: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .to_owned(),
            output_digest: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                .to_owned(),
        }
    }

    fn fake_host(release_profile: bool) -> CompositionalHostEnvironment {
        CompositionalHostEnvironment {
            target_triple: "x86_64-pc-windows-msvc".to_owned(),
            target_arch: "x86_64".to_owned(),
            target_os: "windows".to_owned(),
            target_env: "msvc".to_owned(),
            rustc_version: "rustc test".to_owned(),
            processor_identifier: "test cpu".to_owned(),
            available_parallelism: 1,
            logical_processor_count: 1,
            power_policy: "High performance".to_owned(),
            release_profile,
            thread_affinity_pinned: true,
            pinned_logical_core: Some(0),
        }
    }

    fn synthetic_report(
        classification_target: CompositionalLanguageClassification,
    ) -> CompositionalLanguageEncodingReport {
        let corpora = CompositionalCorpusKind::ALL
            .into_iter()
            .map(build_corpus_record)
            .collect::<Result<Vec<_>, _>>()
            .expect("corpora");
        let splits = build_work_matrix()
            .expect("work matrix")
            .into_iter()
            .map(|entry| entry.record)
            .collect::<Vec<_>>();
        let mut measurements = Vec::new();
        let mut aliases = Vec::new();
        for corpus in CompositionalCorpusKind::ALL {
            for split in CompositionalSplitKind::for_corpus(corpus) {
                let split_record = build_split_entry(corpus, *split).expect("split").record;
                let holdout_total = split_record.test_example_count;
                let uniform_locality = corpus.meaning_count() * 3;
                let product_locality =
                    if classification_target == CompositionalLanguageClassification::Null {
                        uniform_locality
                    } else {
                        corpus.meaning_count()
                    };
                let factored_locality =
                    if classification_target == CompositionalLanguageClassification::Null {
                        uniform_locality
                    } else {
                        corpus.meaning_count() * 2
                    };
                let whole_locality = uniform_locality;
                let factored_dense_locality =
                    if classification_target == CompositionalLanguageClassification::Null {
                        uniform_locality
                    } else {
                        corpus.meaning_count() * 4
                    };
                let whole_dense_locality =
                    if classification_target == CompositionalLanguageClassification::Null {
                        uniform_locality
                    } else {
                        corpus.meaning_count() * 5
                    };
                let (product_holdout, factored_holdout, whole_holdout) = match classification_target
                {
                    CompositionalLanguageClassification::Null => {
                        (holdout_total / 2, holdout_total / 2, holdout_total / 2)
                    }
                    CompositionalLanguageClassification::Held
                    | CompositionalLanguageClassification::SemanticOnly
                    | CompositionalLanguageClassification::FactorizationUseful
                    | CompositionalLanguageClassification::SquarebitSpecific => {
                        if split.is_systematic() {
                            (holdout_total, holdout_total, holdout_total / 4)
                        } else {
                            (holdout_total, holdout_total, holdout_total)
                        }
                    }
                };
                measurements.push(fake_measurement(
                    corpus,
                    *split,
                    CompositionalEncodingKind::ProductState,
                    None,
                    product_holdout,
                    holdout_total,
                    product_locality,
                    product_locality,
                    product_locality,
                    50_000,
                    70_000,
                ));
                aliases.push(CompositionalEncodingAliasRecord {
                    corpus,
                    split: *split,
                    alias: CompositionalEncodingKind::PackedFeatures,
                    target: CompositionalEncodingKind::ProductState,
                    feature_digest:
                        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                            .to_owned(),
                    output_digest:
                        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                            .to_owned(),
                });
                measurements.push(fake_measurement(
                    corpus,
                    *split,
                    CompositionalEncodingKind::FactoredOneHot,
                    None,
                    factored_holdout,
                    holdout_total,
                    factored_locality,
                    factored_locality,
                    factored_locality,
                    55_000,
                    75_000,
                ));
                measurements.push(fake_measurement(
                    corpus,
                    *split,
                    CompositionalEncodingKind::WholeOneHot,
                    None,
                    whole_holdout,
                    holdout_total,
                    whole_locality,
                    whole_locality,
                    whole_locality,
                    95_000,
                    135_000,
                ));
                for dimension in LEARNED_DIMENSIONS {
                    measurements.push(fake_measurement(
                        corpus,
                        *split,
                        CompositionalEncodingKind::FactoredDense,
                        Some(dimension),
                        if dimension == DECISION_DENSE_DIMENSION {
                            factored_holdout
                        } else {
                            holdout_total.saturating_sub(holdout_total / 8)
                        },
                        holdout_total,
                        factored_dense_locality,
                        factored_dense_locality,
                        factored_dense_locality,
                        65_000 + dimension as u64,
                        85_000 + dimension as u64,
                    ));
                    measurements.push(fake_measurement(
                        corpus,
                        *split,
                        CompositionalEncodingKind::WholeDense,
                        Some(dimension),
                        if dimension == DECISION_DENSE_DIMENSION {
                            whole_holdout
                        } else {
                            holdout_total / 2
                        },
                        holdout_total,
                        whole_dense_locality,
                        whole_dense_locality,
                        whole_dense_locality,
                        105_000 + dimension as u64,
                        145_000 + dimension as u64,
                    ));
                }
            }
        }
        let learned_stable = classification_target != CompositionalLanguageClassification::Held;
        let decision =
            compute_language_decision(&corpora, &splits, &measurements, &aliases, learned_stable)
                .expect("decision");
        let mode = CompositionalLanguageEncodingMode::AcceptedRelease;
        let acceptance = determine_compositional_language_encoding_acceptance(
            mode,
            &fake_host(true),
            &decision,
            false,
        );
        let hyperparameters = CompositionalLearningHyperparameters {
            dimensions: LEARNED_DIMENSIONS.to_vec(),
            decision_dimension: DECISION_DENSE_DIMENSION,
            epochs: TRAINING_EPOCHS,
            initialization_seed: TRAINING_INITIALIZATION_SEED,
            learning_rate_text: format!("{TRAINING_LEARNING_RATE:.12}"),
            beta1_text: format!("{TRAINING_BETA1:.12}"),
            beta2_text: format!("{TRAINING_BETA2:.12}"),
            epsilon_text: format!("{TRAINING_EPSILON:.12}"),
        };
        let benchmark_identity = benchmark_identity(
            mode,
            &fake_host(true),
            &hyperparameters,
            &corpora,
            &splits,
            &measurements,
            BenchmarkIdentityInputs {
                tool_version: "0.1.0",
                source_build_identity:
                    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
                executable_sha256:
                    "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
                build_configuration: "profile=release",
                cargo_lock_sha256:
                    "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            },
        )
        .expect("benchmark identity");
        CompositionalLanguageEncodingReport {
            schema: COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION,
            tool_version: "0.1.0",
            source_build_identity:
                "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".to_owned(),
            executable_sha256: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"
                .to_owned(),
            build_configuration: "profile=release".to_owned(),
            cargo_lock_sha256: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
                .to_owned(),
            mode,
            acceptance,
            benchmark_identity,
            randomized_order_seed: ACCEPTED_ORDER_SEED,
            benchmark_threads: 1,
            warmup_passes: 1,
            required_sample_ns: ACCEPTED_TARGET_SAMPLE_NS,
            host: fake_host(true),
            hyperparameters,
            corpora,
            splits,
            measurements,
            aliases,
            decision,
            second_process_ready: false,
            second_process_reference_identity: None,
        }
    }

    #[test]
    fn calibration_uses_headroom_but_admission_uses_the_original_target() {
        assert_eq!(
            calibration_target_ns(ACCEPTED_TARGET_SAMPLE_NS).expect("target"),
            40_000_000
        );
    }

    #[test]
    fn quick_mode_cannot_admit_even_with_good_decision() {
        let report = synthetic_report(CompositionalLanguageClassification::SemanticOnly);
        assert!(matches!(
            determine_compositional_language_encoding_acceptance(
                CompositionalLanguageEncodingMode::QuickDiagnostic,
                &fake_host(true),
                &report.decision,
                true
            ),
            CompositionalLanguageEncodingAcceptance::Held { .. }
        ));
    }

    #[test]
    fn synthetic_semantic_only_and_null_and_held_classifications_work() {
        assert_eq!(
            synthetic_report(CompositionalLanguageClassification::SemanticOnly)
                .decision
                .classification,
            CompositionalLanguageClassification::SemanticOnly
        );
        assert_eq!(
            synthetic_report(CompositionalLanguageClassification::Null)
                .decision
                .classification,
            CompositionalLanguageClassification::Null
        );
        assert_eq!(
            derive_language_classification(false, true, true, true, true, false, true),
            CompositionalLanguageClassification::Held
        );
    }

    #[test]
    fn nonfinite_loss_fails_closed() {
        let key = CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::ProductState,
            dimension: None,
        };
        let features = vec![vec![f64::NAN; NAVIGATION_PRODUCT_DIMENSIONS]];
        let targets = vec![[0, 0, 0, 0, 0]];
        let class_counts = NAVIGATION_FACTOR_CARDINALITIES;
        assert!(matches!(
            train_linear_decoder(&features, &targets, &class_counts, false, key),
            Err(CompositionalLanguageEncodingError::NonFiniteLoss)
        ));
    }

    #[test]
    fn report_parser_rejects_malformed_text() {
        assert!(parse_report_reproduction_summary("not-a-report").is_err());
    }

    #[test]
    fn stale_derived_decision_rejects_the_report() {
        let report = synthetic_report(CompositionalLanguageClassification::SemanticOnly);
        let text = serialize_compositional_language_encoding_report(&report).expect("report text");
        let mutated = text.replace("classification=semantic-only", "classification=null");
        assert!(parse_report_reproduction_summary(&mutated).is_err());
    }

    #[test]
    fn accepted_report_reproduction_rejects_identity_mutations() {
        let report = synthetic_report(CompositionalLanguageClassification::SemanticOnly);
        let text = serialize_compositional_language_encoding_report(&report).expect("report text");
        let mutated = text.replace(
            "source_build_identity=cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            "source_build_identity=ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        );
        let mut current = report.clone();
        current
            .apply_second_process_reproduction(&mutated)
            .expect("reproduction parse");
        assert!(matches!(
            current.acceptance,
            CompositionalLanguageEncodingAcceptance::Held { .. }
        ));
    }

    #[test]
    fn accepted_report_reproduction_allows_descriptive_timing_variation() {
        let report = synthetic_report(CompositionalLanguageClassification::SemanticOnly);
        let text = serialize_compositional_language_encoding_report(&report).expect("report text");
        let mutated = text.replace(
            "encode_latency_ns_per_example_median=50000",
            "encode_latency_ns_per_example_median=5000000",
        );
        let mut current = report.clone();
        current
            .apply_second_process_reproduction(&mutated)
            .expect("reproduction parse");
        assert!(current.second_process_ready);
        assert!(matches!(
            current.acceptance,
            CompositionalLanguageEncodingAcceptance::Accepted
        ));
    }

    #[test]
    fn accepted_report_reproduction_accepts_identical_text() {
        let report = synthetic_report(CompositionalLanguageClassification::SemanticOnly);
        let text = serialize_compositional_language_encoding_report(&report).expect("report text");
        let mut current = report.clone();
        current
            .apply_second_process_reproduction(&text)
            .expect("reproduction parse");
        assert!(current.second_process_ready);
        assert!(matches!(
            current.acceptance,
            CompositionalLanguageEncodingAcceptance::Accepted
        ));
    }
}
