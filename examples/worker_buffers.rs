//! Validate staging observations without treating WeakRefs as strong liveness.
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
const STAGES: [&str; 9] = [
    "observer_ready",
    "after_1",
    "after_8",
    "after_9",
    "after_75",
    "archive_regular",
    "archive_playoff",
    "queries_settled",
    "engine_restarted",
];
fn validate(r: &Value, catalog: &Value) -> Result<Value> {
    if r["completed"] != true {
        return Err(fail("incomplete diagnostic"));
    }
    let packages = catalog["packages"]
        .as_array()
        .ok_or_else(|| fail("missing catalog"))?;
    let loaded = r["packages"]
        .as_array()
        .ok_or_else(|| fail("missing packages"))?;
    if packages.len() != 75 || loaded.len() != 75 {
        return Err(fail("wrong package count"));
    }
    let mut ids = BTreeSet::new();
    for (p, l) in packages.iter().zip(loaded) {
        let id = p["id"].as_str().ok_or_else(|| fail("missing ID"))?;
        if !ids.insert(id)
            || p["id"] != l["id"]
            || p["skaters"] != l["rows"]
            || !matches!(l["resident_windows"].as_u64(), Some(1..=8))
        {
            return Err(fail("invalid package order/rows/residency"));
        }
    }
    if r["imports"].as_array().is_none_or(|a| a.len() != 2)
        || r["imports"][0]["rows"] != 905
        || r["imports"][0]["season_type"] != "regular"
        || r["imports"][1]["rows"] != 332
        || r["imports"][1]["season_type"] != "playoff"
        || r["warm_query_ms"].as_array().is_none_or(|a| a.len() != 20)
        || r["missing_sampled_phases"] != json!([])
    {
        return Err(fail("incomplete imports/queries/sampling"));
    }
    if r["memory"].as_array().is_none_or(|a| {
        a.len() != 83
            || !a.iter().any(|p| {
                p["phase"] == "diagnostic_worker_observer"
                    && p["samples"].as_u64().is_some_and(|n| n >= 2)
            })
    }) {
        return Err(fail("priming phase not sampled"));
    }
    let mut required: BTreeSet<String> = [
        "blank_browser",
        "startup",
        "diagnostic_worker_observer",
        "archive_regular",
        "archive_playoff",
        "warm_query",
        "resident_settled",
        "engine_restarted",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    required.extend(
        packages
            .iter()
            .map(|p| format!("package_{}", p["id"].as_str().unwrap_or(""))),
    );
    let actual: BTreeSet<_> = r["memory"]
        .as_array()
        .ok_or_else(|| fail("missing phases"))?
        .iter()
        .filter_map(|p| p["phase"].as_str().map(String::from))
        .collect();
    if actual != required {
        return Err(fail("wrong sampled phase identities"));
    }
    let stages = r["worker_input_census"]
        .as_array()
        .ok_or_else(|| fail("missing census"))?;
    if stages
        .iter()
        .map(|s| s["checkpoint"].as_str().unwrap_or(""))
        .ne(STAGES)
    {
        return Err(fail("wrong checkpoint order"));
    }
    let mut previous: Vec<(u64, u64, u64)> = Vec::new();
    let mut dead = BTreeSet::new();
    let mut output = Vec::new();
    for (i, s) in stages.iter().enumerate() {
        if i == 8 {
            if s["worker_terminated"] != true
                || s["metrics_unavailable"] != true
                || s.get("entries").is_some()
            {
                return Err(fail("termination must be unavailable, not zero"));
            }
            output.push(
                json!({"checkpoint":STAGES[i],"worker_terminated":true,"metrics_unavailable":true}),
            );
            continue;
        }
        if s["dropped"] != 0 || s["worker_terminated"] != false {
            return Err(fail("dropped/terminated census"));
        }
        let entries = s["entries"]
            .as_array()
            .ok_or_else(|| fail("missing entries"))?;
        let expected = match i {
            0 => 0,
            1 => 1,
            2 => 8,
            3 => 9,
            4 => 75,
            5 => 76,
            _ => 77,
        };
        if entries.len() != expected {
            return Err(fail("wrong load count"));
        }
        let mut current = Vec::new();
        let (mut total, mut observed, mut observed_count, mut first8) = (0u64, 0u64, 0usize, 0u64);
        for (n, e) in entries.iter().enumerate() {
            let id = e["request_id"]
                .as_u64()
                .filter(|n| *n > 0)
                .ok_or_else(|| fail("invalid request ID"))?;
            let generation = e["context_generation"]
                .as_u64()
                .ok_or_else(|| fail("invalid generation"))?;
            let bytes = e["bytes"]
                .as_u64()
                .filter(|b| *b > 0 && *b <= 100 * 1024 * 1024)
                .ok_or_else(|| fail("invalid byte size"))?;
            if n < 75 && packages[n]["bytes"].as_u64() != Some(bytes) {
                return Err(fail("catalog input size mismatch"));
            }
            if current
                .last()
                .is_some_and(|(a, b, _)| id <= *a || generation <= *b)
            {
                return Err(fail("nonmonotonic request identity"));
            }
            let identity = (id, generation, bytes);
            if previous.get(n).is_some_and(|p| *p != identity) {
                return Err(fail("changed input identity"));
            }
            current.push(identity);
            total = total
                .checked_add(bytes)
                .ok_or_else(|| fail("byte overflow"))?;
            let alive = e["not_collected"]
                .as_bool()
                .ok_or_else(|| fail("missing weak observation"))?;
            if alive {
                if dead.contains(&id) || e["current_byte_length"].as_u64() != Some(bytes) {
                    return Err(fail("resurrected/changed buffer"));
                }
                observed += bytes;
                observed_count += 1;
                if n < 8 {
                    first8 += bytes;
                }
            } else {
                if !e["current_byte_length"].is_null() {
                    return Err(fail("dead buffer has current bytes"));
                }
                dead.insert(id);
            }
        }
        previous = current;
        output.push(json!({"checkpoint":STAGES[i],"loads":entries.len(),"cumulative_input_bytes":total,"not_collected_buffers":observed_count,"not_collected_bytes":observed,"first8_not_collected_bytes":first8}));
    }
    Ok(
        json!({"artifact":r["artifact"],"browser":r["browser"],"source_main_sha256":r["source_main_sha256"],"source_worker_sha256":r["source_worker_sha256"],"stages":output,"instrumented_peak_private_bytes":r["sampled_peak_private_bytes"],"scope":"Explicit priming/Worker.evaluate diagnostic. Weak input observations are not exact liveness or normal OS savings."}),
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
    let investigate = runs.iter().all(|r| {
        r["stages"][4]["not_collected_bytes"]
            .as_u64()
            .is_some_and(|n| n >= 10 * 1024 * 1024)
    });
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-019","ten_mib_after75_in_both_runs":investigate,"runs":runs})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Value, Value) {
        let packages = (0..75)
            .map(|i| json!({"id":format!("p{i}"),"bytes":10,"skaters":1}))
            .collect::<Vec<_>>();
        let mut r = json!({"completed":true,"packages":packages.iter().map(|p|json!({"id":p["id"],"rows":1,"resident_windows":8})).collect::<Vec<_>>(),"imports":[{"season_type":"regular","rows":905},{"season_type":"playoff","rows":332}],"warm_query_ms":vec![1;20],"missing_sampled_phases":[],"memory":vec![json!({"phase":"diagnostic_worker_observer","samples":2});83]});
        r["memory"] = json!(
            [
                "blank_browser",
                "startup",
                "diagnostic_worker_observer",
                "archive_regular",
                "archive_playoff",
                "warm_query",
                "resident_settled",
                "engine_restarted"
            ]
            .iter()
            .map(|p| json!({"phase":p,"samples":2}))
            .chain(packages.iter().map(
                |p| json!({"phase":format!("package_{}",p["id"].as_str().expect("id")),"samples":2})
            ))
            .collect::<Vec<_>>()
        );
        r["worker_input_census"]=json!(STAGES.iter().enumerate().map(|(i,p)|if i==8{json!({"checkpoint":p,"worker_terminated":true,"metrics_unavailable":true})}else{let count=match i{0=>0,1=>1,2=>8,3=>9,4=>75,5=>76,_=>77};json!({"checkpoint":p,"worker_terminated":false,"dropped":0,"entries":(0..count).map(|n|json!({"request_id":n+1,"context_generation":n+1,"bytes":10,"not_collected":true,"current_byte_length":10})).collect::<Vec<_>>()})}).collect::<Vec<_>>());
        (r, json!({"packages":packages}))
    }
    #[test]
    fn rejects_changed_sizes_duplicate_ids_and_drops() {
        let (r, c) = fixture();
        assert!(validate(&r, &c).is_ok());
        for field in ["bytes", "request_id"] {
            let mut bad = r.clone();
            bad["worker_input_census"][2]["entries"][1][field] = json!(1);
            assert!(validate(&bad, &c).is_err());
        }
        let mut bad = r;
        bad["worker_input_census"][2]["dropped"] = json!(1);
        assert!(validate(&bad, &c).is_err());
    }
    #[test]
    fn termination_cannot_be_reported_as_live_zero() {
        let (mut r, c) = fixture();
        r["worker_input_census"][8]["entries"] = json!([]);
        assert!(validate(&r, &c).is_err());
    }
    #[test]
    fn dead_weak_observation_cannot_reappear() {
        let (mut r, c) = fixture();
        r["worker_input_census"][1]["entries"][0]["not_collected"] = json!(false);
        r["worker_input_census"][1]["entries"][0]["current_byte_length"] = Value::Null;
        assert!(validate(&r, &c).is_err());
    }
    #[test]
    fn wrong_phase_identity_is_rejected() {
        let (mut r, c) = fixture();
        r["memory"][0]["phase"] = json!("wrong_phase");
        assert!(validate(&r, &c).is_err());
    }
}
