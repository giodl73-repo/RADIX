//! Canonical bounded text interchange for state-view trace corpora.

use crate::{
    DimBit, StateMatrix, StateViewOperation, ViewCorpusError, ViewTraceCorpus, ViewTraceOrigin,
    ViewTraceRecord, VIEW_TRACE_CORPUS_SCHEMA_VERSION,
};
use std::error::Error;
use std::fmt;
use std::fmt::Write;

const HEADER: &str = "squarebit-view-corpus-v1";

/// Caller-declared resource bounds for in-memory text parsing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewCorpusTextLimits {
    pub max_input_bytes: usize,
    pub max_records: usize,
    pub max_operations_per_trace: usize,
    pub max_total_operations: usize,
    pub max_metadata_bytes: usize,
}

impl ViewCorpusTextLimits {
    const fn is_valid(self) -> bool {
        self.max_input_bytes > 0
            && self.max_records > 0
            && self.max_operations_per_trace > 0
            && self.max_total_operations > 0
            && self.max_metadata_bytes > 0
    }
}

/// Strict syntax, limit, typed-state, or corpus-construction failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ViewCorpusTextError {
    InvalidLimits,
    InputTooLarge {
        bytes: usize,
        maximum: usize,
    },
    MissingFinalNewline,
    UnexpectedEnd {
        expected: &'static str,
    },
    UnexpectedLine {
        line: usize,
        expected: &'static str,
    },
    InvalidDecimal {
        line: usize,
    },
    NonCanonicalNumber {
        line: usize,
    },
    InvalidHex {
        line: usize,
    },
    InvalidMetadataUtf8 {
        line: usize,
    },
    ShapeMismatch {
        items: usize,
        dimensions: usize,
        expected_items: usize,
        expected_dimensions: usize,
    },
    RecordLimit {
        records: usize,
        maximum: usize,
    },
    OperationLimit {
        operations: usize,
        maximum: usize,
    },
    TotalOperationLimit {
        operations: usize,
        maximum: usize,
    },
    MetadataLimit {
        bytes: usize,
        maximum: usize,
    },
    InvalidState {
        line: usize,
    },
    Corpus(ViewCorpusError),
}

impl fmt::Display for ViewCorpusTextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimits => write!(formatter, "view corpus text limits must be positive"),
            Self::InputTooLarge { bytes, maximum } => {
                write!(formatter, "input has {bytes} bytes; maximum is {maximum}")
            }
            Self::MissingFinalNewline => write!(formatter, "corpus text must end with a newline"),
            Self::UnexpectedEnd { expected } => {
                write!(formatter, "unexpected end of corpus text; expected {expected}")
            }
            Self::UnexpectedLine { line, expected } => {
                write!(formatter, "line {line} does not match {expected}")
            }
            Self::InvalidDecimal { line } => write!(formatter, "line {line} has invalid decimal"),
            Self::NonCanonicalNumber { line } => {
                write!(formatter, "line {line} has a noncanonical number")
            }
            Self::InvalidHex { line } => write!(formatter, "line {line} has invalid hex"),
            Self::InvalidMetadataUtf8 { line } => {
                write!(formatter, "line {line} metadata is not UTF-8")
            }
            Self::ShapeMismatch {
                items,
                dimensions,
                expected_items,
                expected_dimensions,
            } => write!(
                formatter,
                "serialized shape {items}x{dimensions} does not match {expected_items}x{expected_dimensions}"
            ),
            Self::RecordLimit { records, maximum } => {
                write!(formatter, "record count {records} exceeds maximum {maximum}")
            }
            Self::OperationLimit {
                operations,
                maximum,
            } => write!(
                formatter,
                "trace operation count {operations} exceeds maximum {maximum}"
            ),
            Self::TotalOperationLimit {
                operations,
                maximum,
            } => write!(
                formatter,
                "total operation count {operations} exceeds maximum {maximum}"
            ),
            Self::MetadataLimit { bytes, maximum } => {
                write!(formatter, "metadata has {bytes} bytes; maximum is {maximum}")
            }
            Self::InvalidState { line } => {
                write!(formatter, "line {line} cannot construct the declared state")
            }
            Self::Corpus(error) => error.fmt(formatter),
        }
    }
}

impl Error for ViewCorpusTextError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Corpus(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ViewCorpusError> for ViewCorpusTextError {
    fn from(error: ViewCorpusError) -> Self {
        Self::Corpus(error)
    }
}

/// Serializes one validated corpus into canonical UTF-8 text with LF endings.
#[must_use]
pub fn serialize_view_trace_corpus_text<const ITEMS: usize, const DIMENSIONS: usize>(
    corpus: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
) -> String {
    let mut output = String::new();
    writeln!(output, "{HEADER}").expect("writing to String cannot fail");
    writeln!(output, "shape {ITEMS} {DIMENSIONS}").expect("writing to String cannot fail");
    writeln!(output, "corpus-id {}", encode_utf8(corpus.corpus_id()))
        .expect("writing to String cannot fail");
    writeln!(output, "records {}", corpus.records().len()).expect("writing to String cannot fail");
    for record in corpus.records() {
        writeln!(output, "trace-id {}", encode_utf8(record.trace_id()))
            .expect("writing to String cannot fail");
        writeln!(output, "origin {}", origin_token(record.origin()))
            .expect("writing to String cannot fail");
        writeln!(output, "source {}", encode_utf8(record.source_locator()))
            .expect("writing to String cannot fail");
        write!(output, "rows").expect("writing to String cannot fail");
        for row in record.input().rows() {
            write!(output, " {:x}", row.value()).expect("writing to String cannot fail");
        }
        output.push('\n');
        writeln!(output, "operations {}", record.operations().len())
            .expect("writing to String cannot fail");
        for operation in record.operations() {
            match operation {
                StateViewOperation::ReadRow { item } => {
                    writeln!(output, "read-row {item}").expect("writing to String cannot fail");
                }
                StateViewOperation::ReadPlane { dimension } => {
                    writeln!(output, "read-plane {dimension}")
                        .expect("writing to String cannot fail");
                }
                StateViewOperation::ReplaceRow { item, value } => {
                    writeln!(output, "replace-row {item} {:x}", value.value())
                        .expect("writing to String cannot fail");
                }
                StateViewOperation::ReplacePlane {
                    dimension,
                    item_mask,
                } => {
                    writeln!(output, "replace-plane {dimension} {item_mask:x}")
                        .expect("writing to String cannot fail");
                }
            }
        }
        output.push_str("end-trace\n");
    }
    output.push_str("end-corpus\n");
    output
}

/// Parses canonical corpus text under explicit caller resource limits.
///
/// # Errors
///
/// Rejects invalid limits, oversized input/counts/metadata, any grammar or
/// canonical-number violation, typed state/program errors, and trailing input.
pub fn parse_view_trace_corpus_text<const ITEMS: usize, const DIMENSIONS: usize>(
    input: &str,
    limits: ViewCorpusTextLimits,
) -> Result<ViewTraceCorpus<ITEMS, DIMENSIONS>, ViewCorpusTextError> {
    if !limits.is_valid() {
        return Err(ViewCorpusTextError::InvalidLimits);
    }
    if input.len() > limits.max_input_bytes {
        return Err(ViewCorpusTextError::InputTooLarge {
            bytes: input.len(),
            maximum: limits.max_input_bytes,
        });
    }
    if !input.ends_with('\n') {
        return Err(ViewCorpusTextError::MissingFinalNewline);
    }
    let mut cursor = LineCursor::new(input);
    cursor.expect_exact(HEADER, "format header")?;

    let shape_line = cursor.next("shape")?;
    let shape = tokens(
        shape_line.text,
        3,
        shape_line.number,
        "shape <items> <dimensions>",
    )?;
    if shape[0] != "shape" {
        return Err(unexpected(shape_line.number, "shape <items> <dimensions>"));
    }
    let items = parse_decimal(shape[1], shape_line.number)?;
    let dimensions = parse_decimal(shape[2], shape_line.number)?;
    if items != ITEMS || dimensions != DIMENSIONS {
        return Err(ViewCorpusTextError::ShapeMismatch {
            items,
            dimensions,
            expected_items: ITEMS,
            expected_dimensions: DIMENSIONS,
        });
    }

    let corpus_id = parse_metadata_line(&mut cursor, "corpus-id", limits.max_metadata_bytes)?;
    let record_count = parse_count_line(&mut cursor, "records")?;
    if record_count > limits.max_records {
        return Err(ViewCorpusTextError::RecordLimit {
            records: record_count,
            maximum: limits.max_records,
        });
    }

    let mut records = Vec::with_capacity(record_count);
    let mut total_operations = 0_usize;
    for _ in 0..record_count {
        let trace_id = parse_metadata_line(&mut cursor, "trace-id", limits.max_metadata_bytes)?;
        let origin_line = cursor.next("origin")?;
        let origin_parts = tokens(origin_line.text, 2, origin_line.number, "origin <kind>")?;
        if origin_parts[0] != "origin" {
            return Err(unexpected(origin_line.number, "origin <kind>"));
        }
        let origin = match origin_parts[1] {
            "synthetic" => ViewTraceOrigin::Synthetic,
            "captured" => ViewTraceOrigin::Captured,
            "transcribed" => ViewTraceOrigin::Transcribed,
            _ => return Err(unexpected(origin_line.number, "origin <kind>")),
        };
        let source = parse_metadata_line(&mut cursor, "source", limits.max_metadata_bytes)?;
        let rows = parse_rows::<ITEMS, DIMENSIONS>(&mut cursor)?;
        let operation_count = parse_count_line(&mut cursor, "operations")?;
        if operation_count > limits.max_operations_per_trace {
            return Err(ViewCorpusTextError::OperationLimit {
                operations: operation_count,
                maximum: limits.max_operations_per_trace,
            });
        }
        total_operations = total_operations.checked_add(operation_count).ok_or(
            ViewCorpusTextError::TotalOperationLimit {
                operations: usize::MAX,
                maximum: limits.max_total_operations,
            },
        )?;
        if total_operations > limits.max_total_operations {
            return Err(ViewCorpusTextError::TotalOperationLimit {
                operations: total_operations,
                maximum: limits.max_total_operations,
            });
        }
        let mut operations = Vec::with_capacity(operation_count);
        for _ in 0..operation_count {
            operations.push(parse_operation::<DIMENSIONS>(&mut cursor)?);
        }
        cursor.expect_exact("end-trace", "end-trace")?;
        records.push(ViewTraceRecord::new(
            trace_id, origin, source, rows, operations,
        )?);
    }
    cursor.expect_exact("end-corpus", "end-corpus")?;
    if let Some(line) = cursor.next_optional() {
        return Err(unexpected(line.number, "end of input"));
    }
    ViewTraceCorpus::new(corpus_id, VIEW_TRACE_CORPUS_SCHEMA_VERSION, records).map_err(Into::into)
}

fn parse_rows<const ITEMS: usize, const DIMENSIONS: usize>(
    cursor: &mut LineCursor<'_>,
) -> Result<StateMatrix<ITEMS, DIMENSIONS>, ViewCorpusTextError> {
    let line = cursor.next("rows")?;
    let parts: Vec<_> = line.text.split_ascii_whitespace().collect();
    if parts.len() != ITEMS.saturating_add(1) || parts.first() != Some(&"rows") {
        return Err(unexpected(line.number, "rows with exact item count"));
    }
    let mut parsed = Vec::with_capacity(ITEMS);
    for value in &parts[1..] {
        let value = parse_hex_number(value, line.number)?;
        parsed.push(
            DimBit::new(value)
                .map_err(|_| ViewCorpusTextError::InvalidState { line: line.number })?,
        );
    }
    let rows: [DimBit<DIMENSIONS>; ITEMS] = parsed
        .try_into()
        .map_err(|_| unexpected(line.number, "rows with exact item count"))?;
    StateMatrix::new(rows).map_err(|_| ViewCorpusTextError::InvalidState { line: line.number })
}

fn parse_operation<const DIMENSIONS: usize>(
    cursor: &mut LineCursor<'_>,
) -> Result<StateViewOperation<DIMENSIONS>, ViewCorpusTextError> {
    let line = cursor.next("operation")?;
    let parts: Vec<_> = line.text.split_ascii_whitespace().collect();
    match parts.as_slice() {
        ["read-row", item] => Ok(StateViewOperation::ReadRow {
            item: parse_decimal(item, line.number)?,
        }),
        ["read-plane", dimension] => Ok(StateViewOperation::ReadPlane {
            dimension: parse_decimal(dimension, line.number)?,
        }),
        ["replace-row", item, value] => Ok(StateViewOperation::ReplaceRow {
            item: parse_decimal(item, line.number)?,
            value: DimBit::new(parse_hex_number(value, line.number)?)
                .map_err(|_| ViewCorpusTextError::InvalidState { line: line.number })?,
        }),
        ["replace-plane", dimension, item_mask] => Ok(StateViewOperation::ReplacePlane {
            dimension: parse_decimal(dimension, line.number)?,
            item_mask: parse_hex_number(item_mask, line.number)?,
        }),
        _ => Err(unexpected(line.number, "canonical operation")),
    }
}

fn parse_metadata_line(
    cursor: &mut LineCursor<'_>,
    label: &'static str,
    maximum: usize,
) -> Result<String, ViewCorpusTextError> {
    let line = cursor.next(label)?;
    let parts = tokens(line.text, 2, line.number, label)?;
    if parts[0] != label {
        return Err(unexpected(line.number, label));
    }
    decode_utf8(parts[1], line.number, maximum)
}

fn parse_count_line(
    cursor: &mut LineCursor<'_>,
    label: &'static str,
) -> Result<usize, ViewCorpusTextError> {
    let line = cursor.next(label)?;
    let parts = tokens(line.text, 2, line.number, label)?;
    if parts[0] != label {
        return Err(unexpected(line.number, label));
    }
    parse_decimal(parts[1], line.number)
}

fn tokens<'a>(
    text: &'a str,
    expected_count: usize,
    line: usize,
    expected: &'static str,
) -> Result<Vec<&'a str>, ViewCorpusTextError> {
    let parts: Vec<_> = text.split_ascii_whitespace().collect();
    if parts.len() == expected_count && parts.join(" ") == text {
        Ok(parts)
    } else {
        Err(unexpected(line, expected))
    }
}

fn parse_decimal(token: &str, line: usize) -> Result<usize, ViewCorpusTextError> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ViewCorpusTextError::InvalidDecimal { line });
    }
    let value = token
        .parse::<usize>()
        .map_err(|_| ViewCorpusTextError::InvalidDecimal { line })?;
    if value.to_string() != token {
        return Err(ViewCorpusTextError::NonCanonicalNumber { line });
    }
    Ok(value)
}

fn parse_hex_number(token: &str, line: usize) -> Result<u128, ViewCorpusTextError> {
    if token.is_empty()
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ViewCorpusTextError::InvalidHex { line });
    }
    let value =
        u128::from_str_radix(token, 16).map_err(|_| ViewCorpusTextError::InvalidHex { line })?;
    if format!("{value:x}") != token {
        return Err(ViewCorpusTextError::NonCanonicalNumber { line });
    }
    Ok(value)
}

fn encode_utf8(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len().saturating_mul(2));
    for byte in value.bytes() {
        write!(encoded, "{byte:02x}").expect("writing to String cannot fail");
    }
    encoded
}

fn decode_utf8(encoded: &str, line: usize, maximum: usize) -> Result<String, ViewCorpusTextError> {
    let decoded_len = encoded.len() / 2;
    if decoded_len > maximum {
        return Err(ViewCorpusTextError::MetadataLimit {
            bytes: decoded_len,
            maximum,
        });
    }
    if encoded.is_empty()
        || !encoded.len().is_multiple_of(2)
        || !encoded
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ViewCorpusTextError::InvalidHex { line });
    }
    let mut decoded = Vec::with_capacity(decoded_len);
    for pair in encoded.as_bytes().chunks_exact(2) {
        let pair = std::str::from_utf8(pair).expect("validated ASCII hex");
        decoded.push(
            u8::from_str_radix(pair, 16).map_err(|_| ViewCorpusTextError::InvalidHex { line })?,
        );
    }
    String::from_utf8(decoded).map_err(|_| ViewCorpusTextError::InvalidMetadataUtf8 { line })
}

const fn origin_token(origin: ViewTraceOrigin) -> &'static str {
    match origin {
        ViewTraceOrigin::Synthetic => "synthetic",
        ViewTraceOrigin::Captured => "captured",
        ViewTraceOrigin::Transcribed => "transcribed",
    }
}

fn unexpected(line: usize, expected: &'static str) -> ViewCorpusTextError {
    ViewCorpusTextError::UnexpectedLine { line, expected }
}

#[derive(Clone, Copy)]
struct NumberedLine<'a> {
    number: usize,
    text: &'a str,
}

struct LineCursor<'a> {
    lines: std::str::Lines<'a>,
    next_number: usize,
}

impl<'a> LineCursor<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            lines: input.lines(),
            next_number: 1,
        }
    }

    fn next(&mut self, expected: &'static str) -> Result<NumberedLine<'a>, ViewCorpusTextError> {
        self.next_optional()
            .ok_or(ViewCorpusTextError::UnexpectedEnd { expected })
    }

    fn next_optional(&mut self) -> Option<NumberedLine<'a>> {
        let text = self.lines.next()?;
        let line = NumberedLine {
            number: self.next_number,
            text,
        };
        self.next_number = self.next_number.saturating_add(1);
        Some(line)
    }

    fn expect_exact(
        &mut self,
        value: &'static str,
        expected: &'static str,
    ) -> Result<(), ViewCorpusTextError> {
        let line = self.next(expected)?;
        if line.text == value {
            Ok(())
        } else {
            Err(unexpected(line.number, expected))
        }
    }
}
