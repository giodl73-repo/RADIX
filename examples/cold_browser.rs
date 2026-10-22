//! Cross-variant ABBA validation after the existing normal-process boundary checker.
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn read(p: &Path) -> Result<Value> {
    if fs::metadata(p)?.len() > 32 << 20 {
        return Err(fail("input exceeds bound"));
    }
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn n(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned value"))
}
fn timing(v: &Value) -> Result<(f64, f64)> {
    let mut values = array(v)?
        .iter()
        .map(|v| {
            v.as_f64()
                .filter(|x| x.is_finite() && *x >= 0.)
                .ok_or_else(|| fail("invalid timing"))
        })
        .collect::<Result<Vec<_>>>()?;
    if values.len() != 20 {
        return Err(fail("expected20 queries"));
    }
    values.sort_by(f64::total_cmp);
    Ok((values[18], values[19]))
}
fn raw_max(samples: &Value, key: &str) -> Result<u64> {
    array(samples)?.iter().try_fold(0, |maximum, s| {
        let mut ids = BTreeSet::new();
        let sum = array(&s["processes"])?.iter().try_fold(0u64, |total, p| {
            if !ids.insert(n(&p["id"])?) {
                return Err(fail("duplicate PID"));
            }
            total
                .checked_add(n(&p[key])?)
                .ok_or_else(|| fail("byte overflow"))
        })?;
        Ok(maximum.max(sum))
    })
}
fn both_counters_improve(pairs: &[Value]) -> bool {
    pairs.len() == 2
        && pairs
            .iter()
            .all(|p| p["private_improves"] == true && p["working_set_improves"] == true)
}
fn main() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let render_state = args.last().is_some_and(|a| a == "--render-state");
    if render_state {
        args.pop();
    }
    let experiment = if render_state {
        "MISER-EXP-033"
    } else {
        "MISER-EXP-026"
    };
    if args.len() != 4 {
        return Err(fail(
            "provide browser-root,staging-root,warm-analysis,cold-analysis",
        ));
    }
    let root = Path::new(&args[0]);
    let stage = Path::new(&args[1]);
    let provenance = read(&root.join("provenance.json"))?;
    let staged = read(&stage.join("provenance.json"))?;
    let warm = read(Path::new(&args[2]))?;
    let cold = read(Path::new(&args[3]))?;
    let order = if render_state {
        ["baseline", "candidate", "candidate", "baseline"]
    } else {
        ["sparse-warm", "sparse-cold", "sparse-cold", "sparse-warm"]
    };
    if provenance["completed"] != true
        || provenance["experiment"] != experiment
        || provenance["order"] != json!(order)
        || array(&provenance["runs"])?.len() != 4
        || staged["composite_lab_artifacts"] != true
        || staged["producer_source"] != provenance["producer_source"]
        || array(&warm["runs"])?.len() != 2
        || array(&cold["runs"])?.len() != 2
    {
        return Err(fail("wrong experiment/provenance/scope"));
    }
    if render_state {
        let baseline = staged["variants"]["baseline"]["files"]
            .as_object()
            .ok_or_else(|| fail("missing baseline files"))?;
        let candidate = staged["variants"]["candidate"]["files"]
            .as_object()
            .ok_or_else(|| fail("missing candidate files"))?;
        let changed: BTreeSet<_> = baseline
            .iter()
            .filter(|(k, v)| candidate.get(*k) != Some(*v))
            .map(|(k, _)| k.as_str())
            .collect();
        let allowed = BTreeSet::from([
            "build-info.json",
            "shell-manifest.json",
            "sw.js",
            "src/viewport-table.js",
        ]);
        if staged["experiment"] != experiment
            || baseline.len() != 182
            || baseline.keys().ne(candidate.keys())
            || changed != allowed
        {
            return Err(fail("render trial changed unsupported artifact files"));
        }
    }
    let catalog = read(&stage.join(order[0]).join("catalog.json"))?;
    if catalog != read(&stage.join(order[1]).join("catalog.json"))?
        || array(&catalog["packages"])?.len() != 75
    {
        return Err(fail("changed catalog"));
    }
    let mut reports: Vec<Value> = Vec::new();
    let mut results = Vec::new();
    for (index, variant) in order.iter().enumerate() {
        let run = &provenance["runs"][index];
        let name = format!("{}-{variant}", index + 1);
        if run["directory"] != name
            || run["variant"] != *variant
            || run["order"] != index + 1
            || run["exit_code"] != 0
        {
            return Err(fail("wrong capture order/status"));
        }
        let report = read(&root.join(&name).join("report.json"))?;
        let samples = read(&root.join(&name).join("samples.json"))?;
        let prior = if index == 0 {
            &warm["runs"][0]
        } else if index == 3 {
            &warm["runs"][1]
        } else {
            &cold["runs"][index - 1]
        };
        if report["completed"] != true
            || report["artifact"] != staged["variants"][variant]["artifact_verification"]
            || prior["artifact"] != report["artifact"]
            || prior["normal_sample_count"] != array(&samples)?.len()
            || prior["normal_phase_count"] != 82
            || prior["normal_peak"]["private_bytes"] != report["sampled_peak_private_bytes"]
            || report["missing_sampled_phases"] != json!([])
            || report["browser"] != "153.0.8010.12"
            || report["sampling"]["requested_interval_ms"] != 100
            || report["sampling"]["tree_discovery_interval_ms"] != 500
        {
            return Err(fail("normal checker/artifact/runtime mismatch"));
        }
        if report["archive"]["sha256"] != provenance["archive_sha256"]
            || array(&report["packages"])?.len() != 75
        {
            return Err(fail("archive/package identity drift"));
        }
        for (i, (actual, expected)) in array(&report["packages"])?
            .iter()
            .zip(array(&catalog["packages"])?)
            .enumerate()
        {
            if actual["id"] != expected["id"]
                || actual["bytes"] != expected["bytes"]
                || actual["rows"] != expected["skaters"]
                || n(&actual["resident_windows"])? != (i + 1).min(8) as u64
            {
                return Err(fail("package order/count/resident drift"));
            }
        }
        if let Some(previous) = reports.first() {
            for key in [
                "host",
                "browser",
                "archive",
                "renderer",
                "query_completion",
                "source_workload_sha256",
                "target_scope",
            ] {
                if report[key] != previous[key] {
                    return Err(fail("cross-variant host/workload drift"));
                }
            }
        }
        let private = raw_max(&samples, "private_bytes")?;
        let working = raw_max(&samples, "working_set_bytes")?;
        if private != n(&report["sampled_peak_private_bytes"])?
            || working != n(&report["sampled_peak_working_set_bytes"])?
        {
            return Err(fail("raw maximum mismatch"));
        }
        let private_pass = private <= 250 * 1048576;
        let working_pass = working <= 250 * 1048576;
        if report["provisional_250_mib_target"]["sampled_private_bytes_below_target"]
            != private_pass
            || report["provisional_250_mib_target"]["sampled_sum_working_set_below_target"]
                != working_pass
        {
            return Err(fail("forged budget gate"));
        }
        let (p95, max) = timing(&report["warm_query_ms"])?;
        let blank = Value::Array(
            array(&samples)?
                .iter()
                .filter(|s| s["phase"] == "blank_browser")
                .cloned()
                .collect(),
        );
        let blank_private = raw_max(&blank, "private_bytes")?;
        let blank_working = raw_max(&blank, "working_set_bytes")?;
        results.push(json!({"directory":name,"variant":variant,"private_peak_bytes":private,"working_set_peak_bytes":working,"private_250_mib_pass":private_pass,"working_set_250_mib_pass":working_pass,"blank_browser_private_peak_bytes":blank_private,"blank_browser_working_set_peak_bytes":blank_working,"warm_query_p95_ms":p95,"warm_query_max_ms":max,"all20_warm_queries_500ms_pass":max<=500.,"samples":array(&samples)?.len(),"sampling":report["sampling"],"all82_phases":true}));
        reports.push(report);
    }
    let mut pairs = Vec::new();
    for (w, c) in [(0, 1), (3, 2)] {
        let a = n(&results[w]["private_peak_bytes"])?;
        let b = n(&results[c]["private_peak_bytes"])?;
        let x = n(&results[w]["working_set_peak_bytes"])?;
        let y = n(&results[c]["working_set_peak_bytes"])?;
        pairs.push(json!({"warm":results[w]["directory"],"cold":results[c]["directory"],"private_delta_bytes":i128::from(b)-i128::from(a),"private_reduction_fraction":1.-b as f64/a as f64,"private_improves":b<a,"working_set_delta_bytes":i128::from(y)-i128::from(x),"working_set_improves":y<x}));
    }
    let mut output = json!({"experiment":experiment,"fresh_browsers":4,"runs":results,"paired":pairs,"both_paired_private_improve":pairs.iter().all(|p|p["private_improves"]==true),"scope":"Original full OS browser group, no PID exclusions; WASM linear capacity separate. No Android/private Linux/adoption acceptance."});
    if render_state {
        output["both_paired_counters_improve"] = json!(both_counters_improve(&pairs));
        output["all_private_and_working_250_mib_pass"] = json!(results.iter().all(
                |r| r["private_250_mib_pass"] == true && r["working_set_250_mib_pass"] == true
            ));
        output["all_warm_queries_500_ms_pass"] = json!(
            results
                .iter()
                .all(|r| r["all20_warm_queries_500ms_pass"] == true)
        );
    }
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_improvement_cannot_hide_working_set_regression_or_missing_pair() {
        let yes = json!({"private_improves":true,"working_set_improves":true});
        let regression = json!({"private_improves":true,"working_set_improves":false});
        assert!(both_counters_improve(&[yes.clone(), yes.clone()]));
        assert!(!both_counters_improve(&[yes.clone(), regression]));
        assert!(!both_counters_improve(std::slice::from_ref(&yes)));
        assert!(!both_counters_improve(&[
            yes,
            json!({"private_improves":true})
        ]));
    }
    #[test]
    fn complete_timing_and_nearest_rank() {
        let t = json!((1..=20).collect::<Vec<_>>());
        assert_eq!(timing(&t).unwrap(), (19., 20.));
        assert!(timing(&json!([1])).is_err());
    }
    #[test]
    fn negative_time_rejects() {
        let mut t = json!(vec![1.; 20]);
        t[0] = json!(-1);
        assert!(timing(&t).is_err());
    }
    #[test]
    fn raw_sum_keeps_unknown_processes() {
        let s = json!([{"processes":[{"id":1,"private_bytes":5},{"id":2,"private_bytes":7}]}]);
        assert_eq!(raw_max(&s, "private_bytes").unwrap(), 12);
    }
    #[test]
    fn duplicate_pids_and_overflow_reject() {
        assert!(raw_max(&json!([{"processes":[{"id":1,"x":1},{"id":1,"x":2}]}]), "x").is_err());
        assert!(
            raw_max(
                &json!([{"processes":[{"id":1,"x":u64::MAX},{"id":2,"x":1}]}]),
                "x"
            )
            .is_err()
        );
    }
}
