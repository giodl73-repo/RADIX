//! EXP022: alias-aware explicit owner accounting. Heap and OS metrics are separate.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs::File,
    io::{self, BufReader},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn number(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned counter"))
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| fail("owner byte overflow"))
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn dataset(d: &Value, buffers: &mut BTreeMap<u64, u64>) -> Result<()> {
    if d.is_null() {
        return Ok(());
    }
    let index = number(&d["buffer_index"])?;
    let backing = number(&d["buffer_bytes"])?;
    if add(number(&d["byte_offset"])?, number(&d["bytes"])?)? > backing
        || d["id"].as_str().is_none()
        || d["revision"].as_str().is_none()
    {
        return Err(fail("invalid dataset view/identity"));
    }
    if let Some(old) = buffers.insert(index, backing)
        && old != backing
    {
        return Err(fail("shared backing length mismatch"));
    }
    Ok(())
}
fn owners(o: &Value) -> Result<Value> {
    let residents = array(&o["residents"])?;
    if residents.len() > 8
        || number(&o["resident_count"])? != residents.len() as u64
        || number(&o["catalog_count"])? != 75
        || number(&o["saved_count"])? != 0
        || number(&o["pending_requests"])? != 0
    {
        return Err(fail("unexpected resident/catalog/pending/saved count"));
    }
    let mut buffers = BTreeMap::new();
    let mut revisions = BTreeSet::new();
    let mut resident_bytes = 0;
    for d in residents {
        dataset(d, &mut buffers)?;
        if !revisions.insert(
            d["revision"]
                .as_str()
                .ok_or_else(|| fail("missing revision"))?,
        ) {
            return Err(fail("duplicate resident revision"));
        }
        resident_bytes = add(resident_bytes, number(&d["bytes"])?)?;
    }
    dataset(&o["active"], &mut buffers)?;
    dataset(&o["recovery"], &mut buffers)?;
    if buffers.keys().copied().collect::<Vec<_>>() != (0..buffers.len() as u64).collect::<Vec<_>>()
        || number(&o["unique_dataset_buffers"])? != buffers.len() as u64
        || number(&o["unique_dataset_backing_bytes"])?
            != buffers.values().try_fold(0, |a, b| add(a, *b))?
    {
        return Err(fail("unique owner accounting mismatch"));
    }
    for (key, flag) in [
        ("active", "active_object_is_resident"),
        ("recovery", "recovery_object_is_resident"),
    ] {
        let alias = o[flag]
            .as_bool()
            .ok_or_else(|| fail("missing alias flag"))?;
        if alias && (o[key].is_null() || !residents.contains(&o[key])) {
            return Err(fail("declared resident alias inconsistent"));
        }
    }
    let viewport = number(&o["viewport_rows"])?;
    if o["result_rows"].is_null() {
        if viewport != 0 || o["viewport_aliases_result"] != false {
            return Err(fail("stale viewport after result clear"));
        }
    } else if number(&o["result_rows"])? != viewport || o["viewport_aliases_result"] != true {
        return Err(fail("result/viewport reference alias mismatch"));
    }
    if number(&o["presentation_pool"])? > viewport.min(44) {
        return Err(fail("presentation exceeds viewport bound"));
    }
    Ok(
        json!({"resident_count":residents.len(),"resident_view_bytes":resident_bytes,"unique_dataset_backing_bytes":o["unique_dataset_backing_bytes"],"unique_dataset_buffers":buffers.len(),"active":o["active"],"recovery":o["recovery"],"viewport_rows":viewport,"presentation_pool":o["presentation_pool"],"viewport_aliases_result":o["viewport_aliases_result"]}),
    )
}
fn heap(v: &Value) -> Result<()> {
    for k in [
        "usedSize",
        "totalSize",
        "embedderHeapUsedSize",
        "backingStorageSize",
    ] {
        if v[k].as_f64().is_none_or(|x| !x.is_finite() || x < 0.0) {
            return Err(fail("missing/negative heap metric"));
        }
    }
    if v["usedSize"].as_f64() > v["totalSize"].as_f64() {
        return Err(fail("heap used exceeds allocated"));
    }
    Ok(())
}
fn checkpoint(c: &Value, expected: &str, rows: Option<u64>) -> Result<Value> {
    if c["checkpoint"] != expected
        || c["diagnostic"] != true
        || c["pause"]["function"] != "updateState"
        || !array(&c["pause"]["scopes"])?.contains(&json!("module"))
        || array(&c["pause"]["hit_breakpoints"])?.len() != 1
    {
        return Err(fail("invalid checkpoint/frame provenance"));
    }
    let owner = owners(&c["owners"])?;
    if c["owners"]["result_rows"].as_u64() != rows {
        return Err(fail("complete committed result mismatch"));
    }
    heap(&c["page_heap_before"])?;
    heap(&c["page_heap_after"])?;
    let mut ids = BTreeSet::new();
    ids.insert(
        c["page_isolate"]
            .as_str()
            .ok_or_else(|| fail("missing page isolate"))?,
    );
    let mut worker_count = 0;
    let mut wasm = Value::Null;
    let mut required_heap = Value::Null;
    let targets = array(&c["targets"])?;
    let mut target_ids = BTreeSet::new();
    for isolate in array(&c["isolates"])? {
        let target = isolate["target_id"]
            .as_str()
            .ok_or_else(|| fail("missing target"))?;
        if !target_ids.insert(target)
            || !targets.iter().any(|t| {
                t["targetId"] == target
                    && t["type"] == isolate["type"]
                    && t["url"] == isolate["url"]
            })
        {
            return Err(fail("target identity mismatch"));
        }
        let required = isolate["type"] == "worker"
            && isolate["url"]
                .as_str()
                .is_some_and(|s| s.ends_with("/src/worker.js"));
        if !isolate["error"].is_null() {
            if required {
                return Err(fail("required worker metrics failed"));
            }
            continue;
        }
        if !ids.insert(
            isolate["isolate"]
                .as_str()
                .ok_or_else(|| fail("missing isolate"))?,
        ) {
            return Err(fail("duplicate isolate; metrics may overlap"));
        }
        heap(&isolate["heap_before"])?;
        heap(&isolate["heap_after"])?;
        if required {
            worker_count += 1;
            let capacity = number(&isolate["wasm"]["wasm_capacity_bytes"])?;
            if capacity == 0 || capacity % 65536 != 0 {
                return Err(fail("invalid WASM page capacity"));
            }
            wasm = json!(capacity);
            required_heap = isolate["heap_before"].clone();
        }
    }
    if target_ids.len() != targets.len() || worker_count != usize::from(expected != "startup") {
        return Err(fail("missing/extra engine target; unavailable is not zero"));
    }
    Ok(
        json!({"checkpoint":expected,"owners":owner,"page_heap_before":c["page_heap_before"],"page_heap_after":c["page_heap_after"],"engine_heap_before":required_heap,"wasm_capacity_bytes":wasm,"distinct_observed_isolates":ids.len(),"raw_isolates":c["isolates"]}),
    )
}
fn read(p: &Path) -> Result<Value> {
    let f = File::open(p)?;
    if f.metadata()?.len() > 16 << 20 {
        return Err(fail("report exceeds bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(f))?)
}
fn analyze(dir: &Path) -> Result<Value> {
    let r = read(&dir.join("report.json"))?;
    if r["experiment"] != "MISER-EXP-022"
        || r["diagnostic"] != true
        || r["completed"] != true
        || r["post_binding_no_new_samples"] != true
        || r["missing_sampled_phases"] != json!([])
    {
        return Err(fail("not complete diagnostic"));
    }
    let packages = array(&r["packages"])?;
    let checkpoints = array(&r["ownership_checkpoints"])?;
    if packages.len() != 75
        || checkpoints.len() != 7
        || array(&r["memory"])?.len() != 82
        || array(&r["warm_query_ms"])?.len() != 20
    {
        return Err(fail("incomplete full workload"));
    }
    let expected = [
        ("startup", None),
        ("package8", Some(number(&packages[7]["rows"])?)),
        ("package75", Some(number(&packages[74]["rows"])?)),
        ("archive_regular", Some(905)),
        ("archive_playoff", Some(332)),
        (
            "queries_settled",
            Some(number(&r["owner_expected_warm_rows"])?),
        ),
        ("engine_restarted", None),
    ];
    let mut output = Vec::new();
    for (c, (name, rows)) in checkpoints.iter().zip(expected) {
        output.push(checkpoint(c, name, rows)?);
    }
    if number(&checkpoints[0]["owners"]["resident_count"])? != 0
        || number(&checkpoints[6]["owners"]["resident_count"])? != 0
        || !checkpoints[0]["owners"]["active"].is_null()
        || !checkpoints[6]["owners"]["active"].is_null()
        || checkpoints[6]["owners"]["recovery"].is_null()
    {
        return Err(fail("cold/recovery ownership mismatch"));
    }
    for c in &checkpoints[1..6] {
        if number(&c["owners"]["resident_count"])? != 8
            || c["owners"]["active_object_is_resident"] != true
        {
            return Err(fail("eight resident/active alias mismatch"));
        }
    }
    Ok(
        json!({"experiment":"MISER-EXP-022","artifact":r["artifact"],"archive":r["archive"],"browser":r["browser"],"checkpoints":output,"diagnostic_private_peak":r["sampled_peak_private_bytes"],"diagnostic_working_set_peak":r["sampled_peak_working_set_bytes"],"warm_maximum_ms":array(&r["warm_query_ms"])?.iter().filter_map(Value::as_f64).reduce(f64::max),"interpretation":"Explicit owner buffers, V8 heap/allocated/embedder/backing and WASM capacity are distinct and may overlap; no sum or normal acceptance claim."}),
    )
}
fn main() -> Result<()> {
    let dirs: Vec<_> = std::env::args().skip(1).collect();
    if dirs.len() != 2 {
        return Err(fail(
            "provide two full renderer owner diagnostic directories",
        ));
    }
    let runs = dirs
        .iter()
        .map(|d| analyze(Path::new(d)))
        .collect::<Result<Vec<_>>>()?;
    for field in ["artifact", "archive", "browser"] {
        if runs[0][field] != runs[1][field] {
            return Err(fail("repeated input identity mismatch"));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"experiment":"MISER-EXP-022","runs":runs}))?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        let d = json!({"id":"p","revision":"r","bytes":10,"buffer_bytes":12,"byte_offset":2,"buffer_index":0});
        json!({"resident_count":1,"residents":[d],"active":d,"recovery":null,"unique_dataset_buffers":1,"unique_dataset_backing_bytes":12,"active_object_is_resident":true,"recovery_object_is_resident":false,"result_rows":100,"viewport_rows":100,"viewport_aliases_result":true,"presentation_pool":44,"pending_requests":0,"catalog_count":75,"saved_count":0})
    }
    #[test]
    fn counts_aliased_backing_once() {
        let o = owners(&fixture()).unwrap();
        assert_eq!(o["unique_dataset_backing_bytes"], 12);
        assert_eq!(o["resident_view_bytes"], 10);
    }
    #[test]
    fn rejects_hidden_buffer_bytes_and_bad_view() {
        let mut o = fixture();
        o["unique_dataset_backing_bytes"] = json!(24);
        assert!(owners(&o).is_err());
        o = fixture();
        o["active"]["byte_offset"] = json!(3);
        assert!(owners(&o).is_err());
    }
    #[test]
    fn rejects_false_alias_and_duplicate_revision() {
        let mut o = fixture();
        o["viewport_aliases_result"] = json!(false);
        assert!(owners(&o).is_err());
        o = fixture();
        o["resident_count"] = json!(2);
        let duplicate = o["active"].clone();
        o["residents"].as_array_mut().unwrap().push(duplicate);
        assert!(owners(&o).is_err());
    }
    #[test]
    fn recovery_distinct_backing_is_retained() {
        let mut o = fixture();
        o["recovery"] = o["active"].clone();
        o["recovery"]["buffer_index"] = json!(1);
        o["unique_dataset_buffers"] = json!(2);
        o["unique_dataset_backing_bytes"] = json!(24);
        assert_eq!(owners(&o).unwrap()["unique_dataset_backing_bytes"], 24);
    }
    #[test]
    fn rejects_overflow_and_stale_viewport() {
        assert!(add(u64::MAX, 1).is_err());
        let mut o = fixture();
        o["result_rows"] = Value::Null;
        assert!(owners(&o).is_err());
    }
    #[test]
    fn heap_fields_remain_separate_and_required() {
        let mut h =
            json!({"usedSize":10,"totalSize":20,"embedderHeapUsedSize":5,"backingStorageSize":30});
        assert!(heap(&h).is_ok());
        h["usedSize"] = json!(21);
        assert!(heap(&h).is_err());
        h["usedSize"] = json!(10);
        h["backingStorageSize"] = Value::Null;
        assert!(heap(&h).is_err());
    }
}
