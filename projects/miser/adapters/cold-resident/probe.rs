//! Actual native cache prototype: full lifecycle parity, owner peaks and signed switch scopes.
mod allocator;
use icelines_wasm::{BrowserEngine, QueryRequest};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    hint::black_box,
    io::Write,
    path::Path,
    time::Instant,
};
#[global_allocator]
static ALLOCATOR: allocator::MeasuredSystem = allocator::MeasuredSystem;
type Result<T, E = String> = std::result::Result<T, E>;
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Serialize)]
struct Switch {
    key_index: usize,
    elapsed_ns: u64,
    live_delta: i128,
    peak_over_start: u64,
    peak_engine_requested_bytes: u64,
    allocation_calls: u64,
    cumulative_requested_bytes: u64,
    query_results_sha256: [u8; 32],
}
fn counter_contract() -> Result<()> {
    let s = allocator::Scope::start();
    let b = black_box(vec![0u8; 4096]);
    let p = s.finish_signed();
    drop(b);
    if p.0 != 4096 || p.1 != 4096 || p.2 != 1 || p.3 != 4096 {
        return Err("positive signed counter contract".into());
    }
    let b = black_box(vec![0u8; 4096]);
    let s = allocator::Scope::start();
    drop(b);
    let p = s.finish_signed();
    if p.0 != -4096 || p.1 != 0 || p.2 != 0 || p.3 != 0 {
        return Err("negative signed counter contract".into());
    }
    let p = allocator::Scope::start().finish_signed();
    if p != (0, 0, 0, 0) {
        return Err("zero signed counter contract".into());
    }
    Ok(())
}
fn requests() -> Vec<QueryRequest> {
    let mut queries = Vec::new();
    for sort in ["points", "goals", "assists", "gp", "pace"] {
        for (filter, minimum_games) in [("", Some(0)), ("country=CAN", Some(10))] {
            queries.push(QueryRequest {
                filter: filter.into(),
                sort: sort.into(),
                goalies: false,
                minimum_games,
                today: "2026-10-17".into(),
            });
        }
    }
    for sort in ["wins", "save_pct", "gaa", "gp"] {
        for (filter, minimum_games) in [("", Some(0)), ("country=CAN", None)] {
            queries.push(QueryRequest {
                filter: filter.into(),
                sort: sort.into(),
                goalies: true,
                minimum_games,
                today: "2026-10-17".into(),
            });
        }
    }
    queries.push(QueryRequest {
        filter: "(goals>=1 OR assists>=1) AND NOT (games<10)".into(),
        sort: "pace".into(),
        goalies: false,
        minimum_games: Some(0),
        today: "2026-10-17".into(),
    });
    queries.push(QueryRequest {
        filter: "country IN (CAN,USA)".into(),
        sort: "save_pct".into(),
        goalies: true,
        minimum_games: Some(0),
        today: "2026-10-17".into(),
    });
    queries
}
fn semantics(engine: &BrowserEngine, queries: &[QueryRequest]) -> Result<Value, String> {
    let exported = engine.export_package().map_err(|_| "export failed")?;
    let mut digest = Sha256::new();
    let mut counts = Vec::new();
    let mut ids = BTreeSet::new();
    for query in queries {
        let result = engine.execute(query).map_err(|e| e.to_string())?;
        counts.push(result.rows.len());
        ids.extend(result.rows.iter().map(|row| row.player_id));
        digest.update(serde_json::to_vec(&result).map_err(|e| e.to_string())?);
    }
    let mut details = Sha256::new();
    for id in &ids {
        details.update(
            engine
                .player_detail(*id)
                .map_err(|_| "player detail failed")?
                .as_bytes(),
        );
    }
    Ok(
        json!({"metadata_sha256":hash(engine.package_metadata().map_err(|_|"metadata failed")?.as_bytes()),"player_detail_count":ids.len(),"player_details_sha256":format!("{:x}",details.finalize()),"export_sha256":hash(&exported),"query_results_sha256":format!("{:x}",digest.finalize()),"query_row_counts":counts,"resident":serde_json::from_str::<Value>(&engine.resident_revisions()).map_err(|e|e.to_string())?}),
    )
}

fn lifecycle(buffers: &[Vec<u8>], queries: &[QueryRequest]) -> Result<Value> {
    let mut engine = BrowserEngine::new();
    let mut states = Vec::new();
    let mut first = None;
    for (i, b) in buffers.iter().enumerate() {
        let revision = engine.load_bytes(b).map_err(error)?;
        if revision != hash(b) {
            return Err("raw revision changed".into());
        }
        if i == 0 {
            first = Some(revision);
        }
        states.push(json!({"stage":format!("load-{i}"),"semantics":semantics(&engine,queries)?}));
    }
    let keys: Vec<String> = serde_json::from_str(&engine.resident_revisions()).map_err(error)?;
    if keys.len() != 8 {
        return Err("not eight residents".into());
    }
    for cycle in 0..2 {
        for (i, key) in keys.iter().enumerate() {
            engine.miser_select_revision(key).map_err(error)?;
            states.push(json!({"stage":format!("select-{cycle}-{i}"),"semantics":semantics(&engine,queries)?}));
        }
    }
    let before = semantics(&engine, queries)?;
    if engine
        .miser_select_revision(first.as_ref().unwrap())
        .is_ok()
        || semantics(&engine, queries)? != before
    {
        return Err("evicted selection changed state".into());
    }
    for (i, bytes) in buffers.iter().take(2).enumerate() {
        let mut v: Value = serde_json::from_slice(bytes).map_err(error)?;
        v["source"] = json!(format!("miser-cold-import-{i}"));
        let b = serde_json::to_vec(&v).map_err(error)?;
        let revision = engine.load_bytes(&b).map_err(error)?;
        if revision != hash(&b) {
            return Err("import raw revision drift".into());
        }
        states.push(json!({"stage":format!("import-{i}"),"semantics":semantics(&engine,queries)?}));
    }
    let before = semantics(&engine, queries)?;
    let mut bad: Value = serde_json::from_slice(&buffers[0]).map_err(error)?;
    bad["schema_version"] = json!(2);
    let mut invalid = vec![b"[".to_vec(), serde_json::to_vec(&bad).map_err(error)?];
    bad["schema_version"] = json!(1);
    bad["source"] = json!("");
    invalid.push(serde_json::to_vec(&bad).map_err(error)?);
    for b in invalid {
        if engine.load_bytes(&b).is_ok() || semantics(&engine, queries)? != before {
            return Err("invalid refresh altered active/LRU".into());
        }
    }
    let keys: Vec<String> = serde_json::from_str(&engine.resident_revisions()).map_err(error)?;
    engine.unload_active();
    if engine.execute(&queries[0]).is_ok() {
        return Err("unload still queryable".into());
    }
    states.push(json!({"stage":"unload","residents":serde_json::from_str::<Value>(&engine.resident_revisions()).map_err(error)?}));
    engine.miser_select_revision(&keys[0]).map_err(error)?;
    states.push(json!({"stage":"select-after-unload","semantics":semantics(&engine,queries)?}));
    Ok(json!({"states":states,"rejected_input_and_selection_preserved":true}))
}
fn memory(buffers: &[Vec<u8>], queries: &[QueryRequest]) -> Result<Value> {
    let keys: Vec<_> = buffers[buffers.len() - 8..]
        .iter()
        .map(|b| hash(b))
        .collect();
    let mut switches = Vec::with_capacity(16);
    black_box(Instant::now());
    let baseline = allocator::live_requested_bytes();
    let scope = allocator::Scope::start();
    let mut engine = BrowserEngine::new();
    for b in buffers {
        black_box(engine.load_bytes(b).map_err(error)?);
    }
    let a = scope.finish();
    let mut owner = a.0;
    for step in 0..16 {
        let index = step % 8;
        let scope = allocator::Scope::start();
        let tick = Instant::now();
        engine.miser_select_revision(&keys[index]).map_err(error)?;
        let elapsed_ns = tick.elapsed().as_nanos().try_into().map_err(error)?;
        let (delta, peak, calls, cumulative) = scope.finish_signed();
        let peak_owner = owner.checked_add(peak).ok_or("owner peak overflow")?;
        owner = (i128::from(owner) + delta).try_into().map_err(error)?;
        let mut digest = Sha256::new();
        for q in queries {
            let r = engine.execute(q).map_err(error)?;
            digest.update(serde_json::to_vec(&r).map_err(error)?);
        }
        switches.push(Switch {
            key_index: index,
            elapsed_ns,
            live_delta: delta,
            peak_over_start: peak,
            peak_engine_requested_bytes: peak_owner,
            allocation_calls: calls,
            cumulative_requested_bytes: cumulative,
            query_results_sha256: digest.finalize().into(),
        });
    }
    drop(engine);
    let post = allocator::live_requested_bytes();
    if post != baseline {
        return Err(format!("post-drop drift:{} vs{}", post, baseline));
    }
    Ok(
        json!({"packages_loaded":buffers.len(),"retained_requested_bytes":a.0,"construction_peak_requested_bytes":a.1,"construction_calls":a.2,"construction_cumulative_requested_bytes":a.3,"switches":switches,"post_drop_delta":0}),
    )
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: CORPUS NEW_REPORT".into());
    }
    let root = Path::new(&args[0]);
    let out = Path::new(&args[1]);
    if out.exists() {
        return Err("output exists".into());
    }
    counter_contract()?;
    let b = fs::read(root.join("catalog.json")).map_err(error)?;
    if hash(&b) != "77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206" {
        return Err("catalog differs".into());
    }
    let c: Value = serde_json::from_slice(&b).map_err(error)?;
    let entries = c["packages"].as_array().ok_or("missing catalog")?;
    if entries.len() != 75 {
        return Err("expected75".into());
    }
    let mut buffers = Vec::new();
    for e in entries {
        let p = Path::new(e["url"].as_str().ok_or("missing URL")?);
        if p.is_absolute()
            || p.components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err("unsafe URL".into());
        }
        let b = fs::read(root.join(p)).map_err(error)?;
        if e["bytes"].as_u64() != Some(b.len() as u64) || e["sha256"] != hash(&b) {
            return Err("payload differs".into());
        }
        buffers.push(b);
    }
    let queries = requests();
    let semantics = lifecycle(&buffers, &queries)?;
    let first = memory(&buffers[..8], &queries)?;
    let final_state = memory(&buffers, &queries)?;
    let result = json!({"experiment":"MISER-EXP-024","sparse":cfg!(feature="sparse-storage"),"cold":cfg!(feature="cold-residents"),"semantics":semantics,"first_eight":first,"all75":final_state,"scope":"Native actual-engine prototype; requested heap and CPU only, not WASM/browser/mobile adoption"});
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out)
        .map_err(error)?;
    serde_json::to_writer_pretty(&mut f, &result).map_err(error)?;
    writeln!(f).map_err(error)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    run().map_err(Into::into)
}
