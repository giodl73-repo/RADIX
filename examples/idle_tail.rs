//! EXP034 diagnostic idle windows; original normal peaks are never revised.
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, io, path::Path};
#[path = "support/observer_idle.rs"]
mod observer_idle;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(message: &str) -> Box<dyn Error> {
    io::Error::other(message).into()
}
fn read(path: &Path) -> Result<Value> {
    if fs::metadata(path)?.len() > 32 << 20 {
        return Err(fail("input exceeds32MiB"));
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn n(value: &Value) -> Result<u64> {
    value.as_u64().ok_or_else(|| fail("missing unsigned value"))
}
fn array(value: &Value) -> Result<&Vec<Value>> {
    value.as_array().ok_or_else(|| fail("missing array"))
}
fn clock(value: &Value) -> Result<u128> {
    Ok(value
        .as_str()
        .ok_or_else(|| fail("missing clock"))?
        .parse()?)
}
fn totals(sample: &Value, root: u64) -> Result<(u64, u64)> {
    let mut ids = BTreeSet::new();
    let mut private = 0u64;
    let mut working = 0u64;
    for process in array(&sample["processes"])? {
        let id = n(&process["id"])?;
        if id == 0 || !ids.insert(id) {
            return Err(fail("zero or duplicate PID"));
        }
        private = private
            .checked_add(n(&process["private_bytes"])?)
            .ok_or_else(|| fail("private overflow"))?;
        working = working
            .checked_add(n(&process["working_set_bytes"])?)
            .ok_or_else(|| fail("working overflow"))?;
    }
    if !ids.contains(&root) {
        return Err(fail("owned browser root missing"));
    }
    Ok((private, working))
}
fn median5(mut values: Vec<u64>) -> Result<u64> {
    if values.len() != 5 {
        return Err(fail("expected exactly five window samples"));
    }
    values.sort_unstable();
    Ok(values[2])
}
fn restart_samples(prefix: &[Value]) -> Result<Vec<Value>> {
    let samples: Vec<_> = prefix
        .iter()
        .filter(|s| s["phase"] == "engine_restarted")
        .cloned()
        .collect();
    if samples.len() < 5
        || prefix
            .last()
            .is_none_or(|s| s["phase"] != "engine_restarted")
    {
        return Err(fail("restart prefix window incomplete"));
    }
    Ok(samples)
}
fn median_sample(samples: &[Value], root: u64) -> Result<&Value> {
    if samples.len() != 5 {
        return Err(fail("expected five median samples"));
    }
    let mut ranked = samples
        .iter()
        .map(|s| Ok((totals(s, root)?.0, n(&s["elapsed_ms"])?, s)))
        .collect::<Result<Vec<_>>>()?;
    ranked.sort_by_key(|v| (v.0, v.1));
    Ok(ranked[2].2)
}
fn process_changes(
    before: &[Value],
    after: &[Value],
    prefix: &[Value],
    prior: &Value,
    root: u64,
) -> Result<Value> {
    let a = median_sample(before, root)?;
    let b = median_sample(after, root)?;
    let index = prefix
        .iter()
        .position(|s| s["elapsed_ms"] == a["elapsed_ms"])
        .filter(|i| *i > 0)
        .ok_or_else(|| fail("median prefix sample not found"))?;
    // Same conservative birth bound as normal_processes, at the EARLIER sample.
    // A late-born/reused or absent identity stays unclassified and counted.
    let birth_bound = n(&prior["root_birth_unix_ms"])?
        .checked_add(n(&prefix[index - 1]["elapsed_ms"])?)
        .and_then(|v| v.checked_sub(1000))
        .ok_or_else(|| fail("birth bound overflow"))?;
    let pa = array(&a["processes"])?;
    let pb = array(&b["processes"])?;
    let ids = pa
        .iter()
        .chain(pb.iter())
        .map(|p| n(&p["id"]))
        .collect::<Result<BTreeSet<_>>>()?;
    let mut rows = Vec::new();
    for id in ids {
        let key = id.to_string();
        let bytes = |p: &[Value]| -> Result<u64> {
            p.iter()
                .find(|v| v["id"] == id)
                .map_or(Ok(0), |v| n(&v["private_bytes"]))
        };
        let p0 = bytes(pa)?;
        let p1 = bytes(pb)?;
        let role = if prior["process_births"][&key]
            .as_u64()
            .is_some_and(|v| v <= birth_bound)
        {
            prior["post_measurement_role_candidates"][&key]
                .as_str()
                .unwrap_or("unclassified")
        } else {
            "unclassified"
        };
        rows.push(json!({"pid":id,"role":role,"prefix_private_bytes":p0,"idle_private_bytes":p1,"delta_bytes":i128::from(p1)-i128::from(p0)}));
    }
    Ok(
        json!({"prefix_elapsed_ms":a["elapsed_ms"],"tail_elapsed_ms":b["elapsed_ms"],"birth_bound_unix_ms":birth_bound,"processes":rows,
        "scope":"Exact two group-private-median samples, not sums of per-PID medians. Late/unknown identities remain counted."}),
    )
}
fn window(samples: &[Value], root: u64) -> Result<Value> {
    if samples.len() != 5 {
        return Err(fail("expected five samples"));
    }
    let sums = samples
        .iter()
        .map(|s| totals(s, root))
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"elapsed_ms":samples.iter().map(|s|n(&s["elapsed_ms"])).collect::<Result<Vec<_>>>()?,
        "private_median_bytes":median5(sums.iter().map(|p|p.0).collect())?,
        "working_median_bytes":median5(sums.iter().map(|p|p.1).collect())?,
        "process_counts":samples.iter().map(|s|array(&s["processes"]).map(Vec::len)).collect::<Result<Vec<_>>>()?}),
    )
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err(fail(
            "provide capture root and qualified normal-processes JSON",
        ));
    }
    let root = Path::new(&args[0]);
    let provenance = read(&root.join("provenance.json"))?;
    let normal = read(Path::new(&args[1]))?;
    let observer = provenance["experiment"] == "MISER-EXP-036";
    let count = if observer { 4 } else { 2 };
    if (!observer && provenance["experiment"] != "MISER-EXP-034")
        || provenance["completed"] != true
        || provenance["normal_prefix_reversibly_unchanged"] != true
        || array(&provenance["runs"])?.len() != count
        || array(&normal["runs"])?.len() != count
        || provenance["artifact_files"]
            .as_object()
            .is_none_or(|m| m.len() != 182)
    {
        return Err(fail("wrong study/provenance"));
    }
    if observer {
        if normal["experiment"] != "MISER-EXP-020" {
            return Err(fail("wrong normal qualification study"));
        }
        for field in [
            "artifact",
            "browser",
            "archive",
            "package_ids",
            "source_workload_sha256",
        ] {
            if array(&normal["runs"])?
                .iter()
                .any(|run| run[field] != normal["runs"][0][field])
            {
                return Err(fail("changed ABBA workload identity"));
            }
        }
    }
    let mut results = Vec::new();
    if observer && provenance["conditions"] != json!(["A", "B", "B", "A"]) {
        return Err(fail("wrong observer order"));
    }
    for index in 0..count {
        let name = format!("run{}", index + 1);
        let dir = root.join(&name);
        if observer && provenance["runs"][index]["condition"] != ["A", "B", "B", "A"][index] {
            return Err(fail("changed run condition"));
        }
        let r = read(&dir.join("report.json"))?;
        let prefix = read(&dir.join("samples.json"))?;
        let t = read(&dir.join("idle-tail-report.json"))?;
        let tail = read(&dir.join("idle-tail-samples.json"))?;
        let prefix = array(&prefix)?;
        let tail = array(&tail)?;
        let prior = &normal["runs"][index];
        let pid = n(&r["root_process_id"])?;
        if provenance["runs"][index]["directory"] != name
            || provenance["runs"][index]["exit_code"] != 0
            || prior["normal_phase_count"] != 82
            || prior["normal_sample_count"] != prefix.len()
            || prior["artifact"] != r["artifact"]
            || prior["normal_peak"]["private_bytes"] != r["sampled_peak_private_bytes"]
            || prior["private_250_mib_passed"]
                != r["provisional_250_mib_target"]["sampled_private_bytes_below_target"]
            || prior["working_set_250_mib_passed"]
                != r["provisional_250_mib_target"]["sampled_sum_working_set_below_target"]
            || r["completed"] != true
            || r["normal_boundary"]["sampler_exit_code"] != 0
            || r["post_binding_no_new_samples"] != true
            || r["post_binding"]["verified"] != true
            || r["post_binding"]["trace_complete"]["dataLossOccurred"] != false
            || r["archive"]["sha256"] != provenance["archive_sha256"]
            || r["browser"] != "153.0.8010.12"
            || r["idle_tail"] != t
            || t["experiment"] != "MISER-EXP-034"
            || t["diagnostic"] != true
            || t["acceptance_eligible"] != false
            || t["completed"] != true
            || t["sampler_exit_code"] != 0
            || t["stderr"] != ""
            || t["root_process_id"] != pid
            || t["root_alive_before"] != true
            || t["root_alive_after"] != true
            || t["requested_duration_ms"] != 40000
            || t["sample_count"] != tail.len()
            || t["normal_sample_count"] != prefix.len()
            || r["normal_boundary"]["sample_count"] != prefix.len()
            || clock(&t["started_monotonic_ns"])? < clock(&r["normal_boundary"]["monotonic_ns"])?
            || clock(&r["post_binding"]["started_monotonic_ns"])?
                < clock(&t["finished_monotonic_ns"])?
        {
            return Err(fail(
                "normal/tail boundary, identity or qualification mismatch",
            ));
        }
        let mut prefix_private = 0;
        let mut prefix_working = 0;
        for s in prefix {
            let sums = totals(s, pid)?;
            prefix_private = prefix_private.max(sums.0);
            prefix_working = prefix_working.max(sums.1);
        }
        if n(&r["sampled_peak_private_bytes"])? != prefix_private
            || n(&r["sampled_peak_working_set_bytes"])? != prefix_working
        {
            return Err(fail(
                "original normal peaks do not match all-PID raw totals",
            ));
        }
        let queries = array(&r["warm_query_ms"])?;
        if queries.len() != 20 {
            return Err(fail("expected20 original queries"));
        }
        let mut query_max = 0f64;
        for q in queries {
            let value = q
                .as_f64()
                .filter(|v| v.is_finite() && *v >= 0.)
                .ok_or_else(|| fail("invalid normal query duration"))?;
            query_max = query_max.max(value);
        }
        let duration = clock(&t["finished_monotonic_ns"])?
            .checked_sub(clock(&t["started_monotonic_ns"])?)
            .ok_or_else(|| fail("backwards tail clock"))?;
        if !(40_000_000_000..=50_000_000_000).contains(&duration) || tail.len() < 10 {
            return Err(fail("tail duration/count insufficient"));
        }
        let wall = i128::from(n(&t["finished_utc_ms"])?) - i128::from(n(&t["started_utc_ms"])?);
        if (wall - i128::try_from(duration / 1_000_000)?).abs() > 100 {
            return Err(fail("tail wall/monotonic drift exceeds100ms"));
        }
        let mut previous = None;
        let mut private = Vec::new();
        let mut working = Vec::new();
        for sample in tail {
            let elapsed = n(&sample["elapsed_ms"])?;
            if previous.is_some_and(|p| elapsed <= p) {
                return Err(fail("tail clock not increasing"));
            }
            previous = Some(elapsed);
            let sums = totals(sample, pid)?;
            private.push(sums.0);
            working.push(sums.1);
        }
        if n(&tail[0]["elapsed_ms"])? > 3000
            || !(40000..=45000).contains(&n(
                &tail.last().ok_or_else(|| fail("no tail"))?["elapsed_ms"],
            )?)
            || n(&tail[tail.len() - 5]["elapsed_ms"])? < 35000
        {
            return Err(fail("tail windows missing"));
        }
        let restart = restart_samples(prefix)?;
        let before = window(&restart[restart.len() - 5..], pid)?;
        let after = window(&tail[tail.len() - 5..], pid)?;
        let p0 = n(&before["private_median_bytes"])?;
        let p1 = n(&after["private_median_bytes"])?;
        let w0 = n(&before["working_median_bytes"])?;
        let w1 = n(&after["working_median_bytes"])?;
        let mut intervals = tail
            .windows(2)
            .map(|s| n(&s[1]["elapsed_ms"]).and_then(|b| n(&s[0]["elapsed_ms"]).map(|a| b - a)))
            .collect::<Result<Vec<_>>>()?;
        intervals.sort_unstable();
        results.push(json!({"directory":name,"normal_private_peak_bytes":r["sampled_peak_private_bytes"],
            "normal_working_peak_bytes":r["sampled_peak_working_set_bytes"],"original_250_mib_flags":r["provisional_250_mib_target"],
            "normal_query_max_ms":query_max,"normal_all20_queries_500ms_pass":query_max<=500.,
            "prefix_final_five":before,"idle_final_five":after,"private_delta_bytes":i128::from(p1)-i128::from(p0),
            "working_delta_bytes":i128::from(w1)-i128::from(w0),"private_declines_10_mib":p0.saturating_sub(p1)>=10*1048576,
            "idle_private_range_bytes":[private.iter().min(),private.iter().max()],"idle_working_range_bytes":[working.iter().min(),working.iter().max()],"idle_sample_count":tail.len(),
            "idle_interval_ms":{"median":intervals[intervals.len()/2],"max":intervals.last()},
            "private_median_sample_process_changes":process_changes(&restart[restart.len()-5..],&tail[tail.len()-5..],prefix,prior,pid)?}));
        if observer {
            results.last_mut().expect("inserted run")["observer"] =
                observer_idle::validate(&dir, &r, &t, index)?;
        }
    }
    let mut output = json!({"experiment":"MISER-EXP-034","diagnostic_tail":true,"acceptance_eligible":false,
        "both_private_decline_10_mib":results.iter().all(|r|r["private_declines_10_mib"]==true),"runs":results,
        "scope":"Natural idle observations only; no GC, no saved-byte/leak claim and no normal peak replacement."});
    if observer {
        output["experiment"] = json!("MISER-EXP-036");
        output["observer_comparison"] = observer_idle::compare(array(&output["runs"])?)?;
        output["scope"] = json!(
            "Late observer bundle only; whole-group bytes include observer costs. No mechanism, saved-byte claim or normal peak replacement."
        );
    }
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_missing_roles_never_remove_process_bytes_from_median_samples() {
        let make = |elapsed, second| json!({"elapsed_ms":elapsed,"phase":"engine_restarted","processes":[{"id":1,"private_bytes":10,"working_set_bytes":20},{"id":2,"private_bytes":second,"working_set_bytes":40}]});
        let before = (1..=5).map(|i| make(i * 100, 30)).collect::<Vec<_>>();
        let after = (1..=5).map(|i| make(i * 100, 25)).collect::<Vec<_>>();
        let prior = json!({"root_birth_unix_ms":2000,"process_births":{"1":1000},"post_measurement_role_candidates":{"1":"browser"}});
        let result = process_changes(&before, &after, &before, &prior, 1).unwrap();
        let rows = result["processes"].as_array().unwrap();
        assert_eq!(rows[1]["role"], "unclassified");
        assert_eq!(
            rows.iter()
                .map(|r| r["prefix_private_bytes"].as_u64().unwrap())
                .sum::<u64>(),
            40
        );
        assert_eq!(
            rows.iter()
                .map(|r| r["idle_private_bytes"].as_u64().unwrap())
                .sum::<u64>(),
            35
        );
    }
    #[test]
    fn declared_five_sample_window_accepts_five_not_four_or_wrong_endpoint() {
        let sample = json!({"phase":"engine_restarted"});
        assert!(restart_samples(&vec![sample.clone(); 5]).is_ok());
        assert!(restart_samples(&vec![sample.clone(); 4]).is_err());
        let mut wrong = vec![sample; 5];
        wrong.push(json!({"phase":"other"}));
        assert!(restart_samples(&wrong).is_err());
    }
    #[test]
    fn median_uses_five_not_favorable_minimum() {
        assert_eq!(median5(vec![100, 1, 90, 80, 70]).unwrap(), 80);
        assert!(median5(vec![1, 2, 3, 4]).is_err());
    }
    #[test]
    fn counters_include_unknowns_and_reject_duplicates_missing_root_and_overflow() {
        let sample = json!({"processes":[{"id":1,"private_bytes":10,"working_set_bytes":20},{"id":2,"private_bytes":30,"working_set_bytes":40}]});
        assert_eq!(totals(&sample, 1).unwrap(), (40, 60));
        assert!(totals(&sample, 3).is_err());
        let mut duplicate = sample.clone();
        duplicate["processes"][1]["id"] = json!(1);
        assert!(totals(&duplicate, 1).is_err());
        let mut overflow = sample;
        overflow["processes"][0]["private_bytes"] = json!(u64::MAX);
        assert!(totals(&overflow, 1).is_err());
    }
}
