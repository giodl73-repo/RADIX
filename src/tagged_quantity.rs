//! Exact tagged quantities using X as value and Y as a descriptor identifier.

use crate::{DimBit, SquareWord};
use std::error::Error;
use std::fmt;

/// SI dimensional exponents ordered `(T,L,M,I,Theta,N,J)`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SiDimension(pub [i8; 7]);

impl SiDimension {
    /// Length dimension.
    pub const LENGTH: Self = Self([0, 1, 0, 0, 0, 0, 0]);
    /// Thermodynamic-temperature dimension.
    pub const TEMPERATURE: Self = Self([0, 0, 0, 0, 1, 0, 0]);
}

/// Operation-relevant kind of physical quantity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum QuantityKind {
    /// Length or displacement magnitude.
    Length,
    /// A point on a thermodynamic-temperature scale.
    TemperaturePoint,
    /// A temperature difference or interval.
    TemperatureInterval,
}

/// Units in the bounded reference registry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TaggedUnit {
    /// Millimetre, the canonical length unit in this integer registry.
    Millimetre,
    /// Centimetre.
    Centimetre,
    /// Metre.
    Metre,
    /// Thermodynamic-temperature point in 0.01 kelvin units.
    CentikelvinPoint,
    /// Celsius-temperature point in 0.01 degree Celsius units.
    CentidegreeCelsiusPoint,
    /// Temperature interval in 0.01 kelvin units.
    CentikelvinInterval,
    /// Temperature interval in 0.01 degree Celsius units.
    CentidegreeCelsiusInterval,
}

impl TaggedUnit {
    const fn code(self) -> u16 {
        match self {
            Self::Millimetre => 1,
            Self::Centimetre => 2,
            Self::Metre => 3,
            Self::CentikelvinPoint => 4,
            Self::CentidegreeCelsiusPoint => 5,
            Self::CentikelvinInterval => 6,
            Self::CentidegreeCelsiusInterval => 7,
        }
    }

    const fn from_code(code: u16) -> Option<Self> {
        match code {
            1 => Some(Self::Millimetre),
            2 => Some(Self::Centimetre),
            3 => Some(Self::Metre),
            4 => Some(Self::CentikelvinPoint),
            5 => Some(Self::CentidegreeCelsiusPoint),
            6 => Some(Self::CentikelvinInterval),
            7 => Some(Self::CentidegreeCelsiusInterval),
            _ => None,
        }
    }
}

/// Source/provenance identities in the bounded registry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TaggedSource {
    /// First independent source.
    SourceA,
    /// Second independent source.
    SourceB,
    /// Derived lineage containing both bounded sources.
    DerivedAB,
}

impl TaggedSource {
    const fn code(self) -> u16 {
        match self {
            Self::SourceA => 1,
            Self::SourceB => 2,
            Self::DerivedAB => 3,
        }
    }

    const fn from_code(code: u16) -> Option<Self> {
        match code {
            1 => Some(Self::SourceA),
            2 => Some(Self::SourceB),
            3 => Some(Self::DerivedAB),
            _ => None,
        }
    }
}

/// Packed descriptor identifier stored in the Y lane.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DescriptorId(u32);

impl DescriptorId {
    /// Returns the raw registry-local identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Immutable semantics resolved from a descriptor identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuantityDescriptor {
    /// Registry-local identifier.
    pub id: DescriptorId,
    /// Quantity kind governing legal operations.
    pub kind: QuantityKind,
    /// Seven SI dimensional exponents.
    pub dimension: SiDimension,
    /// Display and numeric unit.
    pub unit: TaggedUnit,
    /// Source/provenance identity.
    pub source: TaggedSource,
}

/// Exact affine integer transform selected by descriptor lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConversionRule {
    /// Multiplicative numerator.
    pub scale_numerator: i64,
    /// Additive numerator after scaling.
    pub offset_numerator: i64,
    /// Shared positive denominator.
    pub denominator: i64,
    /// Descriptor assigned to the converted result.
    pub target_descriptor: DescriptorId,
}

impl ConversionRule {
    /// Applies the transform exactly to a signed integer payload.
    ///
    /// # Errors
    ///
    /// Returns an error on overflow, a non-integral result, or an i32 range
    /// violation.
    pub fn apply(self, value: i32) -> Result<i32, TaggedQuantityError> {
        let scaled = i64::from(value)
            .checked_mul(self.scale_numerator)
            .ok_or(TaggedQuantityError::NumericOverflow)?;
        let numerator = scaled
            .checked_add(self.offset_numerator)
            .ok_or(TaggedQuantityError::NumericOverflow)?;
        if numerator % self.denominator != 0 {
            return Err(TaggedQuantityError::NonIntegralConversion {
                numerator,
                denominator: self.denominator,
            });
        }
        i32::try_from(numerator / self.denominator)
            .map_err(|_| TaggedQuantityError::NumericOverflow)
    }
}

/// Versioned bounded descriptor registry.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TaggedQuantityRegistry;

impl TaggedQuantityRegistry {
    /// Stable registry identity for the reference vocabulary.
    pub const ID: u32 = 0x5351_5431;
    /// Registry semantic version.
    pub const VERSION: u16 = 1;

    /// Returns a descriptor for a known unit and source.
    #[must_use]
    pub fn descriptor(self, unit: TaggedUnit, source: TaggedSource) -> QuantityDescriptor {
        let unit_bytes = unit.code().to_le_bytes();
        let source_bytes = source.code().to_le_bytes();
        let id = DescriptorId(u32::from_le_bytes([
            unit_bytes[0],
            unit_bytes[1],
            source_bytes[0],
            source_bytes[1],
        ]));
        let (kind, dimension) = unit_semantics(unit);
        QuantityDescriptor {
            id,
            kind,
            dimension,
            unit,
            source,
        }
    }

    /// Resolves a raw descriptor identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when either the unit or source component is unknown.
    pub fn resolve(self, id: DescriptorId) -> Result<QuantityDescriptor, TaggedQuantityError> {
        let bytes = id.0.to_le_bytes();
        let unit_code = u16::from_le_bytes([bytes[0], bytes[1]]);
        let source_code = u16::from_le_bytes([bytes[2], bytes[3]]);
        let Some(unit) = TaggedUnit::from_code(unit_code) else {
            return Err(TaggedQuantityError::UnknownDescriptor { id: id.0 });
        };
        let Some(source) = TaggedSource::from_code(source_code) else {
            return Err(TaggedQuantityError::UnknownDescriptor { id: id.0 });
        };
        Ok(self.descriptor(unit, source))
    }

    /// Looks up an exact conversion between compatible quantity descriptors.
    ///
    /// # Errors
    ///
    /// Returns an error when the descriptor is unknown or the target unit has
    /// a different dimension or quantity kind.
    pub fn conversion_rule(
        self,
        source: DescriptorId,
        target_unit: TaggedUnit,
    ) -> Result<ConversionRule, TaggedQuantityError> {
        let source = self.resolve(source)?;
        let target = self.descriptor(target_unit, source.source);
        ensure_same_kind_and_dimension(source, target)?;
        let (source_scale, source_offset) = canonical_transform(source.unit);
        let (target_scale, target_offset) = canonical_transform(target.unit);
        Ok(ConversionRule {
            scale_numerator: source_scale,
            offset_numerator: source_offset - target_offset,
            denominator: target_scale,
            target_descriptor: target.id,
        })
    }
}

/// A signed 32-bit X payload paired with a 32-bit Y descriptor identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaggedQuantity32 {
    value: i32,
    descriptor: DescriptorId,
}

/// Persistable tagged word bound to one registry identity and version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaggedQuantityEnvelope {
    /// Registry identity required to interpret the descriptor lane.
    pub registry_id: u32,
    /// Registry semantic version required to interpret the descriptor lane.
    pub registry_version: u16,
    /// Raw X-value/Y-descriptor word.
    pub word: SquareWord<32>,
}

impl TaggedQuantity32 {
    /// Constructs a tagged value from bounded registry terms.
    #[must_use]
    pub fn new(
        value: i32,
        unit: TaggedUnit,
        source: TaggedSource,
        registry: TaggedQuantityRegistry,
    ) -> Self {
        Self {
            value,
            descriptor: registry.descriptor(unit, source).id,
        }
    }

    /// Returns the signed numeric payload.
    #[must_use]
    pub const fn value(self) -> i32 {
        self.value
    }

    /// Returns the descriptor identifier.
    #[must_use]
    pub const fn descriptor_id(self) -> DescriptorId {
        self.descriptor
    }

    /// Resolves the quantity descriptor in the supplied registry context.
    ///
    /// # Errors
    ///
    /// Returns an error for an unknown descriptor.
    pub fn descriptor(
        self,
        registry: TaggedQuantityRegistry,
    ) -> Result<QuantityDescriptor, TaggedQuantityError> {
        registry.resolve(self.descriptor)
    }

    /// Packs the signed value in X and descriptor identifier in Y.
    #[must_use]
    pub fn to_squareword(self) -> SquareWord<32> {
        let x = u32::from_le_bytes(self.value.to_le_bytes());
        SquareWord::from_lanes(
            DimBit::from_validated_value(u128::from(x)),
            DimBit::from_validated_value(u128::from(self.descriptor.0)),
        )
    }

    /// Binds the raw Squareword to the active registry for persistence.
    #[must_use]
    pub fn to_envelope(self) -> TaggedQuantityEnvelope {
        TaggedQuantityEnvelope {
            registry_id: TaggedQuantityRegistry::ID,
            registry_version: TaggedQuantityRegistry::VERSION,
            word: self.to_squareword(),
        }
    }

    /// Decodes X and Y under an explicit registry context.
    ///
    /// # Errors
    ///
    /// Returns an error for an unknown descriptor.
    pub fn from_squareword(
        word: SquareWord<32>,
        registry: TaggedQuantityRegistry,
    ) -> Result<Self, TaggedQuantityError> {
        let x =
            u32::try_from(word.x().value()).map_err(|_| TaggedQuantityError::NumericOverflow)?;
        let descriptor = DescriptorId(
            u32::try_from(word.y().value()).map_err(|_| TaggedQuantityError::NumericOverflow)?,
        );
        registry.resolve(descriptor)?;
        Ok(Self {
            value: i32::from_le_bytes(x.to_le_bytes()),
            descriptor,
        })
    }

    /// Decodes a persisted envelope after validating registry identity/version.
    ///
    /// # Errors
    ///
    /// Returns an error for a registry mismatch or unknown descriptor.
    pub fn from_envelope(
        envelope: TaggedQuantityEnvelope,
        registry: TaggedQuantityRegistry,
    ) -> Result<Self, TaggedQuantityError> {
        if envelope.registry_id != TaggedQuantityRegistry::ID
            || envelope.registry_version != TaggedQuantityRegistry::VERSION
        {
            return Err(TaggedQuantityError::RegistryMismatch {
                expected_id: TaggedQuantityRegistry::ID,
                expected_version: TaggedQuantityRegistry::VERSION,
                actual_id: envelope.registry_id,
                actual_version: envelope.registry_version,
            });
        }
        Self::from_squareword(envelope.word, registry)
    }

    /// Converts this value exactly to another compatible unit.
    ///
    /// # Errors
    ///
    /// Returns an error for incompatibility, overflow, or required rounding.
    pub fn convert_to(
        self,
        target_unit: TaggedUnit,
        registry: TaggedQuantityRegistry,
    ) -> Result<Self, TaggedQuantityError> {
        let rule = registry.conversion_rule(self.descriptor, target_unit)?;
        Ok(Self {
            value: rule.apply(self.value)?,
            descriptor: rule.target_descriptor,
        })
    }

    /// Adds compatible quantities under a declared source policy.
    ///
    /// # Errors
    ///
    /// Returns an error for incompatible quantity kinds or sources, forbidden
    /// point addition, inexact conversion, or overflow.
    pub fn checked_add(
        self,
        rhs: Self,
        source_policy: SourceMergePolicy,
        registry: TaggedQuantityRegistry,
    ) -> Result<TaggedQuantityOutcome, TaggedQuantityError> {
        combine(self, rhs, source_policy, registry, ArithmeticOperation::Add)
    }

    /// Subtracts compatible quantities under a declared source policy.
    ///
    /// # Errors
    ///
    /// Returns an error for incompatible quantity kinds or sources, forbidden
    /// point/interval orientation, inexact conversion, or overflow.
    pub fn checked_sub(
        self,
        rhs: Self,
        source_policy: SourceMergePolicy,
        registry: TaggedQuantityRegistry,
    ) -> Result<TaggedQuantityOutcome, TaggedQuantityError> {
        combine(
            self,
            rhs,
            source_policy,
            registry,
            ArithmeticOperation::Subtract,
        )
    }
}

/// Policy for combining source identities.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceMergePolicy {
    /// Require identical source identities.
    RequireSame,
    /// Preserve the left source and record a discarded right source.
    PreserveLeft,
    /// Preserve the right source and record a discarded left source.
    PreserveRight,
    /// Produce bounded derived A+B provenance when sources differ.
    Derive,
}

/// Auditable result of applying a source merge policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenanceMerge {
    /// Source assigned to the result descriptor.
    pub result: TaggedSource,
    /// Source deliberately discarded by a preserve policy.
    pub discarded: Option<TaggedSource>,
    /// Whether distinct sources were combined into derived provenance.
    pub combined: bool,
}

/// Tagged arithmetic result plus its source-policy record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaggedQuantityOutcome {
    /// Resulting tagged quantity.
    pub quantity: TaggedQuantity32,
    /// Provenance decision applied to the two inputs.
    pub provenance: ProvenanceMerge,
}

#[derive(Clone, Copy)]
enum ArithmeticOperation {
    Add,
    Subtract,
}

fn combine(
    left: TaggedQuantity32,
    right: TaggedQuantity32,
    source_policy: SourceMergePolicy,
    registry: TaggedQuantityRegistry,
    operation: ArithmeticOperation,
) -> Result<TaggedQuantityOutcome, TaggedQuantityError> {
    let left_descriptor = left.descriptor(registry)?;
    let right_descriptor = right.descriptor(registry)?;
    if left_descriptor.dimension != right_descriptor.dimension {
        return Err(TaggedQuantityError::IncompatibleDimensions {
            left: left_descriptor.dimension,
            right: right_descriptor.dimension,
        });
    }
    let provenance = merge_sources(
        left_descriptor.source,
        right_descriptor.source,
        source_policy,
    )?;

    let (value, unit) = match (operation, left_descriptor.kind, right_descriptor.kind) {
        (
            operation @ (ArithmeticOperation::Add | ArithmeticOperation::Subtract),
            QuantityKind::Length,
            QuantityKind::Length,
        ) => {
            let unit = TaggedUnit::Millimetre;
            let converted_left = left.convert_to(unit, registry)?;
            let converted_right = right.convert_to(unit, registry)?;
            (
                checked_arithmetic(converted_left.value, converted_right.value, operation)?,
                unit,
            )
        }
        (
            operation @ (ArithmeticOperation::Add | ArithmeticOperation::Subtract),
            QuantityKind::TemperatureInterval,
            QuantityKind::TemperatureInterval,
        ) => {
            let unit = TaggedUnit::CentikelvinInterval;
            let converted_left = left.convert_to(unit, registry)?;
            let converted_right = right.convert_to(unit, registry)?;
            (
                checked_arithmetic(converted_left.value, converted_right.value, operation)?,
                unit,
            )
        }
        (
            operation @ (ArithmeticOperation::Add | ArithmeticOperation::Subtract),
            QuantityKind::TemperaturePoint,
            QuantityKind::TemperatureInterval,
        ) => {
            let interval_unit = interval_for_point(left_descriptor.unit)?;
            let converted = right.convert_to(interval_unit, registry)?;
            (
                checked_arithmetic(left.value, converted.value, operation)?,
                left_descriptor.unit,
            )
        }
        (
            ArithmeticOperation::Add,
            QuantityKind::TemperatureInterval,
            QuantityKind::TemperaturePoint,
        ) => {
            let interval_unit = interval_for_point(right_descriptor.unit)?;
            let converted = left.convert_to(interval_unit, registry)?;
            (
                checked_arithmetic(converted.value, right.value, ArithmeticOperation::Add)?,
                right_descriptor.unit,
            )
        }
        (
            ArithmeticOperation::Subtract,
            QuantityKind::TemperaturePoint,
            QuantityKind::TemperaturePoint,
        ) => {
            let converted = right.convert_to(left_descriptor.unit, registry)?;
            (
                checked_arithmetic(left.value, converted.value, ArithmeticOperation::Subtract)?,
                interval_for_point(left_descriptor.unit)?,
            )
        }
        (
            ArithmeticOperation::Add,
            QuantityKind::TemperaturePoint,
            QuantityKind::TemperaturePoint,
        ) => return Err(TaggedQuantityError::PointPlusPoint),
        (
            ArithmeticOperation::Subtract,
            QuantityKind::TemperatureInterval,
            QuantityKind::TemperaturePoint,
        ) => return Err(TaggedQuantityError::IntervalMinusPoint),
        _ => {
            return Err(TaggedQuantityError::IncompatibleKinds {
                left: left_descriptor.kind,
                right: right_descriptor.kind,
            })
        }
    };

    Ok(TaggedQuantityOutcome {
        quantity: TaggedQuantity32::new(value, unit, provenance.result, registry),
        provenance,
    })
}

fn checked_arithmetic(
    left: i32,
    right: i32,
    operation: ArithmeticOperation,
) -> Result<i32, TaggedQuantityError> {
    match operation {
        ArithmeticOperation::Add => left.checked_add(right),
        ArithmeticOperation::Subtract => left.checked_sub(right),
    }
    .ok_or(TaggedQuantityError::NumericOverflow)
}

fn merge_sources(
    left: TaggedSource,
    right: TaggedSource,
    policy: SourceMergePolicy,
) -> Result<ProvenanceMerge, TaggedQuantityError> {
    if left == right {
        return Ok(ProvenanceMerge {
            result: left,
            discarded: None,
            combined: false,
        });
    }
    match policy {
        SourceMergePolicy::RequireSame => Err(TaggedQuantityError::SourceMismatch { left, right }),
        SourceMergePolicy::PreserveLeft => Ok(ProvenanceMerge {
            result: left,
            discarded: Some(right),
            combined: false,
        }),
        SourceMergePolicy::PreserveRight => Ok(ProvenanceMerge {
            result: right,
            discarded: Some(left),
            combined: false,
        }),
        SourceMergePolicy::Derive => Ok(ProvenanceMerge {
            result: TaggedSource::DerivedAB,
            discarded: None,
            combined: true,
        }),
    }
}

const fn unit_semantics(unit: TaggedUnit) -> (QuantityKind, SiDimension) {
    match unit {
        TaggedUnit::Millimetre | TaggedUnit::Centimetre | TaggedUnit::Metre => {
            (QuantityKind::Length, SiDimension::LENGTH)
        }
        TaggedUnit::CentikelvinPoint | TaggedUnit::CentidegreeCelsiusPoint => {
            (QuantityKind::TemperaturePoint, SiDimension::TEMPERATURE)
        }
        TaggedUnit::CentikelvinInterval | TaggedUnit::CentidegreeCelsiusInterval => {
            (QuantityKind::TemperatureInterval, SiDimension::TEMPERATURE)
        }
    }
}

const fn canonical_transform(unit: TaggedUnit) -> (i64, i64) {
    match unit {
        TaggedUnit::Centimetre => (10, 0),
        TaggedUnit::Metre => (1_000, 0),
        TaggedUnit::CentidegreeCelsiusPoint => (1, 27_315),
        TaggedUnit::Millimetre
        | TaggedUnit::CentikelvinPoint
        | TaggedUnit::CentikelvinInterval
        | TaggedUnit::CentidegreeCelsiusInterval => (1, 0),
    }
}

fn ensure_same_kind_and_dimension(
    left: QuantityDescriptor,
    right: QuantityDescriptor,
) -> Result<(), TaggedQuantityError> {
    if left.dimension != right.dimension {
        Err(TaggedQuantityError::IncompatibleDimensions {
            left: left.dimension,
            right: right.dimension,
        })
    } else if left.kind != right.kind {
        Err(TaggedQuantityError::IncompatibleKinds {
            left: left.kind,
            right: right.kind,
        })
    } else {
        Ok(())
    }
}

const fn interval_for_point(unit: TaggedUnit) -> Result<TaggedUnit, TaggedQuantityError> {
    match unit {
        TaggedUnit::CentikelvinPoint => Ok(TaggedUnit::CentikelvinInterval),
        TaggedUnit::CentidegreeCelsiusPoint => Ok(TaggedUnit::CentidegreeCelsiusInterval),
        _ => Err(TaggedQuantityError::ExpectedTemperaturePoint { unit }),
    }
}

/// Tagged quantity validation or arithmetic failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaggedQuantityError {
    /// The registry cannot resolve an identifier.
    UnknownDescriptor { id: u32 },
    /// Persisted registry identity or version differs from the active registry.
    RegistryMismatch {
        expected_id: u32,
        expected_version: u16,
        actual_id: u32,
        actual_version: u16,
    },
    /// SI dimensions differ.
    IncompatibleDimensions {
        left: SiDimension,
        right: SiDimension,
    },
    /// Operation-relevant quantity kinds differ.
    IncompatibleKinds {
        left: QuantityKind,
        right: QuantityKind,
    },
    /// Exact integer conversion would require rounding.
    NonIntegralConversion { numerator: i64, denominator: i64 },
    /// Checked numeric arithmetic exceeded the representation.
    NumericOverflow,
    /// Policy required equal source identities.
    SourceMismatch {
        left: TaggedSource,
        right: TaggedSource,
    },
    /// Adding two affine temperature points is undefined in this registry.
    PointPlusPoint,
    /// Subtracting a point from an interval is undefined.
    IntervalMinusPoint,
    /// A point-specific rule received another unit kind.
    ExpectedTemperaturePoint { unit: TaggedUnit },
}

impl fmt::Display for TaggedQuantityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnknownDescriptor { id } => write!(formatter, "unknown descriptor ID {id:#010x}"),
            Self::RegistryMismatch {
                expected_id,
                expected_version,
                actual_id,
                actual_version,
            } => write!(
                formatter,
                "registry {actual_id:#010x} v{actual_version} does not match {expected_id:#010x} v{expected_version}"
            ),
            Self::IncompatibleDimensions { left, right } => {
                write!(
                    formatter,
                    "incompatible SI dimensions {left:?} and {right:?}"
                )
            }
            Self::IncompatibleKinds { left, right } => {
                write!(
                    formatter,
                    "incompatible quantity kinds {left:?} and {right:?}"
                )
            }
            Self::NonIntegralConversion {
                numerator,
                denominator,
            } => write!(
                formatter,
                "exact conversion requires rounding: {numerator}/{denominator}"
            ),
            Self::NumericOverflow => formatter.write_str("tagged quantity arithmetic overflow"),
            Self::SourceMismatch { left, right } => {
                write!(formatter, "source policy rejects {left:?} with {right:?}")
            }
            Self::PointPlusPoint => {
                formatter.write_str("temperature point plus temperature point is undefined")
            }
            Self::IntervalMinusPoint => {
                formatter.write_str("temperature interval minus temperature point is undefined")
            }
            Self::ExpectedTemperaturePoint { unit } => {
                write!(formatter, "unit {unit:?} is not a temperature point")
            }
        }
    }
}

impl Error for TaggedQuantityError {}
