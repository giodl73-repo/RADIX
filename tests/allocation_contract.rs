//! Fresh-process calibration avoids interference from the parallel test harness.
use miser::{Config, LogicalRow};
use serde_json::Value;
use std::{mem::size_of, process::Command};

#[test]
fn actual_allocation_counters_match_owned_buffers() {
    for rows in [0u32, 1, 101] {
        for (goalie_every, report_every) in [(0, 0), (20, 10), (1, 1)] {
            let config = Config {
                rows,
                seed: 42,
                goalie_every,
                report_every,
            };
            for variant in ["inline", "sparse"] {
                let output = Command::new(env!("CARGO_BIN_EXE_miser"))
                    .args([
                        "__measure",
                        variant,
                        &serde_json::to_string(&config).unwrap(),
                    ])
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let value: Value = serde_json::from_slice(&output.stdout).unwrap();
                let count = |every| {
                    if rows == 0 || every == 0 {
                        0
                    } else {
                        (rows - 1) / every + 1
                    }
                };
                let (bytes, calls) = if variant == "inline" {
                    (
                        u64::from(rows) * size_of::<LogicalRow>() as u64,
                        u64::from(rows > 0),
                    )
                } else {
                    // CompactRow owns four 32-bit words (two niche-optimized slots).
                    (
                        u64::from(rows) * 16
                            + u64::from(count(goalie_every)) * 96
                            + u64::from(count(report_every)) * 192,
                        u64::from(rows > 0)
                            + u64::from(count(goalie_every) > 0)
                            + u64::from(count(report_every) > 0),
                    )
                };
                assert_eq!(value["retained_requested_bytes"], bytes);
                assert_eq!(value["peak_requested_bytes"], bytes);
                assert_eq!(value["cumulative_requested_bytes"], bytes);
                assert_eq!(value["allocation_calls"], calls);
            }
        }
    }
}

#[test]
fn malformed_cli_and_oversized_workloads_fail() {
    for args in [
        vec!["bench"],
        vec!["__measure", "unknown", "{}"],
        vec![
            "__measure",
            "inline",
            r#"{"rows":1000001,"seed":0,"goalie_every":1,"report_every":1}"#,
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_miser"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
}
