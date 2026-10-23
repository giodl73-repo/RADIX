//! EXP038: actual native loading/career repositories and shared query operations.
#[path = "../../src/allocator.rs"]
mod allocator;
use icelines_core::{
    identity::PlayerId,
    model::Season,
    season_stats::SeasonType,
    stats_catalog::StatId,
    stats_repository::{PlayerView, StatsRepository},
};
use icelines_fetch::{snapshot::SnapshotStore, stats_loader};
use icelines_query::{DataProvider, EvalCtx, FilterInput, QueryPlan, StrictMode};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    error::Error,
    fs::OpenOptions,
    hint::black_box,
    io::{self, Write},
    time::Instant,
};

#[global_allocator]
static ALLOCATOR: allocator::MeasuredSystem = allocator::MeasuredSystem;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ACTIVE: Season = Season(20252026);
const REGULAR: SeasonType = SeasonType::Regular;
struct LocalOnly;
impl DataProvider for LocalOnly {
    fn ensure(
        &self,
        _: &icelines_query::PlanRequirement,
        _: &mut dyn FnMut(icelines_query::FetchEvent),
    ) -> std::result::Result<(), icelines_query::FetchError> {
        unreachable!("stat/bio queries must not ask for provider data")
    }
}
struct Query {
    label: &'static str,
    plan: QueryPlan,
    sort: StatId,
    goalies: bool,
}
fn queries() -> Result<Vec<Query>> {
    [
        ("skater-points", "games>=0", StatId::Points, false),
        ("skater-goals", "games>=0", StatId::Goals, false),
        ("skater-pace", "games>=10", StatId::Pace82, false),
        (
            "bio-boolean",
            "(goals>=10 OR assists>=20) AND country IN (CAN,USA)",
            StatId::Points,
            false,
        ),
        ("defense", "position=D AND games>=10", StatId::Points, false),
        ("goalie-wins", "games>=0", StatId::Wins, true),
    ]
    .into_iter()
    .map(|(label, filter, sort, goalies)| {
        let plan = icelines_query::parse_query(FilterInput::Cli(filter.into()))
            .map_err(|e| io::Error::other(format!("{label}: {e:?}")))?;
        Ok(Query {
            label,
            plan,
            sort,
            goalies,
        })
    })
    .collect()
}
#[derive(Serialize)]
struct Row {
    id: u32,
    name: String,
    team: String,
    gp: u32,
    goals: u32,
    assists: u32,
    points: u32,
    sort_value: Option<f64>,
    hits: Option<u32>,
}
fn execute(
    repo: &StatsRepository,
    window: (Season, SeasonType),
    query: &Query,
    ctx: &EvalCtx<'_>,
) -> Vec<Row> {
    let mut views: Vec<PlayerView<'_>> = repo
        .league(window.0, window.1)
        .filter(|v| v.is_goalie() == query.goalies && query.plan.root.matches(v, ctx))
        .collect();
    views.sort_by(|a, b| query.sort.sort_cmp(a, b));
    views
        .into_iter()
        .map(|v| Row {
            id: v.id().0,
            name: v.identity.full_name.clone(),
            team: v.team_display().to_owned(),
            gp: v.gp(),
            goals: v.goals(),
            assists: v.assists(),
            points: v.points(),
            sort_value: query.sort.read(&v),
            hits: v.hits(),
        })
        .collect()
}
fn windows(repo: &StatsRepository) -> Vec<(Season, SeasonType)> {
    let mut result = Vec::new();
    for row in repo.iter_stats() {
        let key = (row.season, row.season_type);
        if !result.contains(&key) {
            result.push(key);
        }
    }
    result.sort_by_key(|(s, t)| (s.0, matches!(t, SeasonType::Playoff)));
    result
}
fn digest(repo: &StatsRepository, queries: &[Query]) -> Result<Value> {
    let mut digest = Sha256::new();
    let mut identities: Vec<_> = repo.iter_identities().collect();
    identities.sort_by_key(|v| v.id.0);
    digest.update(serde_json::to_vec(&identities)?);
    let mut stats: Vec<_> = repo.iter_stats().collect();
    stats.sort_by_key(|v| {
        (
            v.player_id.0,
            v.season.0,
            matches!(v.season_type, SeasonType::Playoff),
        )
    });
    digest.update(serde_json::to_vec(&stats)?);
    let mut contracts: Vec<_> = repo.iter_contracts().collect();
    contracts.sort_by_key(|v| v.0 .0);
    digest.update(serde_json::to_vec(&contracts)?);
    let provider = LocalOnly;
    let mut query_rows = 0;
    let all_windows = windows(repo);
    for window in &all_windows {
        digest.update(serde_json::to_vec(&(window.0, window.1))?);
        let ctx = EvalCtx::new(
            &provider,
            StrictMode::Off,
            true,
            "2026-10-23".parse()?,
            window.0 .0,
        );
        for query in queries {
            let rows = execute(repo, *window, query, &ctx);
            query_rows += rows.len();
            digest.update(serde_json::to_vec(&rows)?);
        }
        let teams: BTreeSet<_> = repo
            .league(window.0, window.1)
            .flat_map(|v| v.stats.team_stints.iter().map(|s| s.team.0.clone()))
            .collect();
        for team in teams {
            digest.update(team.as_bytes());
            for roster in [
                repo.team_roster(
                    &icelines_core::model::TeamAbbr(team.clone()),
                    window.0,
                    window.1,
                ),
                repo.team_roster_all_stints(
                    &icelines_core::model::TeamAbbr(team.clone()),
                    window.0,
                    window.1,
                ),
            ] {
                let mut ids: Vec<_> = roster.into_iter().map(|v| v.id().0).collect();
                ids.sort_unstable();
                digest.update(serde_json::to_vec(&ids)?);
            }
        }
    }
    Ok(
        json!({"sha256":format!("{:x}", digest.finalize()), "identities":repo.identities_len(), "stats":repo.stats_len(), "contracts":repo.contracts_len(), "windows":all_windows, "complete_query_rows":query_rows}),
    )
}
fn handshake(label: &str) -> Result<()> {
    println!("{label}");
    io::stdout().flush()?;
    let mut ack = String::new();
    if io::stdin().read_line(&mut ack)? == 0 || ack.trim() != "continue" {
        return Err(io::Error::other("missing process snapshot acknowledgement").into());
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        return Err("usage: BINARY active|active-careers|career-cohort NEW_REPORT".into());
    }
    let workload = &args[1];
    if !["active", "active-careers", "career-cohort"].contains(&workload.as_str()) {
        return Err("unknown workload".into());
    }
    let queries = queries()?;
    let store = SnapshotStore::new(SnapshotStore::default_root());
    let mut cohort = Vec::with_capacity(20);
    // Warm stdio and clock before the allocation baseline, not the loader/data.
    black_box(Instant::now());
    handshake("baseline")?;
    let baseline = allocator::live_requested_bytes();
    let scope = allocator::Scope::start();
    let started = Instant::now();
    let outcome = stats_loader::load_into_repo(ACTIVE, REGULAR, &store)?;
    let mut repo = outcome.repo;
    drop((outcome.missing, outcome.missing_files, outcome.fetched_at));
    if workload == "active-careers" {
        cohort.extend([8478402, 8471675, 8471214]);
    } else if workload == "career-cohort" {
        let mut ranked: Vec<_> = repo
            .skaters(ACTIVE, REGULAR)
            .map(|v| (v.gp(), v.id().0))
            .collect();
        ranked.sort_by_key(|(gp, id)| (std::cmp::Reverse(*gp), *id));
        cohort.extend(ranked.into_iter().take(20).map(|(_, id)| id));
        repo = StatsRepository::with_lru_cap(80);
    }
    for id in &cohort {
        let inserted = stats_loader::load_player_career_into_repo(&mut repo, PlayerId(*id))?;
        if inserted == 0 {
            return Err(io::Error::other(format!("empty career {id}")).into());
        }
    }
    let construction_ns = u64::try_from(started.elapsed().as_nanos())?;
    let allocated = scope.finish();
    if repo.lru_cap() != 80 {
        return Err("native loader/cohort must retain the production capacity-80 policy".into());
    }
    handshake("loaded")?;
    let semantic = digest(&repo, &queries)?;
    if repo.stats_len() == 0 {
        return Err("empty repository".into());
    }
    let all_windows = windows(&repo);
    let mut selected = vec![
        all_windows[0],
        all_windows[all_windows.len() / 2],
        *all_windows.last().ok_or("no windows")?,
    ];
    selected.dedup();
    let provider = LocalOnly;
    let mut timings = Vec::new();
    for window in selected {
        let ctx = EvalCtx::new(
            &provider,
            StrictMode::Off,
            true,
            "2026-10-23".parse()?,
            window.0 .0,
        );
        for query in &queries {
            for _ in 0..5 {
                black_box(execute(&repo, window, query, &ctx));
            }
            let expected = serde_json::to_vec(&execute(&repo, window, query, &ctx))?;
            let mut batches_ns = Vec::with_capacity(21);
            for _ in 0..21 {
                let began = Instant::now();
                for _ in 0..16 {
                    black_box(execute(black_box(&repo), window, black_box(query), &ctx));
                }
                batches_ns.push(u64::try_from(began.elapsed().as_nanos())? / 16);
            }
            if serde_json::to_vec(&execute(&repo, window, query, &ctx))? != expected {
                return Err("query changed during timing".into());
            }
            timings.push(json!({"season":window.0.0,"playoff":matches!(window.1,SeasonType::Playoff),"query":query.label,"rows":execute(&repo,window,query,&ctx).len(),"batches_per_operation_ns":batches_ns}));
        }
    }
    // Drop observations before checking repository release; keep only a report.
    let before_drop = allocator::live_requested_bytes();
    drop(repo);
    let repository_released = before_drop - allocator::live_requested_bytes();
    let report = json!({"experiment":"MISER-EXP-038","boxed":cfg!(feature="boxed-stats"),"workload":workload,"cohort":cohort,"semantic":semantic,"construction_ns":construction_ns,"requested_retained":allocated.0,"repository_released":repository_released,"requested_peak":allocated.1,"allocation_calls":allocated.2,"cumulative_requested":allocated.3,"timings":timings,"scope":"Optimized instrumented native loader and shared stat/bio query, not HTTP/browser/allocator-metadata isolation","baseline_requested":baseline});
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[2])?;
    serde_json::to_writer_pretty(&mut output, &report)?;
    output.write_all(b"\n")?;
    Ok(())
}
