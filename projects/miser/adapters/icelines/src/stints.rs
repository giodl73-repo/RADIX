//! EXP-003: actual pinned normalization, with only final stint capacity changed.
use super::*;
use std::collections::VecDeque;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WindowSample {
    packages: usize,
    resident_windows: usize,
    rows: usize,
    construction: Allocation,
    query_20: Allocation,
    query_checksum: u64,
    normalized_serialization: Allocation,
    normalized_sha256: String,
    stint_capacity_bytes: usize,
    stint_used_bytes: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    first_eight: WindowSample,
    all_75: WindowSample,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    source_revision: String,
    catalog_sha256: String,
    adapter_lock_sha256: String,
    miser_revision: String,
    miser_dirty: bool,
    platform: String,
    rustc: String,
    profile: String,
    pointer_bits: u32,
    allocator: String,
    repetitions: usize,
    parity_packages: usize,
    parity_rows: usize,
    samples: Vec<Sample>,
}

pub(super) fn corpus(root: &Path) -> Result<Vec<SeasonPackage>, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let bytes = fs::read(root.join("catalog.json")).map_err(|e| e.to_string())?;
    if hash(&bytes) != CATALOG_SHA256 {
        return Err("catalog differs from pinned corpus".into());
    }
    let catalog: Catalog = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if catalog.schema_version != 1 || catalog.packages.len() != 75 {
        return Err("expected unchanged 75-package catalog".into());
    }
    catalog
        .packages
        .into_iter()
        .map(|entry| {
            let bytes = fs::read(local_file(&root, &entry.url)?).map_err(|e| e.to_string())?;
            if bytes.len() != entry.bytes || hash(&bytes) != entry.sha256 {
                return Err("package size/hash mismatch".into());
            }
            serde_json::from_slice(&bytes).map_err(|e| e.to_string())
        })
        .collect()
}

fn snapshot(repos: &VecDeque<StatsRepository>) -> Result<Vec<u8>, String> {
    let windows: Vec<_> = repos
        .iter()
        .map(|repo| {
            let mut stats: Vec<_> = repo.iter_stats().collect();
            stats.sort_by_key(|s| (s.player_id, s.season, s.season_type));
            let mut identities: Vec<_> = repo.iter_identities().collect();
            identities.sort_by_key(|i| i.id);
            (identities, stats)
        })
        .collect();
    serde_json::to_vec(&windows).map_err(|e| e.to_string())
}

fn parity(packages: &[SeasonPackage]) -> Result<usize, String> {
    let mut rows = 0;
    for package in packages {
        // Construct both from source; cloning the baseline would hide its capacity.
        let baseline = normalize_with_capacity(package, false)?;
        let candidate = normalize_with_capacity(package, true)?;
        let b: BTreeMap<_, _> = baseline.iter_stats().map(|s| (s.player_id, s)).collect();
        let c: BTreeMap<_, _> = candidate.iter_stats().map(|s| (s.player_id, s)).collect();
        if b != c {
            return Err("full SeasonStats field parity failed".into());
        }
        rows += b.len();
        let b = VecDeque::from([baseline]);
        let c = VecDeque::from([candidate]);
        if snapshot(&b)? != snapshot(&c)? {
            return Err("identity/stats normalized JSON parity failed".into());
        }
    }
    Ok(rows)
}

fn query(repos: &VecDeque<StatsRepository>) -> u64 {
    let mut checksum = 0u64;
    for _ in 0..20 {
        for repo in repos {
            let mut rows: Vec<_> = repo.iter_stats().collect();
            rows.sort_by_key(|r| (std::cmp::Reverse(r.totals.points), r.player_id));
            for row in rows {
                checksum = checksum
                    .wrapping_mul(31)
                    .wrapping_add(u64::from(row.player_id.0));
                for stint in &row.team_stints {
                    checksum = checksum.wrapping_add(u64::from(stint.gp));
                }
            }
        }
    }
    black_box(checksum)
}

fn sample(packages: &[SeasonPackage], tighten: bool) -> Result<WindowSample, String> {
    let (repos, construction) = measured(|| {
        let mut repos = VecDeque::with_capacity(9);
        for package in packages {
            // Stage the replacement while the preceding eight are still live.
            repos.push_back(normalize_with_capacity(black_box(package), tighten)?);
            if repos.len() > 8 {
                repos.pop_front();
            }
        }
        Ok(repos)
    })?;
    let (query_checksum, query_20) = measured(|| Ok(query(&repos)))?;
    let (bytes, normalized_serialization) = measured(|| snapshot(&repos))?;
    let stats: Vec<_> = repos.iter().flat_map(StatsRepository::iter_stats).collect();
    Ok(WindowSample {
        packages: packages.len(),
        resident_windows: repos.len(),
        rows: stats.len(),
        construction,
        query_20,
        query_checksum,
        normalized_serialization,
        normalized_sha256: hash(&bytes),
        stint_capacity_bytes: stats
            .iter()
            .map(|s| s.team_stints.capacity() * size_of::<TeamStint>())
            .sum(),
        stint_used_bytes: stats
            .iter()
            .map(|s| s.team_stints.len() * size_of::<TeamStint>())
            .sum(),
    })
}

fn validate(report: &Report) -> Result<(), String> {
    let hex = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit());
    if report.schema_version != 1
        || report.experiment != "MISER-EXP-003"
        || report.scope != "native-normalized-repository-window-harness"
        || report.source_revision != SOURCE
        || report.catalog_sha256 != CATALOG_SHA256
        || !(2..=10).contains(&report.repetitions)
        || report.parity_packages != 75
        || report.parity_rows != 48674
        || report.samples.len() != report.repetitions * 2
        || !hex(&report.miser_revision, 40)
        || !hex(&report.adapter_lock_sha256, 64)
        || ![32, 64].contains(&report.pointer_bits)
        || report.allocator != "std::alloc::System with requested-byte counters"
        || !report.rustc.starts_with("rustc ")
        || report.platform.is_empty()
        || !["debug", "release"].contains(&report.profile.as_str())
    {
        return Err("invalid stint report identity/counts".into());
    }
    for (round, pair) in report.samples.chunks_exact(2).enumerate() {
        let order = if round % 2 == 0 {
            ["baseline", "tight"]
        } else {
            ["tight", "baseline"]
        };
        for (sample, variant) in pair.iter().zip(order) {
            if sample.variant != variant {
                return Err("variant order mismatch".into());
            }
            for (window, count) in [(&sample.first_eight, 8), (&sample.all_75, 75)] {
                if window.packages != count
                    || window.resident_windows != 8
                    || window.stint_capacity_bytes < window.stint_used_bytes
                    || !hex(&window.normalized_sha256, 64)
                {
                    return Err("invalid resident workload or capacity".into());
                }
                for a in [
                    &window.construction,
                    &window.query_20,
                    &window.normalized_serialization,
                ] {
                    if a.retained_requested_bytes > a.peak_requested_bytes
                        || a.peak_requested_bytes > a.cumulative_requested_bytes
                    {
                        return Err("invalid allocation bounds".into());
                    }
                }
            }
        }
        for (b, c) in [
            (&pair[0].first_eight, &pair[1].first_eight),
            (&pair[0].all_75, &pair[1].all_75),
        ] {
            if b.rows != c.rows
                || b.normalized_sha256 != c.normalized_sha256
                || b.stint_used_bytes != c.stint_used_bytes
                || b.query_checksum != c.query_checksum
            {
                return Err("paired semantic/serialization mismatch".into());
            }
        }
    }
    for sample in &report.samples {
        for (first, current) in [
            (&report.samples[0].first_eight, &sample.first_eight),
            (&report.samples[0].all_75, &sample.all_75),
        ] {
            if first.rows != current.rows
                || first.normalized_sha256 != current.normalized_sha256
                || first.query_checksum != current.query_checksum
                || first.stint_used_bytes != current.stint_used_bytes
            {
                return Err("semantic drift between repetitions".into());
            }
        }
    }
    Ok(())
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-stints" {
        let report = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        validate(&report)?;
        println!(
            "Stint report order, workload, allocation bounds and paired normalized hashes valid."
        );
        return Ok(());
    }
    if args.len() == 3 && args[0] == "__stints" {
        let packages = corpus(Path::new(&args[1]))?;
        let tighten = match args[2].as_str() {
            "baseline" => false,
            "tight" => true,
            _ => return Err("unknown stint variant".into()),
        };
        let sample = Sample {
            variant: args[2].clone(),
            first_eight: sample(&packages[..8], tighten)?,
            all_75: sample(&packages, tighten)?,
        };
        println!("{}", serde_json::to_string(&sample).unwrap());
        return Ok(());
    }
    if args.len() != 4 || args[0] != "stints" {
        return Err("usage: stints CORPUS REPS NEW_REPORT | validate-stints REPORT".into());
    }
    let repetitions: usize = args[2].parse().map_err(|_| "invalid repetitions")?;
    if !(2..=10).contains(&repetitions) {
        return Err("repetitions must be 2..=10".into());
    }
    if Path::new(&args[3]).exists() {
        return Err("output already exists".into());
    }
    let parity_rows = parity(&corpus(Path::new(&args[1]))?)?;
    let mut samples = Vec::new();
    for round in 0..repetitions {
        let order = if round % 2 == 0 {
            ["baseline", "tight"]
        } else {
            ["tight", "baseline"]
        };
        for variant in order {
            let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                .args(["__stints", &args[1], variant])
                .output()
                .map_err(|e| e.to_string())?;
            if !output.status.success() {
                return Err(String::from_utf8_lossy(&output.stderr).into());
            }
            samples.push(serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?);
        }
    }
    let report = Report {
        schema_version: 1,
        experiment: "MISER-EXP-003".into(),
        scope: "native-normalized-repository-window-harness".into(),
        source_revision: SOURCE.into(),
        catalog_sha256: CATALOG_SHA256.into(),
        adapter_lock_sha256: hash(include_bytes!("../Cargo.lock")),
        miser_revision: text_command(&["git", "rev-parse", "HEAD"])?,
        miser_dirty: !text_command(&["git", "status", "--porcelain"])?.is_empty(),
        platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
        rustc: text_command(&["rustc", "--version", "--verbose"])?,
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
        pointer_bits: usize::BITS,
        allocator: "std::alloc::System with requested-byte counters".into(),
        repetitions,
        parity_packages: 75,
        parity_rows,
        samples,
    };
    validate(&report)?;
    fs::write(
        &args[3],
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Full normalized field/JSON parity on {parity_rows} rows; saved {}",
        args[3]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finalization_preserves_full_row_and_json_for_empty_single_and_multiple_stints() {
        for len in [0, 1, 2, 5] {
            let mut stats = SeasonStatsBuilder::new(
                PlayerId(1),
                Season(20252026),
                SeasonType::Regular,
                Position::Center,
            )
            .with_totals(StatTotals::default())
            .add_team_stint(TeamStint {
                team: TeamAbbr("EDM".into()),
                started: None,
                ended: None,
                gp: 0,
                goals: 0,
                assists: 0,
                points: 0,
                goalie: None,
            })
            .try_build()
            .unwrap();
            stats.team_stints = Vec::with_capacity(16);
            for index in 0..len {
                stats.team_stints.push(TeamStint {
                    team: TeamAbbr(format!("T{index}")),
                    started: Some(format!("AAAA-{index}")),
                    ended: None,
                    gp: 0,
                    goals: 0,
                    assists: 0,
                    points: 0,
                    goalie: Some(GoalieStintStats::default()),
                });
            }
            // Clone is only the semantic expected value, never the measured baseline.
            let expected = stats.clone();
            let before = serde_json::to_vec(&stats).unwrap();
            let baseline = finalized(stats, false);
            assert_eq!(baseline.team_stints.capacity(), 16);
            let tight = finalized(baseline, true);
            assert_eq!(tight, expected);
            assert_eq!(serde_json::to_vec(&tight).unwrap(), before);
            assert!(tight.team_stints.capacity() <= 16);
            assert!(tight.team_stints.capacity() >= len);
        }
    }

    fn fixture() -> Report {
        // Fabricated validator fixture, not benchmark evidence.
        let allocation = || Allocation {
            retained_requested_bytes: 10,
            peak_requested_bytes: 20,
            cumulative_requested_bytes: 30,
            allocation_calls: 1,
            elapsed_ns: 1,
        };
        let window = |packages| WindowSample {
            packages,
            resident_windows: 8,
            rows: 1,
            construction: allocation(),
            query_20: allocation(),
            query_checksum: 7,
            normalized_serialization: allocation(),
            normalized_sha256: "a".repeat(64),
            stint_capacity_bytes: 112,
            stint_used_bytes: 112,
        };
        Report {
            schema_version: 1,
            experiment: "MISER-EXP-003".into(),
            scope: "native-normalized-repository-window-harness".into(),
            source_revision: SOURCE.into(),
            catalog_sha256: CATALOG_SHA256.into(),
            adapter_lock_sha256: "b".repeat(64),
            miser_revision: "c".repeat(40),
            miser_dirty: false,
            platform: "fixture".into(),
            rustc: "rustc fixture".into(),
            profile: "release".into(),
            pointer_bits: 64,
            allocator: "std::alloc::System with requested-byte counters".into(),
            repetitions: 2,
            parity_packages: 75,
            parity_rows: 48674,
            samples: ["baseline", "tight", "tight", "baseline"]
                .into_iter()
                .map(|variant| Sample {
                    variant: variant.into(),
                    first_eight: window(8),
                    all_75: window(75),
                })
                .collect(),
        }
    }

    #[test]
    fn reject_corrupt_order_workload_bounds_and_semantic_drift_without_requiring_a_win() {
        assert!(validate(&fixture()).is_ok());
        let mut r = fixture();
        r.samples.swap(0, 1);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[0].all_75.packages = 74;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[0]
            .first_eight
            .construction
            .retained_requested_bytes = 21;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].all_75.normalized_sha256 = "d".repeat(64);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].all_75.query_checksum = 8;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[2].all_75.query_checksum = 8;
        r.samples[3].all_75.query_checksum = 8;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1]
            .first_eight
            .construction
            .retained_requested_bytes = 15;
        assert!(validate(&r).is_ok());
    }
}
