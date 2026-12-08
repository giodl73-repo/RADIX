//! Instrumented hallmark search and sorting algorithms.
//!
//! Counts are symbolic model events, not elapsed time, energy, or device
//! measurements. Binary and Squarebit cells remain separate columns.

use crate::DimBit;
use std::cmp::Ordering;

/// Storage representation assumed when reading one two-coordinate symbol.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SymbolStorage {
    /// Two separately loaded ordinary binary cells.
    SeparateBinary,
    /// Two ordinary binary cells fetched by one packed load.
    PackedBinary,
    /// One ideal Squarebit cell fetched by one load.
    IdealSquarebit,
}

/// Digit representation for stable LSD radix sorting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RadixModel {
    /// One-bit digits in ordinary binary cells.
    BinaryRadix2,
    /// Conventional packed two-bit digits.
    PackedRadix4,
    /// Two-bit digits in ideal Squarebit cells.
    IdealSquarebitRadix4,
    /// Conventional packed four-bit digits with sixteen counters.
    PackedRadix16,
}

/// Unweighted vector of logical, movement, and representation work.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AlgorithmCost {
    /// Full algorithm passes over the input.
    pub passes: u64,
    /// Search positions examined.
    pub probes: u64,
    /// Logical comparisons.
    pub comparisons: u64,
    /// Data-dependent control decisions.
    pub branches: u64,
    /// Logical records read.
    pub record_reads: u64,
    /// Logical records written.
    pub record_writes: u64,
    /// Four-state symbols read.
    pub symbol_reads: u64,
    /// Information bits represented by symbol reads.
    pub logical_bits_read: u64,
    /// Radix digits extracted.
    pub digit_reads: u64,
    /// Abstract load operations.
    pub loads: u64,
    /// Ordinary binary cells addressed.
    pub binary_cells_addressed: u64,
    /// Ideal Squarebit cells addressed.
    pub square_cells_addressed: u64,
    /// Other declared primitive operations.
    pub primitive_ops: u64,
    /// Peak auxiliary records or counters.
    pub peak_auxiliary_units: u64,
}

impl AlgorithmCost {
    fn read_symbol(&mut self, storage: SymbolStorage) {
        self.record_reads += 1;
        self.symbol_reads += 1;
        self.logical_bits_read += 2;
        match storage {
            SymbolStorage::SeparateBinary => {
                self.loads += 2;
                self.binary_cells_addressed += 2;
            }
            SymbolStorage::PackedBinary => {
                self.loads += 1;
                self.binary_cells_addressed += 2;
            }
            SymbolStorage::IdealSquarebit => {
                self.loads += 1;
                self.square_cells_addressed += 1;
            }
        }
    }

    fn read_digit(&mut self, model: RadixModel) {
        self.record_reads += 1;
        self.digit_reads += 1;
        self.loads += 1;
        match model {
            RadixModel::BinaryRadix2 => self.binary_cells_addressed += 1,
            RadixModel::PackedRadix4 => self.binary_cells_addressed += 2,
            RadixModel::IdealSquarebitRadix4 => self.square_cells_addressed += 1,
            RadixModel::PackedRadix16 => self.binary_cells_addressed += 4,
        }
    }
}

/// Search result paired with its symbolic work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchOutcome {
    /// Matching index, if one was found.
    pub index: Option<usize>,
    /// Work charged under the declared representation.
    pub cost: AlgorithmCost,
}

/// Performs equality-based linear search over four-state symbols.
#[must_use]
pub fn linear_search(
    values: &[DimBit<2>],
    target: DimBit<2>,
    storage: SymbolStorage,
) -> SearchOutcome {
    let mut cost = AlgorithmCost::default();
    for (index, value) in values.iter().enumerate() {
        cost.probes += 1;
        cost.comparisons += 1;
        cost.branches += 1;
        cost.read_symbol(storage);
        if *value == target {
            return SearchOutcome {
                index: Some(index),
                cost,
            };
        }
    }
    SearchOutcome { index: None, cost }
}

/// Performs binary search under packed order `00 < 10 < 01 < 11`.
///
/// This total order is imposed for the algorithm and is not the Boolean
/// lattice's partial order.
#[must_use]
pub fn binary_search(
    values: &[DimBit<2>],
    target: DimBit<2>,
    storage: SymbolStorage,
) -> SearchOutcome {
    let mut left = 0;
    let mut right = values.len();
    let mut cost = AlgorithmCost::default();

    while left < right {
        let middle = left + (right - left) / 2;
        cost.probes += 1;
        cost.comparisons += 1;
        cost.branches += 1;
        cost.read_symbol(storage);
        match values[middle].value().cmp(&target.value()) {
            Ordering::Less => left = middle + 1,
            Ordering::Greater => right = middle,
            Ordering::Equal => {
                return SearchOutcome {
                    index: Some(middle),
                    cost,
                };
            }
        }
    }
    SearchOutcome { index: None, cost }
}

/// Performs stable insertion sort under packed symbol order.
#[must_use]
pub fn insertion_sort(values: &mut [DimBit<2>], storage: SymbolStorage) -> AlgorithmCost {
    let mut cost = AlgorithmCost {
        passes: u64::from(!values.is_empty()),
        ..AlgorithmCost::default()
    };

    for index in 1..values.len() {
        let key = values[index];
        cost.read_symbol(storage);
        let mut position = index;

        while position > 0 {
            cost.read_symbol(storage);
            cost.comparisons += 1;
            cost.branches += 1;
            if values[position - 1] <= key {
                break;
            }
            values[position] = values[position - 1];
            cost.record_writes += 1;
            position -= 1;
        }
        values[position] = key;
        cost.record_writes += 1;
    }
    cost
}

/// Performs stable least-significant-digit radix sort over sixteen-bit keys.
#[must_use]
pub fn radix_sort_u16(values: &mut [u16], model: RadixModel) -> AlgorithmCost {
    let digit_width = digit_width(model);
    let radix = 1_usize << digit_width;
    let mask = (1_u16 << digit_width) - 1;
    let mut scratch = vec![0_u16; values.len()];
    let mut cost = AlgorithmCost {
        peak_auxiliary_units: value_count(values) + usize_count(radix),
        ..AlgorithmCost::default()
    };

    for shift in (0..u16::BITS).step_by(digit_width) {
        cost.passes += 1;
        let mut counts = vec![0_usize; radix];
        for &value in values.iter() {
            cost.read_digit(model);
            let digit = usize::from((value >> shift) & mask);
            counts[digit] += 1;
            cost.primitive_ops += 2;
        }

        let mut offset = 0;
        for count in &mut counts {
            let next = offset + *count;
            *count = offset;
            offset = next;
            cost.primitive_ops += 2;
        }

        for &value in values.iter() {
            cost.read_digit(model);
            let digit = usize::from((value >> shift) & mask);
            scratch[counts[digit]] = value;
            counts[digit] += 1;
            cost.record_writes += 1;
            cost.primitive_ops += 3;
        }

        values.copy_from_slice(&scratch);
        cost.record_reads += value_count(values);
        cost.record_writes += value_count(values);
    }
    cost
}

const fn digit_width(model: RadixModel) -> usize {
    match model {
        RadixModel::BinaryRadix2 => 1,
        RadixModel::PackedRadix4 | RadixModel::IdealSquarebitRadix4 => 2,
        RadixModel::PackedRadix16 => 4,
    }
}

fn value_count<T>(values: &[T]) -> u64 {
    usize_count(values.len())
}

fn usize_count(value: usize) -> u64 {
    u64::try_from(value).expect("usize fits in the experiment counter")
}
