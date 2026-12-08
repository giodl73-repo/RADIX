//! Actual BrowserEngine semantic replay and scoped native requested allocations.
use super::*;
use std::io::Write;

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
fn sweep(buffers: &[Vec<u8>], queries: &[QueryRequest]) -> Result<Value, String> {
    let (engine, allocation) = measured(|| {
        let mut engine = BrowserEngine::new();
        for bytes in buffers {
            black_box(engine.load_bytes(bytes).map_err(|e| e.to_string())?);
        }
        Ok(engine)
    })?;
    let resident: Value =
        serde_json::from_str(&engine.resident_revisions()).map_err(|e| e.to_string())?;
    let (query_digest, query_20) = measured(|| {
        let mut digest = Sha256::new();
        for query in queries {
            let result = engine.execute(query).map_err(|e| e.to_string())?;
            digest.update(serde_json::to_vec(&result).map_err(|e| e.to_string())?);
        }
        Ok(<[u8; 32]>::from(digest.finalize()))
    })?;
    Ok(
        json!({"packages_loaded":buffers.len(),"allocation":allocation,"query_20":query_20,"query_results_sha256":query_digest.iter().map(|b|format!("{b:02x}")).collect::<String>(),"resident":resident}),
    )
}
pub(super) fn run(root: &Path, output: &Path) -> Result<(), String> {
    if output.exists() {
        return Err("output already exists".into());
    }
    let revision = text_command(&["git", "rev-parse", "HEAD"])?;
    if !text_command(&["git", "status", "--porcelain"])?.is_empty() {
        return Err("commit and clean MISER before evidence".into());
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let bytes = fs::read(root.join("catalog.json")).map_err(|e| e.to_string())?;
    if hash(&bytes) != CATALOG_SHA256 {
        return Err("catalog hash changed".into());
    }
    let catalog: Catalog = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if catalog.schema_version != 1 || catalog.packages.len() != 75 {
        return Err("expected pinned75 corpus".into());
    }
    let mut buffers = Vec::new();
    for entry in &catalog.packages {
        let bytes = fs::read(local_file(&root, &entry.url)?).map_err(|e| e.to_string())?;
        if bytes.len() != entry.bytes || hash(&bytes) != entry.sha256 {
            return Err("input bytes changed".into());
        }
        buffers.push(bytes);
    }
    // All source buffers and report/query allocations are outside owner scopes.
    let queries = requests();
    let first_eight = sweep(&buffers[..8], &queries)?;
    let all_75 = sweep(&buffers, &queries)?;
    let mut engine = BrowserEngine::new();
    let mut states = Vec::new();
    for (i, bytes) in buffers.iter().enumerate() {
        let revision = engine.load_bytes(bytes).map_err(|e| e.to_string())?;
        if revision != hash(bytes) {
            return Err("revision changed".into());
        }
        states.push(json!({"stage":format!("package-{}",i+1),"revision":revision,"semantics":semantics(&engine,&queries)?}));
    }
    for (i, bytes) in buffers[..2].iter().enumerate() {
        let mut value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        value["source"] = format!("miser-local-import-{}", i + 1).into();
        let imported = serde_json::to_vec(&value).map_err(|e| e.to_string())?;
        let revision = engine.load_bytes(&imported).map_err(|e| e.to_string())?;
        if revision != hash(&imported) {
            return Err("import revision changed".into());
        }
        states.push(json!({"stage":format!("local-import-{}",i+1),"revision":revision,"semantics":semantics(&engine,&queries)?}));
    }
    let before = semantics(&engine, &queries)?;
    if engine.load_bytes(b"{broken").is_ok() || semantics(&engine, &queries)? != before {
        return Err("invalid refresh changed active state".into());
    }
    let resident: Vec<String> =
        serde_json::from_str(&engine.resident_revisions()).map_err(|e| e.to_string())?;
    if resident.len() != 8 {
        return Err("residency limit changed".into());
    }
    engine
        .select_resident(&resident[0])
        .map_err(|_| "valid resident selection failed")?;
    states.push(json!({"stage":"select-resident","revision":resident[0],"semantics":semantics(&engine,&queries)?}));
    if revision != text_command(&["git", "rev-parse", "HEAD"])?
        || !text_command(&["git", "status", "--porcelain"])?.is_empty()
    {
        return Err("MISER changed during evidence".into());
    }
    let report = json!({"schema_version":1,"experiment":"MISER-EXP-010","scope":"actual-native-BrowserEngine-storage","consumer_revision":option_env!("MISER_CONSUMER_REVISION").unwrap_or(SOURCE),"consumer_manifest_sha256":option_env!("MISER_CONSUMER_MANIFEST_SHA256"),"consumer_lock_sha256":option_env!("MISER_CONSUMER_LOCK_SHA256"),"miser_revision":revision,"miser_dirty":false,"catalog_sha256":CATALOG_SHA256,"input_bytes_excluded":buffers.iter().map(Vec::len).sum::<usize>(),"platform":format!("{}-{}",env::consts::OS,env::consts::ARCH),"rustc":text_command(&["rustc","--version"])?,"profile":if cfg!(debug_assertions){"debug"}else{"release"},"allocator":"System requested-byte counters; source buffers and semantic replay excluded","first_eight":first_eight,"all_75":all_75,"queries":queries,"states":states,"invalid_refresh_preserved":true,"boundary":"native requested allocations; not RSS/WASM/browser/Android/resource acceptance or a speed claim"});
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    println!("Actual BrowserEngine75-package/20-query/export/import/reselection checks complete.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twenty_queries_cover_all_browser_sorts_and_both_player_types() {
        let queries = requests();
        assert_eq!(queries.len(), 20);
        for sort in [
            "points", "goals", "assists", "gp", "pace", "wins", "save_pct", "gaa",
        ] {
            assert!(queries.iter().any(|q| q.sort == sort));
        }
        assert_eq!(queries.iter().filter(|q| q.goalies).count(), 9);
    }
}
