//! EXP023 native diagnostic: all functional checks precede destructive field release.
#[path = "../../src/allocator.rs"]
mod allocator;
use icelines_wasm::{BrowserEngine, QueryRequest};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    error::Error,
    fs::{self, OpenOptions},
    hint::black_box,
    io::{self, Write},
    path::Path,
};
#[global_allocator]
static ALLOCATOR: allocator::MeasuredSystem = allocator::MeasuredSystem;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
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

fn semantics(buffers: &[Vec<u8>], queries: &[QueryRequest]) -> Result<Value> {
    let mut engine = BrowserEngine::new();
    for bytes in buffers {
        engine.load_bytes(bytes)?;
    }
    let keys: Vec<String> = serde_json::from_str(&engine.resident_revisions())?;
    if keys.len() != 8 {
        return Err(fail("expected eight resident identities"));
    }
    let mut digest = Sha256::new();
    let mut rows = 0usize;
    let mut details = 0usize;
    for revision in &keys {
        engine
            .select_resident(revision)
            .map_err(|_| fail("resident selection failed"))?;
        digest.update(revision.as_bytes());
        digest.update(engine.export_package().map_err(|_| fail("export failed"))?);
        digest.update(
            engine
                .package_metadata()
                .map_err(|_| fail("metadata failed"))?
                .as_bytes(),
        );
        let mut players = BTreeSet::new();
        for request in queries {
            let result = engine.execute(request)?;
            rows += result.rows.len();
            players.extend(result.rows.iter().map(|r| r.player_id));
            digest.update(serde_json::to_vec(&result)?);
        }
        for id in players {
            digest.update(
                engine
                    .player_detail(id)
                    .map_err(|_| fail("detail failed"))?
                    .as_bytes(),
            );
            details += 1;
        }
    }
    let result = json!({"resident_revisions":keys,"complete_query_rows":rows,"full_details":details,"complete_semantics_sha256":format!("{:x}",digest.finalize()),"queries_per_resident":queries.len()});
    drop(engine);
    Ok(result)
}
fn measure(buffers: &[Vec<u8>], order: &str) -> Result<Value> {
    // All input/report/query memory and first-use runtime work are outside this baseline.
    let baseline = allocator::live_requested_bytes();
    let scopes: [allocator::Scope; 6] = std::array::from_fn(|_| allocator::Scope::start());
    let [s0, s1, s2, s3, s4, s5] = scopes;
    let mut engine = BrowserEngine::new();
    for bytes in buffers {
        black_box(engine.load_bytes(bytes)?);
    }
    let envelope = engine.miser_envelope_bytes();
    let a0 = s0.finish();
    let stages = match order {
        "repositories-first" => [0, 1, 2, 3],
        "sources-first" => [2, 3, 0, 1],
        _ => return Err(fail("unknown release order")),
    };
    let release = |engine: &mut BrowserEngine, n| match n {
        0 => engine.miser_release_repositories(true),
        1 => engine.miser_release_repositories(false),
        2 => engine.miser_release_sources(true),
        3 => engine.miser_release_sources(false),
        _ => unreachable!(),
    };
    release(&mut engine, stages[0]);
    let a1 = s1.finish();
    release(&mut engine, stages[1]);
    let a2 = s2.finish();
    release(&mut engine, stages[2]);
    let a3 = s3.finish();
    release(&mut engine, stages[3]);
    let a4 = s4.finish();
    drop(engine);
    let a5 = s5.finish();
    let final_live = allocator::live_requested_bytes();
    let observations = [a0, a1, a2, a3, a4, a5];
    if observations
        .windows(2)
        .any(|a| a[1].0 > a[0].0 || a[1].2 != a[0].2 || a[1].3 != a[0].3)
    {
        return Err(fail("release allocated or live bytes increased"));
    }
    if a5.0 != 0 || final_live != baseline || a4.0 != u64::try_from(envelope.0 + envelope.1)? {
        return Err(fail("post-drop/envelope accounting mismatch"));
    }
    let names = [
        "inactive_repositories",
        "active_repository",
        "inactive_sources",
        "active_source",
    ];
    let mut components = [0u64; 4];
    for (i, kind) in stages.iter().enumerate() {
        components[*kind] = observations[i]
            .0
            .checked_sub(observations[i + 1].0)
            .ok_or_else(|| fail("release byte underflow"))?;
    }
    let component_json: Value = names
        .iter()
        .zip(components)
        .map(|(n, b)| ((*n).to_owned(), json!(b)))
        .collect();
    Ok(
        json!({"packages_loaded":buffers.len(),"retained_engine_requested_bytes":a0.0,"construction_peak_requested_bytes":a0.1,"construction_calls":a0.2,"construction_cumulative_requested_bytes":a0.3,"components":component_json,"release_order":order,"remaining_envelope_bytes":a4.0,"resident_ring_buffer_bytes":envelope.0,"revision_string_capacity_bytes":envelope.1,"post_drop_requested_delta":a5.0,"release_new_calls":0,"release_new_requested_bytes":0}),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        return Err(fail("usage: probe CORPUS ORDER BACKEND NEW_REPORT"));
    }
    let expected_backend = if cfg!(feature = "sparse-storage") {
        "sparse"
    } else {
        "default"
    };
    if args[2] != expected_backend {
        return Err(fail("backend label differs from compiled feature"));
    }
    let root = Path::new(&args[0]);
    let output = Path::new(&args[3]);
    if output.exists() {
        return Err(fail("output exists"));
    }
    let catalog_bytes = fs::read(root.join("catalog.json"))?;
    if hash(&catalog_bytes) != "77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206" {
        return Err(fail(
            "catalog hash differs from pinned restored browser artifact",
        ));
    }
    let catalog: Value = serde_json::from_slice(&catalog_bytes)?;
    let entries = catalog["packages"]
        .as_array()
        .ok_or_else(|| fail("catalog packages missing"))?;
    if entries.len() != 75 {
        return Err(fail("expected75 packages"));
    }
    let mut buffers = Vec::new();
    for e in entries {
        let url = e["url"].as_str().ok_or_else(|| fail("URL missing"))?;
        if Path::new(url).is_absolute()
            || Path::new(url)
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err(fail("unsafe corpus path"));
        }
        let b = fs::read(root.join(url))?;
        if e["bytes"].as_u64() != Some(b.len() as u64)
            || e["sha256"].as_str() != Some(hash(&b).as_str())
        {
            return Err(fail("corpus bytes mismatch"));
        }
        buffers.push(b);
    }
    let queries = requests();
    let first_semantics = semantics(&buffers[..8], &queries)?;
    let final_semantics = semantics(&buffers, &queries)?;
    let first = measure(&buffers[..8], &args[1])?;
    let final_state = measure(&buffers, &args[1])?;
    let report = json!({"experiment":"MISER-EXP-023","backend":args[2],"catalog_sha256":hash(&catalog_bytes),"source_inputs_excluded_bytes":buffers.iter().map(Vec::len).sum::<usize>(),"first_eight":{"allocation":first,"semantics":first_semantics},"all75":{"allocation":final_state,"semantics":final_semantics},"scope":"Destructive native requested-byte component attribution only; semantics checked before releases on separate engine. Not a storage optimization, RSS/WASM/browser/Android acceptance or speed measurement."});
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(&mut f, &report)?;
    writeln!(f)?;
    Ok(())
}
