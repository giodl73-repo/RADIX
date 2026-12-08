//! Actual identity-aware Constraint evaluation over the existing mutable store.
use super::*;
use chrono::NaiveDate;
use icelines_core::{SeasonStatsRead, contract::PlayerContract, stats_catalog::StatId};
use icelines_query::*;
use lifecycle::{Mutable, MutableInline, MutableSparse};
use std::{collections::VecDeque, io::Write};

const CONSUMER: &str = "43629445b8cfa349bac77bd3acf86d940933e5e8";
const SCOPE: &str = "native-actual-constraint-mutable-parity";
const REPORT_CONTEXT: &str = "realtime 20252026 regular inferred from cache path; no row seasonId; TOI seasonId checked; historical inputs need not be contemporaneous";
const BOUNDARY: &str = "native storage/query parity; positive provider data and contracts synthetic unit cases only; no production repository/WASM/browser/resource adoption";
type Identities = BTreeMap<Key, PlayerIdentity>;

struct NoData;
impl DataProvider for NoData {
    fn ensure(&self, _: &PlanRequirement, _: &mut dyn FnMut(FetchEvent)) -> Result<(), FetchError> {
        panic!("evaluation must not initiate ensure/fetch")
    }
}

fn constraints() -> Vec<Constraint> {
    let mut out = Vec::new();
    for stat in StatId::all() {
        for predicate in [
            Predicate::Scalar(ScalarOp::Ge, ScalarValue::Number(1.0)),
            Predicate::Range(NumericRange {
                min: 0.0,
                max: 10.0,
            }),
        ] {
            out.push(Constraint::SeasonStat(SeasonStatConstraint {
                stat: *stat,
                predicate,
                axis: SeasonAxis::Regular,
            }));
        }
    }
    for field in [
        BioField::Age,
        BioField::DraftYear,
        BioField::DraftRound,
        BioField::DraftOverall,
        BioField::Height,
        BioField::Weight,
        BioField::Country,
        BioField::Nationality,
        BioField::Shoots,
        BioField::Position,
        BioField::Team,
        BioField::TeamAny,
        BioField::TeamCareer,
        BioField::BirthCity,
        BioField::BirthState,
        BioField::RookieSeason,
    ] {
        let predicates = if field.is_numeric() {
            vec![
                Predicate::Scalar(ScalarOp::Ge, ScalarValue::Number(20.0)),
                Predicate::Range(NumericRange {
                    min: 0.0,
                    max: 80.0,
                }),
            ]
        } else {
            vec![
                Predicate::Scalar(ScalarOp::Eq, ScalarValue::Text("can".into())),
                Predicate::Member(
                    MemberOp::In,
                    vec![
                        ScalarValue::Text("can".into()),
                        ScalarValue::Text("edm".into()),
                        ScalarValue::Text("c".into()),
                    ],
                ),
                Predicate::Pattern(PatternOp::Like, GlobPattern::parse("*o*")),
            ]
        };
        for predicate in predicates {
            out.push(Constraint::Bio(BioConstraint { field, predicate }));
        }
    }
    for window in [
        SlidingWindow::LastN_Days(30),
        SlidingWindow::LastN_Weeks(4),
        SlidingWindow::LastN_Months(2),
        SlidingWindow::LastN_GP {
            n: 2,
            scope: WindowScope::CurrentTeamCurrentSeason,
            policy: WindowPolicy::AllowPartialAbove(1),
        },
    ] {
        out.push(Constraint::SlidingWindow(SlidingWindowConstraint {
            stat: StatId::Points,
            window,
            predicate: Predicate::Scalar(ScalarOp::Ge, ScalarValue::Number(1.0)),
            axis: SeasonAxis::Regular,
        }));
    }
    for aggregator in [
        CareerAggregator::LifetimeSum,
        CareerAggregator::AnyWindow(2),
        CareerAggregator::LongestStreak,
        CareerAggregator::SeasonsWith,
    ] {
        out.push(Constraint::CareerAggregate(CareerAggrConstraint {
            stat: StatId::Points,
            aggregator,
            predicate: Predicate::Scalar(ScalarOp::Ge, ScalarValue::Number(1.0)),
            axis: SeasonAxis::Regular,
            at_age: Some(AgeBound {
                min: Some(20),
                max: Some(40),
            }),
        }));
    }
    for league in [
        LeagueAtom::Code("OHL".into()),
        LeagueAtom::InSet(vec!["OHL".into(), "WHL".into()]),
        LeagueAtom::Tier(LeagueTier::Junior),
    ] {
        out.push(Constraint::CareerLeague(CareerLeagueConstraint {
            league: league.clone(),
            stat: None,
            aggregator: None,
            predicate: None,
        }));
        out.push(Constraint::CareerLeague(CareerLeagueConstraint {
            league,
            stat: Some(StatId::Points),
            aggregator: Some(CareerAggregator::LifetimeSum),
            predicate: Some(Predicate::Scalar(ScalarOp::Ge, ScalarValue::Number(1.0))),
        }));
    }
    out.push(Constraint::All(vec![
        out[0].clone(),
        Constraint::Not(Box::new(out[1].clone())),
    ]));
    out.push(Constraint::Any(vec![out[2].clone(), out[3].clone()]));
    out
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    label: String,
    rows: usize,
    query_cells: usize,
    result_counts: Vec<usize>,
    normalized_sha256: String,
    ordered_results_sha256: String,
}

fn check(
    a: &MutableInline,
    b: &MutableSparse,
    identities: &Identities,
    queries: &[Constraint],
    provider: &dyn DataProvider,
    contract: Option<&PlayerContract>,
    label: String,
) -> Result<Checkpoint, String> {
    a.validate()?;
    b.validate()?;
    let bytes = lifecycle::snapshot(a)?;
    if bytes != lifecycle::snapshot(b)? {
        return Err(format!("{label}: full JSON differs"));
    }
    let mut keys: Vec<_> = a.rows.iter().map(key).collect();
    keys.sort();
    let mut counts = Vec::new();
    let mut digest = Sha256::new();
    let today = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    for (i, query) in queries.iter().enumerate() {
        let mut expected = Vec::new();
        let mut generic = Vec::new();
        let mut dynamic = Vec::new();
        for k in &keys {
            let identity = identities
                .get(k)
                .ok_or("window-specific identity missing")?;
            let row = &a.rows[a.index[k]];
            let borrowed = b.borrow(k).ok_or("sparse row missing")?;
            let ctx = EvalCtx::new(provider, StrictMode::default(), true, today, k.1.0);
            let legacy = PlayerView {
                identity,
                stats: row,
                contract,
            };
            let read = PlayerRead {
                identity,
                stats: &borrowed,
                contract,
            };
            let erased = PlayerRead {
                identity,
                stats: &borrowed as &dyn SeasonStatsRead,
                contract,
            };
            if !std::ptr::eq(read.identity, legacy.identity)
                || read.contract.map(std::ptr::from_ref) != legacy.contract.map(std::ptr::from_ref)
            {
                return Err("identity/contract borrow changed".into());
            }
            if query.matches(&legacy, &ctx) {
                expected.push(*k);
            }
            if query.matches_read(&read, &ctx) {
                generic.push(*k);
            }
            if query.matches_read(&erased, &ctx) {
                dynamic.push(*k);
            }
        }
        if expected != generic || expected != dynamic {
            return Err(format!("{label}: query {i} full-key results differ"));
        }
        counts.push(expected.len());
        digest.update(serde_json::to_vec(&(i, &expected)).map_err(|e| e.to_string())?);
    }
    Ok(Checkpoint {
        label,
        rows: keys.len(),
        query_cells: keys.len() * queries.len(),
        result_counts: counts,
        normalized_sha256: hash(&bytes),
        ordered_results_sha256: format!("{:x}", digest.finalize()),
    })
}
fn add(a: &mut MutableInline, b: &mut MutableSparse, rows: &[SeasonStats]) -> Result<(), String> {
    for row in rows {
        a.upsert(row.clone())?;
        b.upsert(row.clone())?;
    }
    Ok(())
}
fn cached_states(
    base: &[SeasonStats],
    cached: &[SeasonStats],
    identities: &Identities,
    queries: &[Constraint],
    provider: &dyn DataProvider,
    contract: Option<&PlayerContract>,
) -> Result<Vec<Checkpoint>, String> {
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    let mut out = Vec::new();
    add(&mut a, &mut b, base)?;
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/base".into(),
    )?);
    add(&mut a, &mut b, cached)?;
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/refresh".into(),
    )?);
    for row in cached.iter().step_by(7) {
        let k = key(row);
        if !a.remove(&k) || !b.remove(&k) || b.borrow(&k).is_some() {
            return Err("removed key remains readable".into());
        }
    }
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/remove".into(),
    )?);
    add(&mut a, &mut b, cached)?;
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/restore".into(),
    )?);
    let window = (cached[0].season, cached[0].season_type);
    a.evict(window);
    b.evict(window);
    for row in cached
        .iter()
        .filter(|r| (r.season, r.season_type) == window)
    {
        if a.borrow(&key(row)).is_some() || b.borrow(&key(row)).is_some() {
            return Err("evicted key remains readable".into());
        }
    }
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/evict".into(),
    )?);
    add(&mut a, &mut b, cached)?;
    out.push(check(
        &a,
        &b,
        identities,
        queries,
        provider,
        contract,
        "cached/restore-window".into(),
    )?);
    Ok(out)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    consumer_revision: String,
    miser_revision: String,
    adapter_manifest_sha256: String,
    adapter_lock_sha256: String,
    catalog_sha256: String,
    rt_sha256: String,
    toi_sha256: String,
    rustc: String,
    platform: String,
    profile: String,
    pointer_bits: u32,
    packages: usize,
    normalized_rows: usize,
    identity_policy: String,
    identity_variants: usize,
    identity_sha256: String,
    provider: String,
    report_context: String,
    constraints: Vec<String>,
    checkpoints: Vec<Checkpoint>,
    boundary: String,
}
fn hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit())
}
fn validate(r: &Report) -> Result<(), String> {
    let labels = [
        "cached/base",
        "cached/refresh",
        "cached/remove",
        "cached/restore",
        "cached/evict",
        "cached/restore-window",
    ];
    let counts = [6304, 6304, 5403, 6304, 5181, 6304];
    let queries: Vec<_> = constraints().iter().map(|q| format!("{q:?}")).collect();
    if r.schema_version != 1
        || r.experiment != "MISER-EXP-009"
        || r.scope != SCOPE
        || r.consumer_revision != CONSUMER
        || !hex(&r.miser_revision, 40)
        || r.catalog_sha256 != CATALOG_SHA256
        || r.rt_sha256 != access::RT_SHA
        || r.toi_sha256 != access::TOI_SHA
        || r.adapter_manifest_sha256 != hash(include_bytes!("../../icelines-query-read/Cargo.toml"))
        || r.adapter_lock_sha256 != hash(include_bytes!("../../icelines-query-read/Cargo.lock"))
        || !hex(&r.identity_sha256, 64)
        || r.packages != 75
        || r.normalized_rows != 48674
        || r.identity_variants != 48674
        || r.constraints != queries
        || r.checkpoints.len() != 81
        || r.provider != "empty provider; no acquired game lines or career histories"
        || r.identity_policy
            != "independent identities keyed by player/season/type; actual corpus contracts absent"
        || !["debug", "release"].contains(&r.profile.as_str())
        || r.report_context != REPORT_CONTEXT
        || r.boundary != BOUNDARY
        || r.pointer_bits != 64
        || r.rustc.is_empty()
        || r.platform.is_empty()
    {
        return Err("invalid query replay metadata/coverage".into());
    }
    for (i, c) in r.checkpoints.iter().enumerate() {
        let label = if i < 6 {
            labels[i].into()
        } else {
            format!("base-package-{}", i - 5)
        };
        if c.label != label
            || (i < 6 && c.rows != counts[i])
            || c.rows == 0
            || c.rows.checked_mul(r.constraints.len()) != Some(c.query_cells)
            || c.result_counts.len() != r.constraints.len()
            || c.result_counts.iter().any(|n| *n > c.rows)
            || !hex(&c.normalized_sha256, 64)
            || !hex(&c.ordered_results_sha256, 64)
        {
            return Err("invalid query checkpoint counts/order/digests".into());
        }
    }
    for i in [3, 5] {
        if r.checkpoints[i].result_counts != r.checkpoints[1].result_counts
            || r.checkpoints[i].normalized_sha256 != r.checkpoints[1].normalized_sha256
            || r.checkpoints[i].ordered_results_sha256 != r.checkpoints[1].ordered_results_sha256
        {
            return Err("restoration changed rows or query results".into());
        }
    }
    if r.checkpoints[80].rows != 4443 {
        return Err("final residency changed".into());
    }
    Ok(())
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-query-read" {
        let report: Report =
            serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        validate(&report)?;
        println!("Query replay structure/coverage valid; not independent attestation.");
        return Ok(());
    }
    if args.len() != 5 || args[0] != "query-read" {
        return Err("usage: miser-icelines-query-read query-read CORPUS REALTIME TOI NEW_REPORT.json | validate-query-read REPORT.json; historical commands unavailable".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let root_text = root.to_str().ok_or("non-UTF8 lab path")?;
    let revision = text_command(&["git", "-C", root_text, "rev-parse", "HEAD"])?;
    if !text_command(&["git", "-C", root_text, "status", "--porcelain"])?.is_empty() {
        return Err("commit and clean MISER before replay".into());
    }
    if Path::new(&args[4]).exists() {
        return Err("report already exists".into());
    }
    let packages = stints::corpus(Path::new(&args[1]))?;
    let mut identities = Identities::new();
    for package in &packages {
        let repository = normalize(package)?;
        for row in repository.iter_stats() {
            let identity = repository
                .identity(row.player_id)
                .ok_or("normalized identity missing")?
                .clone();
            if identities.insert(key(row), identity).is_some() {
                return Err("duplicate full identity key".into());
            }
        }
    }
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
    let queries = constraints();
    let provider = NoData;
    let mut checkpoints = cached_states(&base, &cached, &identities, &queries, &provider, None)?;
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    let mut windows = VecDeque::new();
    let mut rows = 0;
    for (i, package) in packages.iter().enumerate() {
        let input = normalized_rows(std::slice::from_ref(package))?;
        rows += input.len();
        add(&mut a, &mut b, &input)?;
        windows.push_back((Season(package.season), package.season_type));
        if windows.len() > 8 {
            let window = windows.pop_front().unwrap();
            a.evict(window);
            b.evict(window);
            if (0..b.len()).any(|j| {
                let k = b.row_key(j);
                (k.1, k.2) == window
            }) {
                return Err("sweep eviction failed".into());
            }
        }
        checkpoints.push(check(
            &a,
            &b,
            &identities,
            &queries,
            &provider,
            None,
            format!("base-package-{}", i + 1),
        )?);
        if (i + 1).is_multiple_of(10) {
            eprintln!("checked {} / 75 packages", i + 1);
        }
    }
    let identity_bytes =
        serde_json::to_vec(&identities.iter().collect::<Vec<_>>()).map_err(|e| e.to_string())?;
    let report = Report {
        schema_version: 1,
        experiment: "MISER-EXP-009".into(),
        scope: SCOPE.into(),
        consumer_revision: CONSUMER.into(),
        miser_revision: revision.clone(),
        adapter_manifest_sha256: hash(include_bytes!("../../icelines-query-read/Cargo.toml")),
        adapter_lock_sha256: hash(include_bytes!("../../icelines-query-read/Cargo.lock")),
        catalog_sha256: CATALOG_SHA256.into(),
        rt_sha256: access::RT_SHA.into(),
        toi_sha256: access::TOI_SHA.into(),
        rustc: text_command(&["rustc", "--version"])?,
        platform: env::consts::OS.into(),
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
        pointer_bits: usize::BITS,
        packages: packages.len(),
        normalized_rows: rows,
        identity_policy:
            "independent identities keyed by player/season/type; actual corpus contracts absent"
                .into(),
        identity_variants: identities.len(),
        identity_sha256: hash(&identity_bytes),
        provider: "empty provider; no acquired game lines or career histories".into(),
        report_context: REPORT_CONTEXT.into(),
        constraints: queries.iter().map(|q| format!("{q:?}")).collect(),
        checkpoints,
        boundary: BOUNDARY.into(),
    };
    validate(&report)?;
    if revision != text_command(&["git", "-C", root_text, "rev-parse", "HEAD"])?
        || !text_command(&["git", "-C", root_text, "status", "--porcelain"])?.is_empty()
    {
        return Err("MISER changed during replay".into());
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[4])
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    println!("Actual Constraint mutable replay passed all 81 checkpoints.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct SyntheticProvider;
    impl DataProvider for SyntheticProvider {
        fn ensure(
            &self,
            _: &PlanRequirement,
            _: &mut dyn FnMut(FetchEvent),
        ) -> Result<(), FetchError> {
            panic!("unexpected ensure")
        }
        fn fetch_game_lines(
            &self,
            id: u32,
            _: u32,
        ) -> Vec<icelines_query::sliding_window::GameStatLine> {
            [1, 2]
                .into_iter()
                .map(|day| icelines_query::sliding_window::GameStatLine {
                    player_id: id,
                    date: NaiveDate::from_ymd_opt(2026, 1, day).unwrap(),
                    game_id: u64::from(day),
                    team_abbrev: "EDM".into(),
                    goals: 1,
                    assists: 2,
                    plus_minus: -1,
                    sog: 3,
                    hits: 2,
                    blocked_shots: 1,
                    takeaways: 1,
                    giveaways: 0,
                    pim: 2,
                    toi_seconds: 300,
                })
                .collect()
        }
        fn fetch_career_history(
            &self,
            id: u32,
        ) -> Option<icelines_core::career_history::CareerHistory> {
            Some(serde_json::from_value(json!({"player_id":id,"stints":[{"season":20122013,"league":"OHL","team":"TEST","game_type":"Regular","sequence":0,"gp":10,"points":9}]})).unwrap())
        }
    }
    #[test]
    fn actual_mutable_queries_preserve_historical_identities_contracts_and_positive_provider_paths()
    {
        let mut base: Vec<_> = (1..=12)
            .map(|id| icelines_core::fixtures::stats(id, 20252026, "EDM").build())
            .collect();
        let mut old = base[0].clone();
        old.season = Season(20242025);
        base.push(old);
        base[1].position = Position::Goalie;
        let mut ids = Identities::new();
        for row in &base {
            let mut identity = icelines_core::fixtures::identity(row.player_id.0).build();
            identity.bio.birth_date = Some("1995-01-01".into());
            identity.bio.birth_country = Some(
                if row.season == Season(20242025) {
                    "USA"
                } else {
                    "CAN"
                }
                .into(),
            );
            identity.bio.nationality_code = identity.bio.birth_country.clone();
            ids.insert(key(row), identity);
        }
        let mut rich = base.clone();
        enrich(&mut rich, "rich-synthetic").unwrap();
        let queries = constraints();
        let contract = PlayerContract {
            cap_hit: Some(12_345_678),
            ..Default::default()
        };
        let checkpoints = cached_states(
            &base,
            &rich,
            &ids,
            &queries,
            &SyntheticProvider,
            Some(&contract),
        )
        .unwrap();
        assert_eq!(checkpoints.len(), 6);
        let ctx = EvalCtx::new(
            &SyntheticProvider,
            StrictMode::default(),
            true,
            NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
            20252026,
        );
        let first = &base[0];
        let legacy = PlayerView {
            identity: &ids[&key(first)],
            stats: first,
            contract: Some(&contract),
        };
        for query in queries.iter().filter(|q| {
            matches!(
                q,
                Constraint::SlidingWindow(_)
                    | Constraint::CareerAggregate(_)
                    | Constraint::CareerLeague(_)
            )
        }) {
            assert!(
                query.matches(&legacy, &ctx),
                "synthetic provider path must be positive: {query:?}"
            );
        }

        let mut a = MutableInline::default();
        let mut b = MutableSparse::default();
        for input in [&base, &rich, &base] {
            add(&mut a, &mut b, input).unwrap();
            check(
                &a,
                &b,
                &ids,
                &queries,
                &SyntheticProvider,
                None,
                "synthetic-payload-transition".into(),
            )
            .unwrap();
        }
        let country = Constraint::Bio(BioConstraint {
            field: BioField::Country,
            predicate: Predicate::Scalar(ScalarOp::Eq, ScalarValue::Text("can".into())),
        });
        for row in [&base[0], &base[12]] {
            let borrowed = b.borrow(&key(row)).unwrap();
            let ctx = EvalCtx::new(
                &SyntheticProvider,
                StrictMode::default(),
                true,
                NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
                row.season.0,
            );
            assert_eq!(
                country.matches_read(
                    &PlayerRead {
                        identity: &ids[&key(row)],
                        stats: &borrowed,
                        contract: None
                    },
                    &ctx
                ),
                row.season != Season(20242025)
            );
        }
    }
    fn fixture() -> Value {
        // Fabricated structural fixture, never corpus/replay evidence.
        let labels = [
            "cached/base",
            "cached/refresh",
            "cached/remove",
            "cached/restore",
            "cached/evict",
            "cached/restore-window",
        ];
        let counts = [6304, 6304, 5403, 6304, 5181, 6304];
        let queries: Vec<_> = constraints().iter().map(|q| format!("{q:?}")).collect();
        let checkpoints:Vec<_>=(0..81).map(|i| {
            let rows=if i<6 {counts[i]} else if i==80 {4443} else {1};
            json!({"label":if i<6 {labels[i].into()} else {format!("base-package-{}",i-5)},"rows":rows,"query_cells":rows*queries.len(),"result_counts":vec![0;queries.len()],"normalized_sha256":"a".repeat(64),"ordered_results_sha256":"b".repeat(64)})
        }).collect();
        json!({"schema_version":1,"experiment":"MISER-EXP-009","scope":SCOPE,"consumer_revision":CONSUMER,"miser_revision":"a".repeat(40),"adapter_manifest_sha256":hash(include_bytes!("../../icelines-query-read/Cargo.toml")),"adapter_lock_sha256":hash(include_bytes!("../../icelines-query-read/Cargo.lock")),"catalog_sha256":CATALOG_SHA256,"rt_sha256":access::RT_SHA,"toi_sha256":access::TOI_SHA,"rustc":"rustc fixture","platform":"fixture","profile":"debug","pointer_bits":64,"packages":75,"normalized_rows":48674,"identity_policy":"independent identities keyed by player/season/type; actual corpus contracts absent","identity_variants":48674,"identity_sha256":"c".repeat(64),"provider":"empty provider; no acquired game lines or career histories","report_context":REPORT_CONTEXT,"constraints":queries,"checkpoints":checkpoints,"boundary":BOUNDARY})
    }
    #[test]
    fn checker_rejects_coverage_provenance_overflow_and_restoration_drift() {
        fn valid(value: Value) -> bool {
            serde_json::from_value(value).is_ok_and(|r| validate(&r).is_ok())
        }
        assert!(valid(fixture()));
        for (path, value) in [
            ("/consumer_revision", json!("f".repeat(40))),
            ("/adapter_lock_sha256", json!("f".repeat(64))),
            ("/identity_policy", json!("one identity per player ID")),
            ("/provider", json!("acquired positive boxscores")),
            ("/boundary", json!("whole-browser resource acceptance")),
            ("/checkpoints/0/label", json!("cached/refresh")),
            ("/checkpoints/0/query_cells", json!(1)),
            ("/checkpoints/6/rows", json!(u64::MAX)),
            ("/checkpoints/1/result_counts/0", json!(999999)),
            ("/checkpoints/3/result_counts/0", json!(1)),
            (
                "/checkpoints/3/ordered_results_sha256",
                json!("f".repeat(64)),
            ),
            ("/checkpoints/80/rows", json!(4442)),
        ] {
            let mut report = fixture();
            *report.pointer_mut(path).unwrap() = value;
            assert!(!valid(report), "{path}");
        }
        let mut report = fixture();
        report["unknown"] = json!(1);
        assert!(!valid(report));
    }
    #[test]
    fn all_direct_consumer_dependencies_match_the_reported_revision() {
        let manifest: toml::Value =
            toml::from_str(include_str!("../../icelines-query-read/Cargo.toml")).unwrap();
        let deps = manifest["dependencies"].as_table().unwrap();
        let mut count = 0;
        for (name, dep) in deps
            .iter()
            .filter(|(name, _)| name.starts_with("icelines-"))
        {
            assert_eq!(dep["rev"].as_str(), Some(CONSUMER), "{name}");
            count += 1;
        }
        assert_eq!(count, 5);
    }
}
