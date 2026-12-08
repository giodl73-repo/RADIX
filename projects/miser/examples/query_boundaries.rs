//! EXP027 diagnostic timing analysis. Never replaces normal resource acceptance.
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn number(v: &Value) -> Result<f64> {
    v.as_f64()
        .filter(|n| n.is_finite() && *n >= 0.)
        .ok_or_else(|| fail("invalid duration/stamp"))
}
fn read(p: &Path) -> Result<Value> {
    if fs::metadata(p)?.len() > 32 << 20 {
        return Err(fail("input exceeds bound"));
    }
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
fn hex(v: &Value, len: usize) -> bool {
    v.as_str()
        .is_some_and(|s| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn query(v: &Value, index: usize) -> Result<Value> {
    let submits = array(&v["submits"])?;
    let posts = array(&v["requests"])?;
    let replies = array(&v["replies"])?;
    if v["index"] != index
        || v["expected_rows"] != 280
        || submits.len() != 1
        || posts.len() != 1
        || replies.len() != 1
    {
        return Err(fail("query cardinality/fixture mismatch"));
    }
    let request = posts[0]["id"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or_else(|| fail("invalid request ID"))?;
    if replies[0]["id"] != request || replies[0]["error"] != false || replies[0]["rows"] != 280 {
        return Err(fail("reply identity/error/rows mismatch"));
    }
    let submit = number(&submits[0])?;
    let post = number(&posts[0]["at"])?;
    let reply = number(&replies[0]["at"])?;
    let commit = number(&v["commit"])?;
    let total = number(&v["node_total_ms"])?;
    let click = number(&v["node_click_ms"])?;
    let assertion = number(&v["node_assert_ms"])?;
    if !(submit <= post && post <= reply && reply <= commit)
        || total <= 0.
        || (click + assertion - total).abs() > 0.001
        || commit - submit > total + 0.1
    {
        return Err(fail("unordered or inconsistent clock durations"));
    }
    Ok(
        json!({"index":index,"request_id":request,"node_total_ms":total,"node_click_ms":click,"node_assert_ms":assertion,
        "submit_to_post_ms":post-submit,"worker_roundtrip_ms":reply-post,"reply_to_dom_ms":commit-reply,
        "submit_to_dom_ms":commit-submit,"outside_submit_to_dom_ms":(total-(commit-submit)).max(0.),
        "worker_dominates":(reply-post)>=total*0.5}),
    )
}
fn stats(values: &[Value], key: &str) -> Result<Value> {
    let mut numbers = values
        .iter()
        .map(|v| number(&v[key]))
        .collect::<Result<Vec<_>>>()?;
    if numbers.len() != 20 {
        return Err(fail("expected20 queries"));
    }
    numbers.sort_by(f64::total_cmp);
    Ok(
        json!({"min":numbers[0],"median":(numbers[9]+numbers[10])/2.,"p95_nearest_rank":numbers[18],"max":numbers[19]}),
    )
}
fn run(root: &Path) -> Result<Value> {
    let provenance = read(&root.join("provenance.json"))?;
    let report = read(&root.join("capture/report.json"))?;
    let files = provenance["artifact_files"]
        .as_object()
        .ok_or_else(|| fail("missing artifact inventory"))?;
    if files.len() != 182
        || files.values().any(|v| !hex(v, 64))
        || !files.contains_key("pkg/icelines_wasm_bg.wasm")
        || !files.contains_key("src/worker.js")
        || !hex(&provenance["producer_source"], 40)
        || !hex(&provenance["consumer_source"], 40)
        || !hex(&provenance["original_producer_sha256"], 64)
        || !hex(&provenance["generated_producer_sha256"], 64)
        || !hex(&provenance["hooks_sha256"], 64)
        || !hex(&provenance["archive_sha256"], 64)
        || !hex(&report["source_workload_sha256"], 64)
        || report["artifact"]["verified_files"] != 182
        || report["artifact"]["packages"] != 75
    {
        return Err(fail("missing source/artifact provenance"));
    }
    if provenance["completed"] != true
        || provenance["exit_code"] != 0
        || provenance["experiment"] != "MISER-EXP-027"
        || report["experiment"] != "MISER-EXP-027"
        || report["diagnostic"] != true
        || report["acceptance_eligible"] != false
        || report["completed"] != true
        || report["browser"] != "153.0.8010.12"
        || report["missing_sampled_phases"] != json!([])
        || array(&report["packages"])?.len() != 75
        || array(&report["imports"])?.len() != 2
        || array(&report["memory"])?.len() != 82
        || report["imports"][0]["rows"] != 905
        || report["imports"][1]["rows"] != 332
        || report["archive"]["sha256"] != provenance["archive_sha256"]
        || report["memory"][81]["phase"] != "engine_restarted"
    {
        return Err(fail("incomplete/incorrect diagnostic workload"));
    }
    for (i, p) in array(&report["packages"])?.iter().enumerate() {
        if p["resident_windows"] != (i + 1).min(8) {
            return Err(fail("changed resident limit"));
        }
    }
    let raw = array(&report["query_timings"])?;
    let totals = array(&report["warm_query_ms"])?;
    if raw.len() != 20 || totals.len() != 20 {
        return Err(fail("expected20 complete queries"));
    }
    let mut ids = BTreeSet::new();
    let mut queries = Vec::new();
    let mut previous_commit = 0.;
    for (i, v) in raw.iter().enumerate() {
        let q = query(v, i)?;
        if number(&v["submits"][0])? < previous_commit {
            return Err(fail("overlapping queries"));
        }
        previous_commit = number(&v["commit"])?;
        if !ids.insert(q["request_id"].as_u64().unwrap())
            || (number(&totals[i])? - number(&q["node_total_ms"])?).abs() > 0.001
        {
            return Err(fail("duplicate query ID or altered total"));
        }
        queries.push(q);
    }
    let mut summary = serde_json::Map::new();
    for key in [
        "node_total_ms",
        "node_click_ms",
        "node_assert_ms",
        "submit_to_post_ms",
        "worker_roundtrip_ms",
        "reply_to_dom_ms",
        "submit_to_dom_ms",
        "outside_submit_to_dom_ms",
    ] {
        summary.insert(key.to_string(), stats(&queries, key)?);
    }
    let dominant = queries
        .iter()
        .filter(|q| q["worker_dominates"] == true)
        .count();
    Ok(
        json!({"directory":root,"producer_source":provenance["producer_source"],"consumer_source":provenance["consumer_source"],
        "artifact_files":provenance["artifact_files"],"artifact":report["artifact"],"archive":report["archive"],"browser":report["browser"],
        "source_workload_sha256":report["source_workload_sha256"],"summary":summary,"queries":queries,
        "worker_dominant_queries":dominant,"worker_dominant_lead":dominant>=16}),
    )
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        return Err(fail("provide exactly two fresh diagnostic roots"));
    }
    if fs::canonicalize(&args[0])? == fs::canonicalize(&args[1])? {
        return Err(fail("duplicate diagnostic root"));
    }
    let runs = args
        .iter()
        .map(|p| run(Path::new(p)))
        .collect::<Result<Vec<_>>>()?;
    for key in [
        "producer_source",
        "consumer_source",
        "artifact_files",
        "artifact",
        "archive",
        "browser",
        "source_workload_sha256",
    ] {
        if runs[0][key] != runs[1][key] {
            return Err(fail("cross-run source/artifact/runtime drift"));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-027","diagnostic":true,"acceptance_eligible":false,
        "worker_dominant_lead":runs.iter().all(|r| r["worker_dominant_lead"]==true),"runs":runs})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        json!({"index":0,"expected_rows":280,"submits":[100.],"requests":[{"id":1,"at":101.}],
        "replies":[{"id":1,"at":104.,"rows":280,"error":false}],"commit":106.,"node_total_ms":50.,"node_click_ms":40.,"node_assert_ms":10.})
    }
    #[test]
    fn refuses_misleading_boundaries() {
        assert_eq!(query(&fixture(), 0).unwrap()["worker_roundtrip_ms"], 3.);
        for (key, value) in [
            ("submits", json!([])),
            ("commit", json!(103.)),
            ("node_total_ms", json!(2.)),
            ("expected_rows", json!(281)),
        ] {
            let mut v = fixture();
            v[key] = value;
            assert!(query(&v, 0).is_err(), "{key}");
        }
        let mut v = fixture();
        v["replies"][0]["id"] = json!(2);
        assert!(query(&v, 0).is_err());
        let mut v = fixture();
        v["replies"][0]["error"] = json!(true);
        assert!(query(&v, 0).is_err());
        let mut v = fixture();
        v["requests"][0]["at"] = json!(-1.);
        assert!(query(&v, 0).is_err());
        let mut v = fixture();
        v["submits"].as_array_mut().unwrap().push(json!(101.));
        assert!(query(&v, 0).is_err());
    }
}
