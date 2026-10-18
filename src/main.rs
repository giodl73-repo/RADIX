mod allocator;
mod repository;

use miser::{Config, InlineStore, SparseStore, Store, digest};
use serde::{Deserialize, Serialize};
use std::{env, fs, hint::black_box, path::Path, process::Command, time::Instant};

#[global_allocator]
static ALLOCATOR: allocator::MeasuredSystem = allocator::MeasuredSystem;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    retained_requested_bytes: u64,
    peak_requested_bytes: u64,
    allocation_calls: u64,
    cumulative_requested_bytes: u64,
    construction_ns: u64,
    query_ns: u64,
    digest: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    config: Config,
    repetitions: u32,
    source_revision: String,
    source_dirty: bool,
    rustc: String,
    platform: String,
    pointer_bits: u32,
    profile: String,
    allocator: String,
    samples: Vec<Sample>,
}

fn measure<S: Store>(
    variant: &str,
    build: impl FnOnce() -> Result<S, String>,
) -> Result<Sample, String> {
    // Warm timer implementation before entering the allocation scope.
    black_box(Instant::now());
    let scope = allocator::Scope::start();
    let start = Instant::now();
    let store = black_box(build()?);
    let construction_ns = start
        .elapsed()
        .as_nanos()
        .try_into()
        .map_err(|_| "timer overflow")?;
    let (
        retained_requested_bytes,
        peak_requested_bytes,
        allocation_calls,
        cumulative_requested_bytes,
    ) = scope.finish();
    let start = Instant::now();
    let fingerprint = black_box(digest(black_box(&store)));
    let query_ns = start
        .elapsed()
        .as_nanos()
        .try_into()
        .map_err(|_| "timer overflow")?;
    // Keep the store alive through the measured query and counter capture.
    black_box(&store);
    Ok(Sample {
        variant: variant.into(),
        retained_requested_bytes,
        peak_requested_bytes,
        allocation_calls,
        cumulative_requested_bytes,
        construction_ns,
        query_ns,
        digest: fingerprint,
    })
}

fn command_text(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().into())
}

fn parse<T: std::str::FromStr>(args: &[String], index: usize, name: &str) -> Result<T, String> {
    args.get(index)
        .ok_or_else(|| format!("missing {name}"))?
        .parse()
        .map_err(|_| format!("invalid {name}"))
}

fn validate_report(report: &Report) -> Result<(), String> {
    report.config.validate()?;
    if report.schema_version != 1
        || report.experiment != "MISER-EXP-001"
        || report.scope != "synthetic-native-requested-allocation"
        || report.allocator != "std::alloc::System with requested-byte counters"
        || ![32, 64].contains(&report.pointer_bits)
        || !["debug", "release"].contains(&report.profile.as_str())
        || report.source_revision.len() != 40
        || !report
            .source_revision
            .bytes()
            .all(|c| c.is_ascii_hexdigit())
        || report.rustc.is_empty()
        || report.platform.is_empty()
        || !(2..=20).contains(&report.repetitions)
        || report.samples.len() != report.repetitions as usize * 2
    {
        return Err("invalid report identity, provenance, or sample count".into());
    }
    let baseline = InlineStore::build(report.config)?;
    let candidate = SparseStore::build(report.config)?;
    for index in 0..baseline.len() {
        if baseline.row(index) != candidate.row(index) {
            return Err("row parity failed".into());
        }
    }
    let expected = digest(&baseline);
    for (round, pair) in report.samples.chunks_exact(2).enumerate() {
        let order = if round % 2 == 0 {
            ["inline", "sparse"]
        } else {
            ["sparse", "inline"]
        };
        for (sample, variant) in pair.iter().zip(order) {
            if sample.variant != variant
                || sample.digest != expected
                || sample.peak_requested_bytes < sample.retained_requested_bytes
                || sample.cumulative_requested_bytes < sample.peak_requested_bytes
            {
                return Err("sample order, semantic digest, or allocation bounds invalid".into());
            }
        }
    }
    Ok(())
}

fn bench(config: Config, repetitions: u32, output: &Path) -> Result<(), String> {
    config.validate()?;
    if !(2..=20).contains(&repetitions) {
        return Err("repetitions must be 2..=20".into());
    }
    if output.exists() {
        return Err("output already exists; choose a new evidence path".into());
    }
    let source_revision = command_text("git", &["rev-parse", "HEAD"])?;
    let source_dirty = !command_text("git", &["status", "--porcelain"])?.is_empty();
    let mut samples = Vec::new();
    for round in 0..repetitions {
        let order = if round % 2 == 0 {
            ["inline", "sparse"]
        } else {
            ["sparse", "inline"]
        };
        for variant in order {
            let child = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                .args([
                    "__measure",
                    variant,
                    &serde_json::to_string(&config).unwrap(),
                ])
                .output()
                .map_err(|e| e.to_string())?;
            if !child.status.success() {
                return Err(String::from_utf8_lossy(&child.stderr).into());
            }
            samples.push(serde_json::from_slice(&child.stdout).map_err(|e| e.to_string())?);
        }
    }
    let report = Report {
        schema_version: 1,
        experiment: "MISER-EXP-001".into(),
        scope: "synthetic-native-requested-allocation".into(),
        config,
        repetitions,
        source_revision,
        source_dirty,
        rustc: command_text("rustc", &["--version", "--verbose"])?,
        platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
        pointer_bits: usize::BITS,
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
        allocator: "std::alloc::System with requested-byte counters".into(),
        samples,
    };
    validate_report(&report)?;
    fs::write(
        output,
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    for variant in ["inline", "sparse"] {
        let mut bytes: Vec<_> = report
            .samples
            .iter()
            .filter(|s| s.variant == variant)
            .map(|s| s.retained_requested_bytes)
            .collect();
        bytes.sort_unstable();
        println!(
            "{variant}: upper median retained requested bytes = {}",
            bytes[bytes.len() / 2]
        );
    }
    println!(
        "Saved {} (synthetic native allocation evidence only)",
        output.display()
    );
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("bench") if args.len() == 7 => bench(Config {
            rows: parse(args, 1, "rows")?, seed: parse(args, 2, "seed")?,
            goalie_every: parse(args, 3, "goalie_every")?, report_every: parse(args, 4, "report_every")?,
        }, parse(args, 5, "repetitions")?, Path::new(&args[6])),
        Some("__measure") if args.len() == 3 => {
            let config: Config = serde_json::from_str(&args[2]).map_err(|e| e.to_string())?;
            let sample = match args[1].as_str() {
                "inline" => measure("inline", || InlineStore::build(config))?,
                "sparse" => measure("sparse", || SparseStore::build(config))?,
                _ => return Err("unknown variant".into()),
            };
            println!("{}", serde_json::to_string(&sample).unwrap());
            Ok(())
        }
        Some("validate-report") if args.len() == 2 => {
            let report = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            validate_report(&report)?;
            println!("Report structure and semantic parity valid; measurements are not independently attested.");
            Ok(())
        }
        Some("check") if args.len() == 2 => repository::check(Path::new(&args[1])),
        Some("tracker") if args.len() == 3 && args[1] == "--write" => repository::write_tracker(Path::new(&args[2])),
        _ => Err("usage: miser check ROOT | tracker --write ROOT | bench ROWS SEED GOALIE_EVERY REPORT_EVERY REPS OUTPUT.json | validate-report FILE".into()),
    }
}

fn main() {
    if let Err(error) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("miser: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Report {
        let config = Config {
            rows: 7,
            seed: 42,
            goalie_every: 3,
            report_every: 2,
        };
        let fingerprint = digest(&InlineStore::build(config).unwrap());
        Report {
            schema_version: 1,
            experiment: "MISER-EXP-001".into(),
            scope: "synthetic-native-requested-allocation".into(),
            config,
            repetitions: 2,
            source_revision: "a".repeat(40),
            source_dirty: false,
            rustc: "fixture".into(),
            platform: "fixture".into(),
            pointer_bits: 64,
            profile: "release".into(),
            allocator: "std::alloc::System with requested-byte counters".into(),
            // Fabricated validator fixture, never benchmark evidence.
            samples: ["inline", "sparse", "sparse", "inline"]
                .into_iter()
                .map(|variant| Sample {
                    variant: variant.into(),
                    retained_requested_bytes: 10,
                    peak_requested_bytes: 10,
                    allocation_calls: 1,
                    cumulative_requested_bytes: 10,
                    construction_ns: 1,
                    query_ns: 1,
                    digest: fingerprint,
                })
                .collect(),
        }
    }

    #[test]
    fn report_rejects_semantic_order_count_and_bounds_corruption() {
        assert!(validate_report(&fixture()).is_ok());
        let mut report = fixture();
        report.samples[0].digest ^= 1;
        assert!(validate_report(&report).is_err());
        let mut report = fixture();
        report.samples.swap(0, 1);
        assert!(validate_report(&report).is_err());
        let mut report = fixture();
        report.samples.pop();
        assert!(validate_report(&report).is_err());
        let mut report = fixture();
        report.samples[0].retained_requested_bytes = 11;
        assert!(validate_report(&report).is_err());
        let mut report = fixture();
        report.scope = "whole-browser".into();
        assert!(validate_report(&report).is_err());
    }
}
