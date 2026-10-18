//! EXP-007: common borrowed reads over the mutable dense ownership prototype.
use super::*;
use lifecycle::{Mutable, MutableInline, MutableSparse};
use std::io::Write;

fn add(store: &mut impl Mutable, rows: &[SeasonStats]) -> Result<(), String> {
    for row in rows {
        store.upsert(row.clone())?;
    }
    Ok(())
}
fn evicted_window(rows: &[SeasonStats]) -> (Season, SeasonType) {
    (rows[0].season, rows[0].season_type)
}
fn churn<S: Mutable + Default>(base: &[SeasonStats], cached: &[SeasonStats]) -> Result<S, String> {
    let mut store = S::default();
    add(&mut store, base)?;
    add(&mut store, cached)?;
    for row in cached.iter().step_by(7) {
        store.remove(&key(row));
    }
    add(&mut store, cached)?;
    store.evict(evicted_window(cached));
    add(&mut store, cached)?;
    Ok(store)
}
fn borrowed_walk(store: &impl Mutable, keys: &[Key]) -> Result<u64, String> {
    let mut checksum = 0u64;
    for key in keys {
        let r = store.borrow(key).ok_or("borrowed lookup missing")?.full();
        // Full() builds references on the stack, never an owned SeasonStats.
        checksum = checksum
            .wrapping_mul(31)
            .wrapping_add(u64::from(r.player_id.0));
        for present in [
            r.realtime.is_some(),
            r.advanced.is_some(),
            r.goalie.is_some(),
            r.time_on_ice.is_some(),
            r.goals_for_against.is_some(),
            r.goalie_advanced.is_some(),
            r.goalie_saves_by_strength.is_some(),
            r.goalie_bios.is_some(),
        ] {
            checksum = checksum.wrapping_mul(31).wrapping_add(u64::from(present));
        }
    }
    Ok(black_box(checksum))
}
fn check(a: &MutableInline, b: &MutableSparse) -> Result<(), String> {
    a.validate()?;
    b.validate()?;
    if lifecycle::snapshot(a)? != lifecycle::snapshot(b)? {
        return Err("mutable full snapshot mismatch".into());
    }
    let mut keys: Vec<_> = a.rows.iter().map(key).collect();
    keys.sort();
    for row in &a.rows {
        for borrowed in [a.borrow(&key(row)), b.borrow(&key(row))] {
            let full = borrowed.ok_or("borrow missing after mutation")?.full();
            if full.materialize() != *row
                || serde_json::to_vec(&full).map_err(|e| e.to_string())?
                    != serde_json::to_vec(row).map_err(|e| e.to_string())?
            {
                return Err("mutable borrowed field/JSON mismatch".into());
            }
        }
    }
    for reports in [false, true] {
        let direct = access::projections(&keys, |k| &a.rows[a.index[k]], reports)?;
        for actual in [
            access::projections(&keys, |k| a.borrow(k).unwrap(), reports)?,
            access::projections(&keys, |k| b.lookup(k).unwrap(), reports)?,
            access::projections(&keys, |k| b.borrow(k).unwrap(), reports)?,
        ] {
            if actual != direct {
                return Err("mutable borrowed sorted projection mismatch".into());
            }
        }
    }
    Ok(())
}
fn transitions(base: &[SeasonStats], cached: &[SeasonStats]) -> Result<(), String> {
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    add(&mut a, base)?;
    add(&mut b, base)?;
    check(&a, &b)?;
    add(&mut a, cached)?;
    add(&mut b, cached)?;
    check(&a, &b)?;
    for row in cached.iter().step_by(7) {
        a.remove(&key(row));
        b.remove(&key(row));
        if a.borrow(&key(row)).is_some() || b.borrow(&key(row)).is_some() {
            return Err("removed key still borrowable".into());
        }
    }
    check(&a, &b)?;
    add(&mut a, cached)?;
    add(&mut b, cached)?;
    check(&a, &b)?;
    let window = evicted_window(cached);
    a.evict(window);
    b.evict(window);
    for row in cached
        .iter()
        .filter(|r| (r.season, r.season_type) == window)
    {
        if a.borrow(&key(row)).is_some() || b.borrow(&key(row)).is_some() {
            return Err("evicted key still borrowable".into());
        }
    }
    check(&a, &b)?;
    add(&mut a, cached)?;
    add(&mut b, cached)?;
    check(&a, &b)?;
    Ok(())
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    rows: usize,
    construction_and_churn: Allocation,
    borrowed_walk: Allocation,
    borrowed_checksum: u64,
    normalized_sha256: String,
    queries: Vec<access::QuerySample>,
}
fn sample(args: &[String]) -> Result<Sample, String> {
    let base = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "base",
    )?;
    let cached = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "cached-reports",
    )?;
    let keys: Vec<_> = cached.iter().map(key).collect();
    let variant = &args[4];
    let (construction_and_churn, borrowed_walk, borrowed_checksum, queries, bytes) =
        match variant.as_str() {
            "inline-direct" => {
                let (store, construction) = measured(|| churn::<MutableInline>(&base, &cached))?;
                store.validate()?;
                let (checksum, walk) = measured(|| borrowed_walk(&store, &keys))?;
                let queries = access::measure_queries(&keys, |k| &store.rows[store.index[k]])?;
                (
                    construction,
                    walk,
                    checksum,
                    queries,
                    lifecycle::snapshot(&store)?,
                )
            }
            "mutable-eager" | "mutable-lazy" => {
                let (store, construction) = measured(|| churn::<MutableSparse>(&base, &cached))?;
                store.validate()?;
                let (checksum, walk) = measured(|| borrowed_walk(&store, &keys))?;
                let queries = if variant == "mutable-eager" {
                    access::measure_queries(&keys, |k| store.lookup(k).unwrap())?
                } else {
                    access::measure_queries(&keys, |k| store.borrow(k).unwrap())?
                };
                (
                    construction,
                    walk,
                    checksum,
                    queries,
                    lifecycle::snapshot(&store)?,
                )
            }
            _ => return Err("unknown mutable read variant".into()),
        };
    Ok(Sample {
        variant: variant.clone(),
        rows: cached.len(),
        construction_and_churn,
        borrowed_walk,
        borrowed_checksum,
        queries,
        normalized_sha256: hash(&bytes),
    })
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    source_revision: String,
    catalog_sha256: String,
    rt_sha256: String,
    toi_sha256: String,
    realtime_season_context: String,
    adapter_lock_sha256: String,
    miser_revision: String,
    miser_dirty: bool,
    rustc: String,
    platform: String,
    profile: String,
    pointer_bits: u32,
    allocator: String,
    repetitions: usize,
    lifecycle_parity_rows: usize,
    cached_transition_states: usize,
    direct_handle_bytes: usize,
    eager_handle_bytes: usize,
    common_handle_bytes: usize,
    samples: Vec<Sample>,
}
fn validate(r: &Report) -> Result<(), String> {
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    if r.schema_version != 1
        || r.experiment != "MISER-EXP-007"
        || r.scope != "native-common-borrowed-api-mutable-store"
        || r.source_revision != SOURCE
        || r.catalog_sha256 != CATALOG_SHA256
        || r.rt_sha256 != access::RT_SHA
        || r.toi_sha256 != access::TOI_SHA
        || r.realtime_season_context
            != "20252026 regular supplied by cache path; rows contain no seasonId"
        || !hex(&r.adapter_lock_sha256, 64)
        || !hex(&r.miser_revision, 40)
        || !r.rustc.starts_with("rustc ")
        || r.platform.is_empty()
        || !["debug", "release"].contains(&r.profile.as_str())
        || ![32, 64].contains(&r.pointer_bits)
        || r.allocator != "std::alloc::System with requested-byte counters"
        || !(2..=10).contains(&r.repetitions)
        || r.samples.len() != r.repetitions * 3
        || r.lifecycle_parity_rows != 48674
        || r.cached_transition_states != 6
        || [
            r.direct_handle_bytes,
            r.eager_handle_bytes,
            r.common_handle_bytes,
        ]
        .contains(&0)
    {
        return Err("invalid mutable read provenance/workload".into());
    }
    let first = &r.samples[0];
    for (round, triplet) in r.samples.chunks_exact(3).enumerate() {
        let order = if round % 2 == 0 {
            ["inline-direct", "mutable-eager", "mutable-lazy"]
        } else {
            ["mutable-lazy", "mutable-eager", "inline-direct"]
        };
        for (s, variant) in triplet.iter().zip(order) {
            let a = &s.construction_and_churn;
            let walk = &s.borrowed_walk;
            if s.variant != variant
                || s.rows != 6304
                || !hex(&s.normalized_sha256, 64)
                || s.normalized_sha256 != first.normalized_sha256
                || s.borrowed_checksum != first.borrowed_checksum
                || s.queries.len() != 2
                || a.retained_requested_bytes > a.peak_requested_bytes
                || a.peak_requested_bytes > a.cumulative_requested_bytes
                || walk.retained_requested_bytes != 0
                || walk.peak_requested_bytes != 0
                || walk.allocation_calls != 0
                || walk.cumulative_requested_bytes != 0
            {
                return Err("mutable read order, full semantics, allocation bounds or zero-allocation borrow failure".into());
            }
            for (i, q) in s.queries.iter().enumerate() {
                let expected = &first.queries[i];
                let a = &q.allocation;
                if q.profile != ["hot-projection", "report-projection"][i]
                    || q.result_rows != 4657
                    || q.checksum != expected.checksum
                    || !hex(&q.projection_sha256, 64)
                    || q.projection_sha256 != expected.projection_sha256
                    || a.retained_requested_bytes != 0
                    || a.peak_requested_bytes > a.cumulative_requested_bytes
                {
                    return Err(
                        "mutable query projection, checksum or scratch bounds differ".into(),
                    );
                }
            }
        }
    }
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-mutable-read" {
        let r = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        validate(&r)?;
        println!(
            "Mutable common-read report parity, order, scratch bounds and zero-allocation borrowing valid."
        );
        return Ok(());
    }
    if args.len() == 5 && args[0] == "__mutable-read" {
        println!(
            "{}",
            serde_json::to_string(&sample(args)?).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.len() != 6 || args[0] != "mutable-read" {
        return Err("usage: mutable-read CORPUS REALTIME_FILE TOI_FILE REPS NEW_REPORT | validate-mutable-read REPORT".into());
    }
    let repetitions: usize = args[4].parse().map_err(|_| "invalid repetitions")?;
    if !(2..=10).contains(&repetitions) || Path::new(&args[5]).exists() {
        return Err("repetitions must be 2..=10; output must be new".into());
    }
    lifecycle::parity(&lifecycle::inputs(Path::new(&args[1]))?)?;
    let base = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "base",
    )?;
    let cached = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "cached-reports",
    )?;
    transitions(&base, &cached)?;
    let expected = hash(&serde_json::to_vec(&cached).map_err(|e| e.to_string())?);
    let mut samples = Vec::new();
    for round in 0..repetitions {
        let order = if round % 2 == 0 {
            ["inline-direct", "mutable-eager", "mutable-lazy"]
        } else {
            ["mutable-lazy", "mutable-eager", "inline-direct"]
        };
        for variant in order {
            let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                .args(["__mutable-read", &args[1], &args[2], &args[3], variant])
                .output()
                .map_err(|e| e.to_string())?;
            if !output.status.success() {
                return Err(String::from_utf8_lossy(&output.stderr).into());
            }
            let s: Sample = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
            if s.normalized_sha256 != expected {
                return Err("measured mutated fields differ from source".into());
            }
            samples.push(s);
        }
    }
    let r = Report {
        schema_version: 1,
        experiment: "MISER-EXP-007".into(),
        scope: "native-common-borrowed-api-mutable-store".into(),
        source_revision: SOURCE.into(),
        catalog_sha256: CATALOG_SHA256.into(),
        rt_sha256: access::RT_SHA.into(),
        toi_sha256: access::TOI_SHA.into(),
        realtime_season_context:
            "20252026 regular supplied by cache path; rows contain no seasonId".into(),
        adapter_lock_sha256: hash(include_bytes!("../Cargo.lock")),
        miser_revision: text_command(&["git", "rev-parse", "HEAD"])?,
        miser_dirty: !text_command(&["git", "status", "--porcelain"])?.is_empty(),
        rustc: text_command(&["rustc", "--version", "--verbose"])?,
        platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
        pointer_bits: usize::BITS,
        allocator: "std::alloc::System with requested-byte counters".into(),
        repetitions,
        lifecycle_parity_rows: 48674,
        cached_transition_states: 6,
        direct_handle_bytes: size_of::<&SeasonStats>(),
        eager_handle_bytes: size_of::<View<'_>>(),
        common_handle_bytes: size_of::<access::RowRef<'_>>(),
        samples,
    };
    validate(&r)?;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&args[5])
        .map_err(|e| e.to_string())?
        .write_all((serde_json::to_string_pretty(&r).map_err(|e| e.to_string())? + "\n").as_bytes())
        .map_err(|e| e.to_string())?;
    println!(
        "Mutable common borrowed API field/query parity and samples saved to {}",
        args[5]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(id: u32) -> SeasonStats {
        SeasonStatsBuilder::new(
            PlayerId(id),
            Season(20252026),
            SeasonType::Regular,
            Position::Center,
        )
        .with_totals(StatTotals {
            gp: 10,
            ..Default::default()
        })
        .add_team_stint(TeamStint {
            team: TeamAbbr("OLD".into()),
            started: None,
            ended: None,
            gp: 10,
            goals: 0,
            assists: 0,
            points: 0,
            goalie: None,
        })
        .try_build()
        .unwrap()
    }
    #[test]
    fn shared_api_survives_payload_and_row_relocation_regular_playoff_eviction() {
        let mut base: Vec<_> = (0..24).map(row).collect();
        for row in base.iter_mut().skip(12) {
            row.season_type = SeasonType::Playoff;
        }
        let mut rich = base.clone();
        enrich(&mut rich, "dense-stress-synthetic").unwrap();
        rich[0].advanced.as_mut().unwrap().xg = Some(1234.56789);
        rich[1].time_on_ice.as_mut().unwrap().ot_time_on_ice_sec = Some(0);
        transitions(&base, &rich).unwrap();
    }
    #[test]
    fn mutable_borrow_lifetime_is_tied_to_store_not_lookup_key() {
        let row = row(1);
        let mut store = MutableSparse::default();
        store.upsert(row.clone()).unwrap();
        let handle = {
            let temporary = key(&row);
            store.borrow(&temporary).unwrap()
        };
        assert_eq!(handle.full().materialize(), row);
    }
    fn fixture() -> Value {
        let query = |profile| json!({"profile":profile,"allocation":{"retained_requested_bytes":0,"peak_requested_bytes":10,"allocation_calls":1,"cumulative_requested_bytes":20,"elapsed_ns":1},"checksum":7,"result_rows":4657,"projection_sha256":"a".repeat(64)});
        let mut samples = Vec::new();
        for variant in [
            "inline-direct",
            "mutable-eager",
            "mutable-lazy",
            "mutable-lazy",
            "mutable-eager",
            "inline-direct",
        ] {
            samples.push(json!({"variant":variant,"rows":6304,"construction_and_churn":{"retained_requested_bytes":10,"peak_requested_bytes":20,"allocation_calls":1,"cumulative_requested_bytes":30,"elapsed_ns":1},"borrowed_walk":{"retained_requested_bytes":0,"peak_requested_bytes":0,"allocation_calls":0,"cumulative_requested_bytes":0,"elapsed_ns":1},"borrowed_checksum":7,"normalized_sha256":"b".repeat(64),"queries":[query("hot-projection"),query("report-projection")]}));
        }
        // Fabricated report-checker fixture, never measurement evidence.
        json!({"schema_version":1,"experiment":"MISER-EXP-007","scope":"native-common-borrowed-api-mutable-store","source_revision":SOURCE,"catalog_sha256":CATALOG_SHA256,"rt_sha256":access::RT_SHA,"toi_sha256":access::TOI_SHA,"realtime_season_context":"20252026 regular supplied by cache path; rows contain no seasonId","adapter_lock_sha256":"c".repeat(64),"miser_revision":"d".repeat(40),"miser_dirty":false,"rustc":"rustc fixture","platform":"fixture","profile":"release","pointer_bits":64,"allocator":"std::alloc::System with requested-byte counters","repetitions":2,"lifecycle_parity_rows":48674,"cached_transition_states":6,"direct_handle_bytes":8,"eager_handle_bytes":112,"common_handle_bytes":24,"samples":samples})
    }
    fn valid(value: Value) -> bool {
        serde_json::from_value(value).is_ok_and(|r| validate(&r).is_ok())
    }
    #[test]
    fn checker_rejects_hidden_borrow_allocations_query_drift_and_churn_errors() {
        assert!(valid(fixture()));
        for (path, value) in [
            ("/cached_transition_states", json!(5)),
            ("/samples/1/variant", json!("mutable-lazy")),
            ("/samples/1/normalized_sha256", json!("f".repeat(64))),
            (
                "/samples/1/borrowed_walk/retained_requested_bytes",
                json!(1),
            ),
            ("/samples/1/borrowed_walk/peak_requested_bytes", json!(1)),
            ("/samples/1/borrowed_walk/allocation_calls", json!(1)),
            (
                "/samples/1/borrowed_walk/cumulative_requested_bytes",
                json!(1),
            ),
            ("/samples/1/borrowed_checksum", json!(8)),
            ("/samples/1/queries/0/checksum", json!(8)),
            ("/samples/1/queries/0/result_rows", json!(4656)),
            (
                "/samples/1/queries/0/allocation/retained_requested_bytes",
                json!(1),
            ),
            (
                "/samples/1/queries/0/allocation/peak_requested_bytes",
                json!(21),
            ),
            (
                "/samples/1/construction_and_churn/peak_requested_bytes",
                json!(9),
            ),
            ("/samples/1/queries", json!([])),
        ] {
            let mut r = fixture();
            *r.pointer_mut(path).unwrap() = value;
            assert!(!valid(r), "{path}");
        }
        let mut r = fixture();
        r["unknown"] = json!(1);
        assert!(!valid(r));
    }
}
