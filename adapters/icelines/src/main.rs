//! Pinned native consumer adapter. No consumer source is modified.
#[path = "../../../src/allocator.rs"]
mod allocator;
mod consumer;
mod engine_storage;
mod sparse;
mod stints;

use icelines_core::{
    identity::{PlayerBio, PlayerId, PlayerIdentity},
    model::{Position, Season, TeamAbbr},
    season_stats::*,
    stats_repository::{PlayerView, StatsRepository},
};
use icelines_data::{
    build_goalie_identity, build_goalie_season_stats, build_identity, build_skater_stats,
};
use icelines_sources::schema::{GoalieStats, SkaterBio, SkaterStats};
use icelines_wasm::{BrowserEngine, QueryRequest, SeasonPackage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    env, fs,
    hint::black_box,
    mem::{align_of, size_of},
    path::{Component, Path},
    process::Command,
    time::Instant,
};

#[global_allocator]
static ALLOCATOR: allocator::MeasuredSystem = allocator::MeasuredSystem;
const SOURCE: &str = "663c4f2909905c9e1d3258e26478d36355d30f4a";
const CATALOG_SHA256: &str = "8d18e4e646d40197bde3048a0d1b3c8dffa7258aeb6d921ebd237088f542dab6";

#[derive(Deserialize)]
struct Catalog {
    schema_version: u32,
    packages: Vec<Entry>,
}
#[derive(Deserialize, Serialize)]
struct Entry {
    id: String,
    season: u32,
    season_type: SeasonType,
    source: String,
    url: String,
    sha256: String,
    bytes: usize,
    skaters: usize,
    goalies: usize,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Allocation {
    retained_requested_bytes: u64,
    peak_requested_bytes: u64,
    allocation_calls: u64,
    cumulative_requested_bytes: u64,
    elapsed_ns: u64,
}

fn measured<T>(build: impl FnOnce() -> Result<T, String>) -> Result<(T, Allocation), String> {
    black_box(Instant::now());
    let scope = allocator::Scope::start();
    let start = Instant::now();
    let value = black_box(build()?);
    let elapsed_ns = start
        .elapsed()
        .as_nanos()
        .try_into()
        .map_err(|_| "time overflow")?;
    let (
        retained_requested_bytes,
        peak_requested_bytes,
        allocation_calls,
        cumulative_requested_bytes,
    ) = scope.finish();
    Ok((
        value,
        Allocation {
            retained_requested_bytes,
            peak_requested_bytes,
            allocation_calls,
            cumulative_requested_bytes,
            elapsed_ns,
        },
    ))
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn local_file(root: &Path, url: &str) -> Result<std::path::PathBuf, String> {
    if url.is_empty()
        || Path::new(url)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!("invalid local catalog path: {url}"));
    }
    let path = root.join(url).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(root) || !path.is_file() {
        return Err("catalog path escapes corpus".into());
    }
    Ok(path)
}

/// Same public normalization calls and duplicate policy as pinned load_bytes.
/// This is a decomposition adapter, not a replacement implementation.
fn normalize(package: &SeasonPackage) -> Result<StatsRepository, String> {
    normalize_with_capacity(package, false)
}

fn normalize_with_capacity(
    package: &SeasonPackage,
    tighten: bool,
) -> Result<StatsRepository, String> {
    let stats: HashMap<_, _> = package.stats.iter().map(|s| (s.player_id, s)).collect();
    let mut repository = StatsRepository::with_lru_cap(8);
    let mut seen = HashSet::new();
    for bio in package
        .bios
        .iter()
        .rev()
        .filter(|b| seen.insert(b.player_id))
    {
        let Some(position) = Position::from_api_code(&bio.position_code) else {
            continue;
        };
        if position == Position::Goalie {
            continue;
        }
        let id = PlayerId(bio.player_id);
        repository
            .upsert_identity(build_identity(id, bio))
            .map_err(|e| e.to_string())?;
        repository
            .upsert_stats(finalized(
                build_skater_stats(
                    id,
                    Season(package.season),
                    package.season_type,
                    position,
                    bio,
                    stats.get(&bio.player_id).copied(),
                    None,
                    None,
                    None,
                )
                .map_err(|e| e.to_string())?,
                tighten,
            ))
            .map_err(|e| e.to_string())?;
    }
    for goalie in &package.goalies {
        let id = PlayerId(goalie.player_id);
        if repository.identity(id).is_none() {
            repository
                .upsert_identity(build_goalie_identity(goalie))
                .map_err(|e| e.to_string())?;
        }
        repository
            .upsert_stats(finalized(
                build_goalie_season_stats(id, Season(package.season), package.season_type, goalie)
                    .map_err(|e| e.to_string())?,
                tighten,
            ))
            .map_err(|e| e.to_string())?;
    }
    Ok(repository)
}

fn finalized(mut stats: SeasonStats, tighten: bool) -> SeasonStats {
    if tighten {
        stats.team_stints.shrink_to_fit();
    }
    stats
}

fn layouts() -> Vec<Value> {
    let mut values = Vec::new();
    macro_rules! record { ($($ty:ty),* $(,)?) => { $(values.push(json!({
        "type": stringify!($ty), "inline_bytes": size_of::<$ty>(), "alignment": align_of::<$ty>()
    }));)* }; }
    record!(
        SeasonStats,
        StatTotals,
        TeamStint,
        TeamAbbr,
        PlayerIdentity,
        PlayerBio,
        PlayerView<'static>,
        StatsRepository,
        SeasonPackage,
        BrowserEngine,
        SkaterBio,
        SkaterStats,
        GoalieStats,
        Option<RealtimeStats>,
        Option<AdvancedStats>,
        Option<GoalieSeasonStats>,
        Option<TimeOnIceStats>,
        Option<GoalsForAgainstStats>,
        Option<GoalieAdvancedStats>,
        Option<GoalieSavesByStrengthStats>,
        Option<GoalieBios>
    );
    values
}

fn season_fields() -> Vec<Value> {
    let mut fields = Vec::new();
    macro_rules! record { ($($field:ident: $ty:ty),* $(,)?) => { $(fields.push(json!({
        "field":stringify!($field),"type":stringify!($ty),"inline_bytes":size_of::<$ty>(),
        "offset":std::mem::offset_of!(SeasonStats,$field)
    }));)* }; }
    record!(player_id:PlayerId, season:Season, season_type:SeasonType, position:Position,
        sweater_number:Option<u32>, team_stints:Vec<TeamStint>, totals:StatTotals,
        realtime:Option<RealtimeStats>, advanced:Option<AdvancedStats>, goalie:Option<GoalieSeasonStats>,
        time_on_ice:Option<TimeOnIceStats>, goals_for_against:Option<GoalsForAgainstStats>,
        goalie_advanced:Option<GoalieAdvancedStats>, goalie_saves_by_strength:Option<GoalieSavesByStrengthStats>,
        goalie_bios:Option<GoalieBios>);
    fields
}

fn strings<'a>(values: impl Iterator<Item = &'a str>) -> Value {
    let mut distinct = BTreeSet::new();
    let mut occurrences = 0usize;
    let mut content_bytes = 0usize;
    for value in values {
        occurrences += 1;
        content_bytes += value.len();
        distinct.insert(value);
    }
    json!({"occurrences":occurrences,"distinct":distinct.len(),"content_bytes":content_bytes,
        "distinct_content_bytes":distinct.iter().map(|s| s.len()).sum::<usize>()})
}

fn inventory(package: &SeasonPackage, repo: &StatsRepository) -> Value {
    let rows: Vec<_> = repo.iter_stats().collect();
    let mut optional = BTreeMap::new();
    macro_rules! occupancy { ($($field:ident),*) => { $(optional.insert(stringify!($field),
        rows.iter().filter(|r| r.$field.is_some()).count());)* }; }
    occupancy!(
        realtime,
        advanced,
        goalie,
        time_on_ice,
        goals_for_against,
        goalie_advanced,
        goalie_saves_by_strength,
        goalie_bios
    );
    let ids: Vec<_> = repo.iter_identities().collect();
    json!({
        "identities":ids.len(), "stats_rows":rows.len(), "optional_present":optional,
        "source_vector_capacity_bytes": package.bios.capacity()*size_of::<SkaterBio>()
            + package.stats.capacity()*size_of::<SkaterStats>() + package.goalies.capacity()*size_of::<GoalieStats>(),
        "source_vector_len_bytes":package.bios.len()*size_of::<SkaterBio>()
            + package.stats.len()*size_of::<SkaterStats>() + package.goalies.len()*size_of::<GoalieStats>(),
        "normalized_team_stint_capacity_bytes":rows.iter().map(|r| r.team_stints.capacity()*size_of::<TeamStint>()).sum::<usize>(),
        "normalized_stints":rows.iter().map(|r| r.team_stints.len()).sum::<usize>(),
        "multi_stint_rows":rows.iter().filter(|r| r.team_stints.len()>1).count(),
        "team_strings":strings(rows.iter().flat_map(|r| r.team_stints.iter().map(|s| s.team.0.as_str()))),
        "team_string_capacity_bytes":rows.iter().flat_map(|r| &r.team_stints).map(|s| s.team.0.capacity()).sum::<usize>(),
        "full_names":strings(ids.iter().map(|i| i.full_name.as_str())),
        "full_name_capacity_bytes":ids.iter().map(|i| i.full_name.capacity()).sum::<usize>(),
        "normalized_name_capacity_bytes":ids.iter().map(|i| i.name_normalized.capacity()).sum::<usize>(),
        "headshot_capacity_bytes":ids.iter().filter_map(|i| i.headshot_canonical_url.as_ref()).map(|s|s.capacity()).sum::<usize>(),
    })
}

fn check_engine(bytes: &[u8], repo: &StatsRepository) -> Result<Value, String> {
    let mut engine = BrowserEngine::new();
    let revision = engine.load_bytes(bytes).map_err(|e| e.to_string())?;
    if revision != hash(bytes) {
        return Err("engine revision differs from source bytes".into());
    }
    let mut results = Vec::new();
    for goalies in [false, true] {
        let result = engine
            .execute(&QueryRequest {
                filter: String::new(),
                sort: if goalies { "wins" } else { "points" }.into(),
                goalies,
                minimum_games: Some(0),
                today: "2026-10-17".into(),
            })
            .map_err(|e| e.to_string())?;
        let expected: BTreeMap<_, _> = repo
            .iter_stats()
            .filter(|r| r.is_goalie() == goalies)
            .map(|r| {
                (
                    r.player_id.0,
                    (
                        r.totals.gp,
                        r.totals.goals,
                        r.totals.assists,
                        r.totals.points,
                    ),
                )
            })
            .collect();
        let actual: BTreeMap<_, _> = result
            .rows
            .iter()
            .map(|r| (r.player_id, (r.gp, r.goals, r.assists, r.points)))
            .collect();
        if actual != expected {
            return Err("decomposition adapter disagrees with engine query rows".into());
        }
        results.push(result);
    }
    let exported = engine
        .export_package()
        .map_err(|_| "engine export failed")?;
    Ok(
        json!({"revision":revision,"canonical_export_sha256":hash(&exported),
        "query_results_sha256":hash(&serde_json::to_vec(&results).map_err(|e|e.to_string())?),"query_cases":2}),
    )
}

fn engine_sweep(buffers: &[Vec<u8>]) -> Result<Value, String> {
    let (engine, allocation) = measured(|| {
        let mut engine = BrowserEngine::new();
        for bytes in buffers {
            // The returned revision allocation is included transiently then dropped.
            black_box(
                engine
                    .load_bytes(black_box(bytes))
                    .map_err(|e| e.to_string())?,
            );
        }
        Ok(engine)
    })?;
    let resident: Value =
        serde_json::from_str(&engine.resident_revisions()).map_err(|e| e.to_string())?;
    Ok(json!({"packages_loaded":buffers.len(),"allocation":allocation,"resident":resident}))
}

fn text_command(args: &[&str]) -> Result<String, String> {
    let output = Command::new(args[0])
        .args(&args[1..])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("{} failed", args[0]));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().into())
}

fn source_inventory(root: &Path, output: &Path) -> Result<(), String> {
    if output.exists() {
        return Err("evidence output exists".into());
    }
    let root = root.to_str().ok_or("non-UTF8 source path")?;
    // Read immutable git objects rather than any dirty working-tree file.
    let manifest = text_command(&["git", "-C", root, "show", &format!("{SOURCE}:Cargo.toml")])?;
    let manifest: toml::Value = toml::from_str(&manifest).map_err(|e| e.to_string())?;
    let members = manifest["workspace"]["members"]
        .as_array()
        .ok_or("workspace members missing")?;
    let tree = Command::new("git")
        .args(["-C", root, "ls-tree", "-r", "-l", "-z", SOURCE])
        .output()
        .map_err(|e| e.to_string())?;
    if !tree.status.success() {
        return Err("git object inventory failed".into());
    }
    let mut crates = Vec::new();
    for member in members {
        let name = member.as_str().ok_or("invalid workspace member")?;
        let prefix = format!("{name}/");
        let mut files = Vec::new();
        for entry in tree.stdout.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let entry = std::str::from_utf8(entry).map_err(|e| e.to_string())?;
            let (header, path) = entry.split_once('\t').ok_or("invalid git tree entry")?;
            if !path.starts_with(&prefix) || !path.ends_with(".rs") {
                continue;
            }
            let fields: Vec<_> = header.split_whitespace().collect();
            if fields.len() != 4 || fields[1] != "blob" {
                return Err("unexpected source tree object".into());
            }
            files.push(json!({"path":path,"git_blob":fields[2],"source_bytes":fields[3].parse::<u64>().map_err(|e|e.to_string())?}));
        }
        let cargo = text_command(&[
            "git",
            "-C",
            root,
            "show",
            &format!("{SOURCE}:{name}/Cargo.toml"),
        ])?;
        let parsed: toml::Value = toml::from_str(&cargo).map_err(|e| e.to_string())?;
        let dependencies: Vec<_> = parsed
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .map(|t| {
                t.keys()
                    .filter(|k| k.starts_with("icelines-"))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        crates.push(json!({"crate":name,"trimmed_manifest_sha256":hash(cargo.as_bytes()),
            "direct_icelines_dependencies":dependencies,"rust_file_count":files.len(),
            "rust_source_bytes":files.iter().map(|v|v["source_bytes"].as_u64().unwrap()).sum::<u64>(),"files":files}));
    }
    fs::write(output,serde_json::to_string_pretty(&json!({"schema_version":1,
        "experiment":"MISER-EXP-002","scope":"immutable-git-source-inventory",
        "icelines_revision":SOURCE,"crates":crates,
        "limits":["source includes tests/examples/cfg-disabled files, not live allocations",
            "dependency list includes direct normal dependencies only, not dev/build/target-specific or transitive edges"]})).unwrap()+"\n").map_err(|e|e.to_string())?;
    println!(
        "Inventoried all {} workspace crates from immutable git objects",
        members.len()
    );
    Ok(())
}

fn run(root: &Path, output: &Path) -> Result<(), String> {
    if output.exists() {
        return Err("evidence output exists".into());
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let catalog_bytes = fs::read(root.join("catalog.json")).map_err(|e| e.to_string())?;
    if hash(&catalog_bytes) != CATALOG_SHA256 {
        return Err("catalog hash differs from the pinned 75-package corpus".into());
    }
    let catalog: Catalog = serde_json::from_slice(&catalog_bytes).map_err(|e| e.to_string())?;
    if catalog.schema_version != 1 || catalog.packages.len() != 75 {
        return Err("expected schema 1 and unchanged 75-package corpus".into());
    }
    let mut buffers = Vec::new();
    let mut ids = BTreeSet::new();
    for entry in &catalog.packages {
        if !ids.insert(&entry.id) {
            return Err("duplicate catalog id".into());
        }
        let bytes = fs::read(local_file(&root, &entry.url)?).map_err(|e| e.to_string())?;
        if bytes.len() != entry.bytes || hash(&bytes) != entry.sha256 {
            return Err(format!("corpus size/hash mismatch: {}", entry.id));
        }
        buffers.push(bytes);
    }
    // I/O, all input buffers, and their verification are outside measured scopes.
    let mut packages = Vec::new();
    let mut identity_versions: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
    let mut identity_observations = 0usize;
    for (entry, bytes) in catalog.packages.iter().zip(&buffers) {
        let (package, parsing): (SeasonPackage, _) =
            measured(|| serde_json::from_slice(bytes).map_err(|e| e.to_string()))?;
        if package.season != entry.season
            || package.season_type != entry.season_type
            || package.source != entry.source
            || package
                .bios
                .iter()
                .map(|b| b.player_id)
                .collect::<BTreeSet<_>>()
                .len()
                != entry.skaters
            || package.goalies.len() != entry.goalies
        {
            return Err(format!("catalog/header/row count mismatch: {}", entry.id));
        }
        let (repo, normalization) = measured(|| normalize(&package))?;
        let engine_semantics = check_engine(bytes, &repo)?;
        for identity in repo.iter_identities() {
            identity_observations += 1;
            let serialized = serde_json::to_vec(identity).map_err(|e| e.to_string())?;
            identity_versions
                .entry(identity.id.0)
                .or_default()
                .insert(hash(&serialized));
        }
        packages.push(
            json!({"manifest":entry,"parsing":parsing,"normalization":normalization,
            "inventory":inventory(&package,&repo),"engine_semantics":engine_semantics}),
        );
    }
    let first_eight = engine_sweep(&buffers[..8])?;
    let all_packages = engine_sweep(&buffers)?;
    let report = json!({
        "schema_version":1,"experiment":"MISER-EXP-002","scope":"native-real-corpus-inventory",
        "icelines_revision":option_env!("MISER_CONSUMER_REVISION").unwrap_or(SOURCE),
        "consumer_build_manifest_sha256":option_env!("MISER_CONSUMER_MANIFEST_SHA256"),
        "miser_revision":text_command(&["git","rev-parse","HEAD"])?,
        "miser_dirty":!text_command(&["git","status","--porcelain"])?.is_empty(),
        "adapter_lock_sha256":option_env!("MISER_CONSUMER_LOCK_SHA256").map(str::to_owned).unwrap_or_else(||hash(include_bytes!("../Cargo.lock"))),
        "rustc":text_command(&["rustc","--version","--verbose"])?,
        "platform":format!("{}-{}",env::consts::OS,env::consts::ARCH),"pointer_bits":usize::BITS,
        "profile":if cfg!(debug_assertions) {"debug"} else {"release"},
        "catalog_sha256":hash(&catalog_bytes),"package_count":catalog.packages.len(),
        "input_buffers_bytes_excluded":buffers.iter().map(Vec::len).sum::<usize>(),
        "allocator":"std::alloc::System with requested-byte counters",
        "layouts":layouts(),"season_stats_fields":season_fields(),"packages":packages,"engine_first_eight":first_eight,"engine_all_75":all_packages,
        "cross_package_identities":{"observations":identity_observations,"unique_player_ids":identity_versions.len(),
            "unique_semantic_versions":identity_versions.values().map(BTreeSet::len).sum::<usize>(),
            "players_with_multiple_versions":identity_versions.values().filter(|v|v.len()>1).count()},
        "limits":["native target, not WASM layout or browser memory", "input buffers and file I/O outside scopes",
            "normalization decomposition checked against engine IDs and basic totals only, not every engine field",
            "private repository HashMap capacities are not exposed", "single inventory sample; repeat fresh processes for stability",
            "catalog season packages do not contain all native Tier-1 reports", "not a production acceptance workload or performance claim"]
    });
    validate_report(&report)?;
    fs::write(
        output,
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Validated and inventoried all 75 packages; saved {}",
        output.display()
    );
    Ok(())
}

fn validate_report(report: &Value) -> Result<(), String> {
    let hex = |value: &Value, len: usize| {
        value
            .as_str()
            .is_some_and(|s| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    if report["schema_version"] != 1
        || report["experiment"] != "MISER-EXP-002"
        || report["scope"] != "native-real-corpus-inventory"
        || !hex(&report["icelines_revision"], 40)
        || !hex(&report["miser_revision"], 40)
        || report["catalog_sha256"] != CATALOG_SHA256
        || !hex(&report["adapter_lock_sha256"], 64)
        || !report["miser_dirty"].is_boolean()
        || report["package_count"] != 75
        || report["allocator"] != "std::alloc::System with requested-byte counters"
        || !report["rustc"]
            .as_str()
            .is_some_and(|s| s.starts_with("rustc "))
        || report["platform"].as_str().is_none_or(|s| s.is_empty())
        || !["debug", "release"].contains(&report["profile"].as_str().unwrap_or(""))
        || ![32, 64].contains(&report["pointer_bits"].as_u64().unwrap_or(0))
    {
        return Err("invalid inventory report identity/provenance".into());
    }
    let layouts = report["layouts"].as_array().ok_or("missing layouts")?;
    let row_size = layouts
        .iter()
        .find(|v| v["type"] == "SeasonStats")
        .and_then(|v| v["inline_bytes"].as_u64())
        .ok_or("missing SeasonStats layout")?;
    for layout in layouts {
        let size = layout["inline_bytes"]
            .as_u64()
            .ok_or("invalid inline size")?;
        let alignment = layout["alignment"].as_u64().ok_or("invalid alignment")?;
        if !alignment.is_power_of_two() || !size.is_multiple_of(alignment) {
            return Err("invalid type layout".into());
        }
    }
    let fields = report["season_stats_fields"]
        .as_array()
        .ok_or("missing SeasonStats fields")?;
    if fields.len() != 15 {
        return Err("incomplete SeasonStats field inventory".into());
    }
    for field in fields {
        let size = field["inline_bytes"].as_u64().ok_or("invalid field size")?;
        let offset = field["offset"].as_u64().ok_or("invalid field offset")?;
        if offset.checked_add(size).is_none_or(|end| end > row_size) {
            return Err("field outside SeasonStats layout".into());
        }
    }
    let allocation = |value: &Value| -> Result<(), String> {
        let a: Allocation = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
        if a.retained_requested_bytes > a.peak_requested_bytes
            || a.peak_requested_bytes > a.cumulative_requested_bytes
        {
            return Err("invalid allocation bounds".into());
        }
        Ok(())
    };
    let packages = report["packages"].as_array().ok_or("missing packages")?;
    if packages.len() != 75 {
        return Err("expected 75 packages".into());
    }
    let mut ids = BTreeSet::new();
    let mut input_bytes = 0u64;
    let mut observations = 0u64;
    for package in packages {
        let entry: Entry =
            serde_json::from_value(package["manifest"].clone()).map_err(|e| e.to_string())?;
        if !ids.insert(entry.id) || !hex(&package["manifest"]["sha256"], 64) {
            return Err("invalid/duplicate package manifest".into());
        }
        if let Some(semantics) = package.get("engine_semantics")
            && (semantics["query_cases"] != 2
                || semantics["revision"] != entry.sha256
                || !hex(&semantics["canonical_export_sha256"], 64)
                || !hex(&semantics["query_results_sha256"], 64))
        {
            return Err("invalid actual engine semantic fingerprint".into());
        }
        input_bytes = input_bytes
            .checked_add(entry.bytes as u64)
            .ok_or("input byte overflow")?;
        allocation(&package["parsing"])?;
        allocation(&package["normalization"])?;
        let inventory = &package["inventory"];
        let rows = inventory["stats_rows"]
            .as_u64()
            .ok_or("missing stats row count")?;
        observations = observations
            .checked_add(
                inventory["identities"]
                    .as_u64()
                    .ok_or("missing identity count")?,
            )
            .ok_or("identity count overflow")?;
        let occupancy = inventory["optional_present"]
            .as_object()
            .ok_or("missing occupancy")?;
        if occupancy.len() != 8
            || occupancy
                .values()
                .any(|v| v.as_u64().is_none_or(|n| n > rows))
        {
            return Err("invalid optional occupancy".into());
        }
        let capacity = inventory["source_vector_capacity_bytes"]
            .as_u64()
            .ok_or("missing source capacity")?;
        let length = inventory["source_vector_len_bytes"]
            .as_u64()
            .ok_or("missing source length")?;
        if capacity < length {
            return Err("vector capacity below used storage".into());
        }
    }
    if report["input_buffers_bytes_excluded"] != input_bytes
        || report["cross_package_identities"]["observations"] != observations
    {
        return Err("report totals inconsistent".into());
    }
    for (field, expected) in [("engine_first_eight", 8), ("engine_all_75", 75)] {
        if report[field]["packages_loaded"] != expected {
            return Err("engine workload count changed".into());
        }
        allocation(&report[field]["allocation"])?;
        let resident = report[field]["resident"]
            .as_array()
            .ok_or("missing resident revisions")?;
        if resident.is_empty() || resident.len() > 8 || resident.iter().any(|v| !hex(v, 64)) {
            return Err("invalid resident revision set".into());
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let result = if let Some(result) = sparse::core_read_command(&args) {
        result
    } else if args.len() == 3 && args[0] == "browser-storage" {
        engine_storage::run(Path::new(&args[1]), Path::new(&args[2]))
    } else if args.len() == 3 && args[0] == "build-consumer" {
        consumer::build(Path::new(&args[1]), Path::new(&args[2]))
    } else if args.len() == 3 && args[0] == "compare-engines" {
        (|| {
            let control: Value =
                serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            let candidate: Value =
                serde_json::from_slice(&fs::read(&args[2]).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            validate_report(&control)?;
            validate_report(&candidate)?;
            for (b, c) in control["packages"]
                .as_array()
                .unwrap()
                .iter()
                .zip(candidate["packages"].as_array().unwrap())
            {
                if b["manifest"] != c["manifest"]
                    || b["engine_semantics"].is_null()
                    || b["engine_semantics"] != c["engine_semantics"]
                {
                    return Err("actual engine source/export/query parity mismatch".into());
                }
            }
            println!(
                "All 75 actual engine revisions, canonical exports and full query results match."
            );
            Ok(())
        })()
    } else if args
        .first()
        .is_some_and(|s| s == "stints" || s == "__stints" || s == "validate-stints")
    {
        stints::run(&args)
    } else if args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "sparse" | "__sparse" | "validate-sparse"))
    {
        sparse::run(&args)
    } else if args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "access" | "__access" | "validate-access"))
    {
        sparse::run_access(&args)
    } else if args.first().is_some_and(|s| {
        matches!(
            s.as_str(),
            "lifecycle" | "__lifecycle" | "validate-lifecycle"
        )
    }) {
        sparse::run_lifecycle(&args)
    } else if args.first().is_some_and(|s| {
        matches!(
            s.as_str(),
            "mutable-read" | "__mutable-read" | "validate-mutable-read"
        )
    }) {
        sparse::run_bridge(&args)
    } else if args.len() == 2 && args[0] == "validate" {
        fs::read(&args[1]).map_err(|e|e.to_string()).and_then(|bytes|serde_json::from_slice(&bytes).map_err(|e|e.to_string()))
            .and_then(|report|validate_report(&report)).map(|()|println!("Inventory structure and cross-field bounds valid; source measurements are not attested."))
    } else if args.len() == 3 && args[0] == "sources" {
        source_inventory(Path::new(&args[1]), Path::new(&args[2]))
    } else if args.len() == 2 {
        run(Path::new(&args[0]), Path::new(&args[1]))
    } else {
        Err("usage: miser-icelines CORPUS_DIRECTORY NEW_REPORT.json | sources GIT_REPO NEW_REPORT.json".into())
    };
    if let Err(error) = result {
        eprintln!("miser-icelines: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corpus_paths_are_local_and_contained() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        for value in [
            "../Cargo.toml",
            "/Cargo.toml",
            "https://example.org/file",
            "",
            "missing",
        ] {
            assert!(local_file(&root, value).is_err());
        }
        assert!(local_file(&root, "Cargo.toml").is_ok());
    }
    #[test]
    fn layout_and_cardinality_have_explicit_scopes() {
        assert!(layouts().iter().any(|v| v["type"] == "SeasonStats"));
        let summary = strings(["EDM", "EDM", "BOS"].into_iter());
        assert_eq!(summary["occurrences"], 3);
        assert_eq!(summary["distinct"], 2);
        assert_eq!(summary["content_bytes"], 9);
        assert_eq!(summary["distinct_content_bytes"], 6);
    }

    #[test]
    fn duplicate_bios_follow_pinned_last_row_wins_policy() {
        let bio = json!({"playerId":1,"skaterFullName":"Sample Player","lastName":"Player",
            "positionCode":"C","currentTeamAbbrev":"EDM","gamesPlayed":10,"goals":2,"assists":3,"points":5});
        let mut last = bio.clone();
        last["skaterFullName"] = "Updated Player".into();
        let package: SeasonPackage = serde_json::from_value(json!({
            "schema_version":1,"season":20252026,"season_type":"regular","source":"test",
            "observed_at":null,"fetched_at":null,"bios":[bio,last],"stats":[],"goalies":[]
        }))
        .unwrap();
        let bytes = serde_json::to_vec(&package).unwrap();
        let repo = normalize(&package).unwrap();
        assert_eq!(repo.identities_len(), 1);
        assert_eq!(repo.stats_len(), 1);
        assert_eq!(
            repo.identity(PlayerId(1)).unwrap().full_name,
            "Updated Player"
        );
        check_engine(&bytes, &repo).unwrap();
    }

    fn validator_fixture() -> Value {
        // Fabricated structural fixture, never measurement evidence.
        let allocation = json!({"retained_requested_bytes":10,"peak_requested_bytes":10,
            "cumulative_requested_bytes":10,"allocation_calls":1,"elapsed_ns":1});
        let packages:Vec<_>=(0..75).map(|i|json!({
            "manifest":{"id":format!("fixture-{i}"),"season":20252026,"season_type":"regular",
                "source":"fixture","url":"fixture.json","sha256":"a".repeat(64),"bytes":1,"skaters":1,"goalies":0},
            "parsing":allocation,"normalization":allocation,"inventory":{"stats_rows":1,"identities":1,
                "optional_present":{"realtime":0,"advanced":0,"goalie":0,"time_on_ice":0,"goals_for_against":0,
                    "goalie_advanced":0,"goalie_saves_by_strength":0,"goalie_bios":0},
                "source_vector_capacity_bytes":1,"source_vector_len_bytes":1}
        })).collect();
        json!({"schema_version":1,"experiment":"MISER-EXP-002","scope":"native-real-corpus-inventory",
            "icelines_revision":SOURCE,"miser_revision":"b".repeat(40),"catalog_sha256":CATALOG_SHA256,
            "adapter_lock_sha256":"d".repeat(64),"miser_dirty":false,"pointer_bits":64,"package_count":75,
            "allocator":"std::alloc::System with requested-byte counters","rustc":"rustc fixture","platform":"fixture","profile":"release",
            "layouts":layouts(),"season_stats_fields":season_fields(),
            "input_buffers_bytes_excluded":75,"cross_package_identities":{"observations":75},"packages":packages,
            "engine_first_eight":{"packages_loaded":8,"allocation":allocation,"resident":["a".repeat(64)]},
            "engine_all_75":{"packages_loaded":75,"allocation":allocation,"resident":["b".repeat(64)]}})
    }

    #[test]
    fn report_rejects_bad_provenance_counts_occupancy_bounds_and_residency() {
        assert!(validate_report(&validator_fixture()).is_ok());
        let mut malformed = validator_fixture();
        malformed["packages"][0]["engine_semantics"] = json!({});
        assert!(validate_report(&malformed).is_err());
        for (path, value) in [
            ("/scope", json!("whole-browser")),
            ("/package_count", json!(74)),
            ("/input_buffers_bytes_excluded", json!(76)),
            ("/packages/0/inventory/optional_present/goalie", json!(2)),
            ("/packages/0/normalization/peak_requested_bytes", json!(9)),
            ("/engine_all_75/resident", json!(vec!["a".repeat(64); 9])),
            ("/packages/1/manifest/id", json!("fixture-0")),
            ("/season_stats_fields/0/offset", json!(u64::MAX)),
            ("/profile", json!("browser")),
        ] {
            let mut report = validator_fixture();
            *report.pointer_mut(path).unwrap() = value;
            assert!(validate_report(&report).is_err(), "{path}");
        }
    }
}
