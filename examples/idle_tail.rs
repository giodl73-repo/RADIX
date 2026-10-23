//! EXP034 diagnostic idle windows; original normal peaks are never revised.
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, io, path::Path};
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
    if provenance["experiment"] != "MISER-EXP-034"
        || provenance["completed"] != true
        || provenance["normal_prefix_reversibly_unchanged"] != true
        || array(&provenance["runs"])?.len() != 2
        || array(&normal["runs"])?.len() != 2
        || provenance["artifact_files"]
            .as_object()
            .is_none_or(|m| m.len() != 182)
    {
        return Err(fail("wrong study/provenance"));
    }
    let mut results = Vec::new();
    for index in 0..2 {
        let name = format!("run{}", index + 1);
        let dir = root.join(&name);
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
            || r["completed"] != true
            || r["post_binding_no_new_samples"] != true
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
        let duration = clock(&t["finished_monotonic_ns"])?
            .checked_sub(clock(&t["started_monotonic_ns"])?)
            .ok_or_else(|| fail("backwards tail clock"))?;
        if !(40_000_000_000..=50_000_000_000).contains(&duration) || tail.len() < 10 {
            return Err(fail("tail duration/count insufficient"));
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
        let restart: Vec<_> = prefix
            .iter()
            .filter(|s| s["phase"] == "engine_restarted")
            .cloned()
            .collect();
        if restart.len() < 8
            || prefix
                .last()
                .is_none_or(|s| s["phase"] != "engine_restarted")
        {
            return Err(fail("restart prefix window incomplete"));
        }
        let before = window(&restart[restart.len() - 5..], pid)?;
        let after = window(&tail[tail.len() - 5..], pid)?;
        let p0 = n(&before["private_median_bytes"])?;
        let p1 = n(&after["private_median_bytes"])?;
        let w0 = n(&before["working_median_bytes"])?;
        let w1 = n(&after["working_median_bytes"])?;
        results.push(json!({"directory":name,"normal_private_peak_bytes":r["sampled_peak_private_bytes"],
            "normal_working_peak_bytes":r["sampled_peak_working_set_bytes"],"original_250_mib_flags":r["provisional_250_mib_target"],
            "prefix_final_five":before,"idle_final_five":after,"private_delta_bytes":i128::from(p1)-i128::from(p0),
            "working_delta_bytes":i128::from(w1)-i128::from(w0),"private_declines_10_mib":p0.saturating_sub(p1)>=10*1048576,
            "idle_private_range_bytes":[private.iter().min(),private.iter().max()],"idle_working_range_bytes":[working.iter().min(),working.iter().max()],"idle_sample_count":tail.len()}));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-034","diagnostic_tail":true,"acceptance_eligible":false,
        "both_private_decline_10_mib":results.iter().all(|r|r["private_declines_10_mib"]==true),"runs":results,
        "scope":"Natural idle observations only; no GC, no saved-byte/leak claim and no normal peak replacement."})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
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
