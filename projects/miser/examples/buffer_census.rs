//! Validate call/byte accounting against the verified catalog, not a heap profiler.
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    error::Error,
    fs::File,
    io::{self, BufReader},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn read(path: &Path) -> Result<Value> {
    let f = File::open(path)?;
    if f.metadata()?.len() > 32 << 20 {
        return Err(fail("input exceeds bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(f))?)
}
#[derive(Deserialize)]
struct Group {
    calls: u64,
    input_bytes: u64,
    not_collected_buffers: u64,
    not_collected_bytes: u64,
    nonzero_offsets: u64,
}
const CHECKPOINTS: [&str; 9] = [
    "catalog_ready",
    "after_1",
    "after_8",
    "after_9",
    "after_75",
    "archive_regular",
    "archive_playoff",
    "queries_settled",
    "engine_restarted",
];
fn validate(report: &Value, catalog: &Value) -> Result<Value> {
    if report["completed"] != true {
        return Err(fail("incomplete workload"));
    }
    let packages = catalog["packages"]
        .as_array()
        .ok_or_else(|| fail("catalog packages missing"))?;
    let loaded = report["packages"]
        .as_array()
        .ok_or_else(|| fail("loaded packages missing"))?;
    if packages.len() != 75 || loaded.len() != 75 {
        return Err(fail("wrong package count"));
    }
    let mut ids = BTreeSet::new();
    for (p, l) in packages.iter().zip(loaded) {
        let id = p["id"].as_str().ok_or_else(|| fail("missing package ID"))?;
        if !ids.insert(id)
            || p["id"] != l["id"]
            || p["skaters"] != l["rows"]
            || !matches!(l["resident_windows"].as_u64(), Some(1..=8))
        {
            return Err(fail("wrong package order/rows/residency"));
        }
    }
    let imports = report["imports"]
        .as_array()
        .ok_or_else(|| fail("missing imports"))?;
    if imports.len() != 2
        || imports[0]["season_type"] != "regular"
        || imports[0]["rows"] != 905
        || imports[1]["season_type"] != "playoff"
        || imports[1]["rows"] != 332
        || report["warm_query_ms"]
            .as_array()
            .is_none_or(|v| v.len() != 20)
        || report["missing_sampled_phases"] != json!([])
    {
        return Err(fail("incomplete import/query/sample coverage"));
    }
    let stages = report["buffer_census"]
        .as_array()
        .ok_or_else(|| fail("missing census"))?;
    if stages
        .iter()
        .map(|s| s["checkpoint"].as_str().unwrap_or(""))
        .ne(CHECKPOINTS)
    {
        return Err(fail("wrong checkpoint order"));
    }
    let mut output = Vec::new();
    let mut previous_bytes = 0;
    for (i, s) in stages.iter().enumerate() {
        if s["dropped"] != 0 {
            return Err(fail("dropped census entries"));
        }
        let g:Group=serde_json::from_value(s["groups"].get("acquisition_digest").cloned().unwrap_or(json!({"calls":0,"input_bytes":0,"not_collected_buffers":0,"not_collected_bytes":0,"nonzero_offsets":0})))?;
        if s["groups"]
            .as_object()
            .is_none_or(|m| m.keys().any(|k| k != "acquisition_digest"))
        {
            return Err(fail("unattributed digest caller"));
        }
        let count = match i {
            0 => 0,
            1 => 1,
            2 => 8,
            3 => 9,
            _ => 75,
        };
        let expected_calls = 3 * count as u64
            + if i >= 6 {
                2
            } else if i >= 5 {
                1
            } else {
                0
            };
        let expected_bytes =
            packages
                .iter()
                .take(count)
                .try_fold(0u64, |total, p| -> Result<u64> {
                    let raw = p["bytes"]
                        .as_u64()
                        .ok_or_else(|| fail("missing canonical bytes"))?;
                    let wire = p["transport"]["bytes"]
                        .as_u64()
                        .ok_or_else(|| fail("missing gzip bytes"))?;
                    total
                        .checked_add(
                            raw.checked_mul(2)
                                .and_then(|v| v.checked_add(wire))
                                .ok_or_else(|| fail("byte overflow"))?,
                        )
                        .ok_or_else(|| fail("byte overflow"))
                })?;
        if g.calls != expected_calls
            || (i <= 4 && g.input_bytes != expected_bytes)
            || g.input_bytes < previous_bytes
            || g.not_collected_buffers > g.calls
            || g.not_collected_bytes > g.input_bytes
            || g.nonzero_offsets != 0
        {
            return Err(fail("invalid digest byte/call accounting"));
        }
        if (i == 5 || i == 6)
            && !(1..=100 * 1024 * 1024).contains(&(g.input_bytes - previous_bytes))
        {
            return Err(fail("invalid imported digest input"));
        }
        if i >= 7 && g.input_bytes != previous_bytes {
            return Err(fail("unexpected query/restart digest"));
        }
        previous_bytes = g.input_bytes;
        output.push(json!({"checkpoint":CHECKPOINTS[i],"calls":g.calls,"explicit_clone_input_bytes":g.input_bytes,"not_collected_buffers":g.not_collected_buffers,"not_collected_bytes":g.not_collected_bytes}));
    }
    Ok(
        json!({"browser":report["browser"],"artifact":report["artifact"],"source_memory_sha256":report["source_memory_sha256"],"source_acquisition_sha256":report["source_acquisition_sha256"],"stages":output,"instrumented_peak_private_bytes":report["sampled_peak_private_bytes"],"scope":"Cumulative main-context explicit JS digest input clones in this verified source; weak observations are not exact liveness. Not native/RSS/normal acceptance."}),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err(fail("provide two reports and verified catalog"));
    }
    let catalog = read(Path::new(&args[2]))?;
    let runs = args[..2]
        .iter()
        .map(|p| validate(&read(Path::new(p))?, &catalog))
        .collect::<Result<Vec<_>>>()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"experiment":"MISER-EXP-017","runs":runs}))?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Value, Value) {
        let packages = (0..75)
            .map(|i| json!({"id":format!("p{i}"),"bytes":10,"transport":{"bytes":5},"skaters":1}))
            .collect::<Vec<_>>();
        let mut report = json!({"completed":true,"packages":packages.iter().map(|p|json!({"id":p["id"],"rows":1,"resident_windows":8})).collect::<Vec<_>>(),"imports":[{"season_type":"regular","rows":905},{"season_type":"playoff","rows":332}],"warm_query_ms":vec![1;20],"missing_sampled_phases":[]});
        report["buffer_census"]=json!(CHECKPOINTS.iter().enumerate().map(|(i,c)|{let n=match i{0=>0,1=>1,2=>8,3=>9,_=>75};let extra=if i>=6{2}else if i>=5{1}else{0};json!({"checkpoint":c,"dropped":0,"groups":{"acquisition_digest":{"calls":3*n+extra,"input_bytes":25*n+extra,"not_collected_buffers":0,"not_collected_bytes":0,"nonzero_offsets":0}}})}).collect::<Vec<_>>());
        (report, json!({"packages":packages}))
    }
    #[test]
    fn rejects_wrong_byte_accounting_and_dropped_records() {
        let (r, c) = fixture();
        assert!(validate(&r, &c).is_ok());
        let mut wrong = r.clone();
        wrong["buffer_census"][2]["groups"]["acquisition_digest"]["input_bytes"] = json!(199);
        assert!(validate(&wrong, &c).is_err());
        let mut wrong = r;
        wrong["buffer_census"][2]["dropped"] = json!(1);
        assert!(validate(&wrong, &c).is_err());
    }
    #[test]
    fn rejects_checkpoint_order_and_incomplete_workload() {
        let (mut r, c) = fixture();
        r["buffer_census"]
            .as_array_mut()
            .expect("stages")
            .swap(1, 2);
        assert!(validate(&r, &c).is_err());
        let (mut r, c) = fixture();
        r["packages"].as_array_mut().expect("packages").pop();
        assert!(validate(&r, &c).is_err());
    }
}
