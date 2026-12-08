//! Safe representations for MISER's synthetic sparse-payload experiment.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub rows: u32,
    pub seed: u64,
    /// Zero disables the payload; one makes every row contain it.
    pub goalie_every: u32,
    pub report_every: u32,
}

impl Config {
    pub fn validate(self) -> Result<(), String> {
        if self.rows > 1_000_000 {
            return Err("rows must be <= 1000000".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalRow {
    pub id: u32,
    pub points: u32,
    pub goalie: Option<[u32; 24]>,
    pub report: Option<[u64; 24]>,
}

fn present(id: u32, every: u32) -> bool {
    every != 0 && id.is_multiple_of(every)
}

pub fn generated_row(id: u32, config: Config) -> LogicalRow {
    let value = config.seed.wrapping_add(u64::from(id).wrapping_mul(7919));
    LogicalRow {
        id,
        points: (value % 200) as u32,
        goalie: present(id, config.goalie_every)
            .then(|| std::array::from_fn(|n| value.wrapping_add(n as u64) as u32)),
        report: present(id, config.report_every)
            .then(|| std::array::from_fn(|n| value.wrapping_mul(n as u64 + 1))),
    }
}

pub struct InlineStore(Vec<LogicalRow>);

#[derive(Clone, Copy)]
struct CompactRow {
    id: u32,
    points: u32,
    goalie: Option<NonZeroU32>,
    report: Option<NonZeroU32>,
}

pub struct SparseStore {
    rows: Vec<CompactRow>,
    goalies: Vec<[u32; 24]>,
    reports: Vec<[u64; 24]>,
}

pub trait Store {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn row(&self, index: usize) -> Option<LogicalRow>;
}

impl InlineStore {
    pub fn build(config: Config) -> Result<Self, String> {
        config.validate()?;
        let mut rows = Vec::with_capacity(config.rows as usize);
        for id in 0..config.rows {
            rows.push(generated_row(id, config));
        }
        Ok(Self(rows))
    }
}

impl Store for InlineStore {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn row(&self, index: usize) -> Option<LogicalRow> {
        self.0.get(index).cloned()
    }
}

fn count(rows: u32, every: u32) -> usize {
    if rows == 0 || every == 0 {
        0
    } else {
        ((rows - 1) / every + 1) as usize
    }
}

fn slot(len: usize) -> NonZeroU32 {
    // Validated maximum row count ensures this conversion cannot overflow.
    NonZeroU32::new(u32::try_from(len + 1).expect("validated slot range")).unwrap()
}

impl SparseStore {
    pub fn build(config: Config) -> Result<Self, String> {
        config.validate()?;
        let mut store = Self {
            rows: Vec::with_capacity(config.rows as usize),
            goalies: Vec::with_capacity(count(config.rows, config.goalie_every)),
            reports: Vec::with_capacity(count(config.rows, config.report_every)),
        };
        for id in 0..config.rows {
            let row = generated_row(id, config);
            let goalie = row.goalie.map(|payload| {
                let index = slot(store.goalies.len());
                store.goalies.push(payload);
                index
            });
            let report = row.report.map(|payload| {
                let index = slot(store.reports.len());
                store.reports.push(payload);
                index
            });
            store.rows.push(CompactRow {
                id,
                points: row.points,
                goalie,
                report,
            });
        }
        Ok(store)
    }
}

impl Store for SparseStore {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, index: usize) -> Option<LogicalRow> {
        let row = self.rows.get(index)?;
        Some(LogicalRow {
            id: row.id,
            points: row.points,
            goalie: row.goalie.map(|i| self.goalies[i.get() as usize - 1]),
            report: row.report.map(|i| self.reports[i.get() as usize - 1]),
        })
    }
}

/// A deterministic non-cryptographic fingerprint including presence and every value.
/// Equality tests, rather than this digest alone, establish semantic parity.
pub fn digest(store: &impl Store) -> u64 {
    let mut state = 0xcbf29ce484222325u64;
    let mut feed = |value: u64| {
        state = (state ^ value).wrapping_mul(0x100000001b3);
    };
    feed(store.len() as u64);
    for index in 0..store.len() {
        let row = store.row(index).unwrap();
        feed(u64::from(row.id));
        feed(u64::from(row.points));
        feed(u64::from(row.goalie.is_some()));
        if let Some(values) = row.goalie {
            for value in values {
                feed(u64::from(value));
            }
        }
        feed(u64::from(row.report.is_some()));
        if let Some(values) = row.report {
            for value in values {
                feed(value);
            }
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn representations_preserve_every_field() {
        for rows in [0, 1, 2, 7, 101] {
            for seed in [0, 42, u64::MAX] {
                for goalie_every in [0, 1, 3, 20] {
                    for report_every in [0, 1, 5, 10] {
                        let config = Config {
                            rows,
                            seed,
                            goalie_every,
                            report_every,
                        };
                        let baseline = InlineStore::build(config).unwrap();
                        let sparse = SparseStore::build(config).unwrap();
                        assert_eq!(baseline.len(), sparse.len());
                        for i in 0..rows as usize {
                            assert_eq!(baseline.row(i), sparse.row(i));
                            assert_eq!(baseline.row(i), Some(generated_row(i as u32, config)));
                        }
                        assert_eq!(baseline.row(rows as usize), None);
                        assert_eq!(sparse.row(rows as usize), None);
                        assert_eq!(digest(&baseline), digest(&sparse));
                    }
                }
            }
        }
    }

    #[test]
    fn missing_is_distinct_from_present_zero() {
        let config = Config {
            rows: 1,
            seed: 0,
            goalie_every: 1,
            report_every: 1,
        };
        let present = SparseStore::build(config).unwrap();
        let missing = SparseStore::build(Config {
            goalie_every: 0,
            report_every: 0,
            ..config
        })
        .unwrap();
        assert_ne!(present.row(0), missing.row(0));
        assert_ne!(digest(&present), digest(&missing));
    }

    #[test]
    fn excessive_rows_rejected_before_allocation() {
        let config = Config {
            rows: 1_000_001,
            seed: 0,
            goalie_every: 1,
            report_every: 1,
        };
        assert!(InlineStore::build(config).is_err());
        assert!(SparseStore::build(config).is_err());
    }
}
