//! Annotate unchanged normal samples using only timestamp-qualified late identities.
use serde::{Deserialize, Deserializer, de};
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
fn read<T: de::DeserializeOwned>(p: &Path, limit: u64) -> Result<T> {
    let f = File::open(p)?;
    if f.metadata()?.len() > limit {
        return Err(fail("input exceeds bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(f))?)
}
#[derive(Deserialize)]
struct Event {
    name: String,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    pid: u32,
}
#[derive(Default)]
struct Marks {
    count: usize,
    pids: BTreeMap<String, BTreeSet<u32>>,
}
#[derive(Deserialize)]
struct Trace {
    #[serde(rename = "traceEvents", deserialize_with = "stream")]
    marks: Marks,
}
fn stream<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Marks, D::Error> {
    struct Visitor;
    impl<'de> de::Visitor<'de> for Visitor {
        type Value = Marks;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("trace array")
        }
        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Marks, A::Error> {
            let mut result = Marks::default();
            while let Some(e) = seq.next_element::<Event>()? {
                result.count += 1;
                if e.cat.split(',').any(|c| c == "blink.user_timing")
                    && e.name.starts_with("MISER_PROCESS_")
                {
                    result.pids.entry(e.name).or_default().insert(e.pid);
                }
            }
            Ok(result)
        }
    }
    d.deserialize_seq(Visitor)
}
#[derive(Deserialize)]
struct Sample {
    phase: String,
    elapsed_ms: u64,
    processes: Vec<Process>,
}
#[derive(Deserialize)]
struct Process {
    id: u32,
    private_bytes: u64,
    working_set_bytes: u64,
}
fn marker_pid(marks: &Marks, name: &str) -> Result<u32> {
    let pids = marks.pids.get(name).ok_or_else(|| fail("missing marker"))?;
    if pids.len() != 1 || pids.contains(&0) {
        return Err(fail("ambiguous/invalid marker PID"));
    }
    Ok(*pids.first().ok_or_else(|| fail("missing PID"))?)
}
fn ns(v: &Value) -> Result<u128> {
    Ok(v.as_str()
        .ok_or_else(|| fail("missing monotonic clock"))?
        .parse()?)
}
fn boundary(r: &Value, count: usize) -> Result<()> {
    let b = &r["normal_boundary"];
    let post = &r["post_binding"];
    if r["completed"] != true
        || b["sampler_exit_code"] != 0
        || b["sample_count"].as_u64() != Some(count as u64)
        || r["post_binding_no_new_samples"] != true
        || post["verified"] != true
        || post["trace_complete"]["dataLossOccurred"] != false
        || ns(&post["started_monotonic_ns"])? < ns(&b["monotonic_ns"])?
        || ns(&post["finished_monotonic_ns"])? < ns(&post["started_monotonic_ns"])?
    {
        return Err(fail("invalid normal/post-sampling boundary"));
    }
    let begin = &r["host_clock_start"];
    let end = &r["host_clock_end"];
    let wall = i128::from(end["utc_ms"].as_i64().ok_or_else(|| fail("missing UTC"))?)
        - i128::from(
            begin["utc_ms"]
                .as_i64()
                .ok_or_else(|| fail("missing UTC"))?,
        );
    let mono = ns(&end["monotonic_ns"])?
        .checked_sub(ns(&begin["monotonic_ns"])?)
        .ok_or_else(|| fail("backwards host clock"))?
        / 1_000_000;
    if (wall - i128::try_from(mono)?).abs() > 100 {
        return Err(fail("endpoint wall/monotonic drift exceeds100ms"));
    }
    Ok(())
}
fn role<'a>(
    pid: u32,
    previous: Option<u64>,
    root_birth: u64,
    births: &BTreeMap<u32, u64>,
    roles: &'a BTreeMap<u32, String>,
) -> &'a str {
    let Some(previous) = previous else {
        return "unclassified";
    };
    let Some(bound) = root_birth
        .checked_add(previous)
        .and_then(|n| n.checked_sub(1000))
    else {
        return "unclassified";
    };
    if births.get(&pid).is_none_or(|born| *born > bound) {
        return "unclassified";
    }
    roles.get(&pid).map_or("unclassified", String::as_str)
}
fn breakdown(
    s: &Sample,
    previous: Option<u64>,
    root_birth: u64,
    births: &BTreeMap<u32, u64>,
    roles: &BTreeMap<u32, String>,
) -> Result<Value> {
    let mut seen = BTreeSet::new();
    let mut bytes = BTreeMap::<String, u64>::new();
    let mut total = 0u64;
    let mut processes = Vec::new();
    for p in &s.processes {
        if p.id == 0 || !seen.insert(p.id) {
            return Err(fail("duplicate/zero sampled PID"));
        }
        let label = role(p.id, previous, root_birth, births, roles);
        let role_bytes = bytes.entry(label.into()).or_default();
        *role_bytes = role_bytes
            .checked_add(p.private_bytes)
            .ok_or_else(|| fail("role byte overflow"))?;
        total = total
            .checked_add(p.private_bytes)
            .ok_or_else(|| fail("byte overflow"))?;
        processes.push(json!({"pid":p.id,"role":label,"private_bytes":p.private_bytes}));
    }
    if bytes.values().sum::<u64>() != total {
        return Err(fail("role accounting dropped bytes"));
    }
    Ok(
        json!({"phase":s.phase,"elapsed_ms":s.elapsed_ms,"private_bytes":total,"private_bytes_by_role":bytes,"processes":processes}),
    )
}
fn analyze(dir: &Path) -> Result<Value> {
    let r: Value = read(&dir.join("report.json"), 16 << 20)?;
    let samples: Vec<Sample> = read(&dir.join("samples.json"), 32 << 20)?;
    let trace: Trace = read(&dir.join("post-binding-trace.json"), 64 << 20)?;
    boundary(&r, samples.len())?;
    if samples.is_empty()
        || samples.last().map(|s| s.elapsed_ms) != r["normal_boundary"]["last_elapsed_ms"].as_u64()
    {
        return Err(fail("missing/misaligned samples"));
    }
    if samples
        .windows(2)
        .any(|p| p[1].elapsed_ms <= p[0].elapsed_ms)
    {
        return Err(fail("nonmonotonic sample clock"));
    }
    let packages = r["packages"]
        .as_array()
        .ok_or_else(|| fail("missing packages"))?;
    if packages.len() != 75
        || packages
            .iter()
            .any(|p| !matches!(p["resident_windows"].as_u64(), Some(1..=8)))
        || r["imports"].as_array().is_none_or(|a| a.len() != 2)
        || r["imports"][0]["rows"] != 905
        || r["imports"][0]["season_type"] != "regular"
        || r["imports"][1]["rows"] != 332
        || r["imports"][1]["season_type"] != "playoff"
        || r["warm_query_ms"].as_array().is_none_or(|a| a.len() != 20)
        || r["missing_sampled_phases"] != json!([])
    {
        return Err(fail("incomplete normal workload"));
    }
    let mut required: BTreeSet<String> = [
        "blank_browser",
        "startup",
        "archive_regular",
        "archive_playoff",
        "warm_query",
        "resident_settled",
        "engine_restarted",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let ids: BTreeSet<_> = packages.iter().filter_map(|p| p["id"].as_str()).collect();
    if ids.len() != 75 {
        return Err(fail("duplicate package IDs"));
    }
    required.extend(ids.iter().map(|id| format!("package_{id}")));
    if samples
        .iter()
        .map(|s| s.phase.clone())
        .collect::<BTreeSet<_>>()
        != required
        || r["memory"].as_array().is_none_or(|a| a.len() != 82)
    {
        return Err(fail("wrong normal phase coverage"));
    }
    let post = &r["post_binding"];
    if post["trace_event_count"].as_u64() != Some(trace.marks.count as u64) {
        return Err(fail("trace event mismatch"));
    }
    let root: u32 = r["root_process_id"]
        .as_u64()
        .ok_or_else(|| fail("missing root PID"))?
        .try_into()?;
    if post["root_pid"].as_u64() != Some(u64::from(root)) {
        return Err(fail("root identity mismatch"));
    }
    let mut types = BTreeMap::new();
    for p in post["process_info_after"]
        .as_array()
        .ok_or_else(|| fail("missing types"))?
    {
        let id: u32 = p["id"]
            .as_u64()
            .ok_or_else(|| fail("missing PID"))?
            .try_into()?;
        let kind = p["type"]
            .as_str()
            .ok_or_else(|| fail("missing process type"))?;
        if id == 0 || types.insert(id, kind.to_owned()).is_some() {
            return Err(fail("duplicate native PID"));
        }
    }
    if types.get(&root).map(String::as_str) != Some("browser") {
        return Err(fail("root is not native browser"));
    }
    let mut roles = types
        .iter()
        .map(|(id, kind)| {
            (
                *id,
                if kind == "renderer" {
                    "unclassified_renderer".into()
                } else {
                    kind.clone()
                },
            )
        })
        .collect::<BTreeMap<u32, String>>();
    let mut app = BTreeSet::new();
    let mut ui = BTreeSet::new();
    let mut tokens = BTreeSet::new();
    let (mut pages, mut engines) = (0, 0);
    let mut markers = Vec::new();
    for m in post["markers"]
        .as_array()
        .ok_or_else(|| fail("missing markers"))?
    {
        let name = m["name"].as_str().ok_or_else(|| fail("missing token"))?;
        if !tokens.insert(name) {
            return Err(fail("duplicate marker token"));
        }
        let pid = marker_pid(&trace.marks, name)?;
        if m["pid"].as_u64() != Some(u64::from(pid))
            || types.get(&pid).map(String::as_str) != Some("renderer")
        {
            return Err(fail("marker/native renderer mismatch"));
        }
        let kind = m["role"]
            .as_str()
            .ok_or_else(|| fail("missing marker role"))?;
        let url = m["url"]
            .as_str()
            .ok_or_else(|| fail("missing marker URL"))?;
        if kind == "workbench_page" || kind == "current_engine" || kind == "browser_ui" {
            let id = m["target_id"]
                .as_str()
                .ok_or_else(|| fail("missing marker target"))?;
            let expected = if kind == "workbench_page" {
                "page"
            } else if kind == "current_engine" {
                "worker"
            } else {
                "browser_ui"
            };
            let targets = post["target_infos"]
                .as_array()
                .ok_or_else(|| fail("missing targets"))?
                .iter()
                .filter(|t| t["targetId"] == id && t["type"] == expected && t["url"] == url)
                .count();
            if targets != 1 {
                return Err(fail("target/URL identity mismatch"));
            }
        }
        match kind {
            "workbench_page" => {
                pages += 1;
                app.insert(pid);
            }
            "current_engine" => {
                engines += 1;
                app.insert(pid);
            }
            "service_worker" => {
                app.insert(pid);
            }
            "browser_ui" => {
                if !url.starts_with("chrome://") {
                    return Err(fail("unexpected browser UI URL"));
                }
                ui.insert(pid);
            }
            _ => return Err(fail("unknown marker role")),
        };
        markers.push(json!({"role":kind,"url":url,"pid":pid,"name":name}));
    }
    if pages != 1 || engines != 1 || !app.is_disjoint(&ui) {
        return Err(fail("missing/conflicting mandatory renderer roles"));
    }
    for pid in &app {
        roles.insert(*pid, "workbench_renderer_group".into());
    }
    for pid in &ui {
        roles.insert(*pid, "chrome_browser_ui_renderer".into());
    }
    let mut births = BTreeMap::new();
    for b in post["process_births"]
        .as_array()
        .ok_or_else(|| fail("missing process births"))?
    {
        let pid: u32 = b["pid"]
            .as_u64()
            .ok_or_else(|| fail("missing birth PID"))?
            .try_into()?;
        let time = b["created_unix_ms"]
            .as_u64()
            .ok_or_else(|| fail("missing creation time"))?;
        if births.insert(pid, time).is_some() {
            return Err(fail("duplicate birth PID"));
        }
    }
    let root_birth = *births
        .get(&root)
        .ok_or_else(|| fail("missing root creation time"))?;
    if app.iter().any(|pid| !births.contains_key(pid)) {
        return Err(fail("missing mandatory renderer creation time"));
    }
    let mut annotated = Vec::new();
    for (i, s) in samples.iter().enumerate() {
        if !s.processes.iter().any(|p| p.id == root) {
            return Err(fail("sample root absent"));
        }
        annotated.push(breakdown(
            s,
            i.checked_sub(1).map(|i| samples[i].elapsed_ms),
            root_birth,
            &births,
            &roles,
        )?);
    }
    for p in r["memory"]
        .as_array()
        .ok_or_else(|| fail("missing phase metrics"))?
    {
        let group: Vec<_> = annotated
            .iter()
            .filter(|s| s["phase"] == p["phase"])
            .collect();
        if p["samples"].as_u64() != Some(group.len() as u64)
            || group
                .iter()
                .filter_map(|s| s["private_bytes"].as_u64())
                .max()
                != p["peak_private_bytes"].as_u64()
        {
            return Err(fail("phase/sample maximum mismatch"));
        }
    }
    let peak = annotated
        .iter()
        .max_by_key(|s| s["private_bytes"].as_u64())
        .ok_or_else(|| fail("missing peak"))?;
    if peak["private_bytes"] != r["sampled_peak_private_bytes"] {
        return Err(fail("group maximum mismatch"));
    }
    let working = samples.iter().try_fold(0u64, |maximum, s| -> Result<u64> {
        let sum = s.processes.iter().try_fold(0u64, |total, p| {
            total
                .checked_add(p.working_set_bytes)
                .ok_or_else(|| fail("working-set byte overflow"))
        })?;
        Ok(maximum.max(sum))
    })?;
    if Some(working) != r["sampled_peak_working_set_bytes"].as_u64() {
        return Err(fail("working set maximum mismatch"));
    }
    let selected = [
        "blank_browser",
        "startup",
        "package_20212022-regular",
        "package_20212022-playoff",
        "archive_regular",
        "archive_playoff",
        "resident_settled",
        "engine_restarted",
    ]
    .iter()
    .filter_map(|phase| {
        annotated
            .iter()
            .filter(|s| s["phase"] == *phase)
            .max_by_key(|s| s["private_bytes"].as_u64())
            .cloned()
    })
    .collect::<Vec<_>>();
    Ok(
        json!({"artifact":r["artifact"],"browser":r["browser"],"archive":r["archive"],"package_ids":packages.iter().map(|p|p["id"].clone()).collect::<Vec<_>>(),"source_workload_sha256":r["source_workload_sha256"],"normal_peak":peak,"selected_phase_maxima":selected,"markers":markers,"post_measurement_role_candidates":roles,"process_births":births,"root_birth_unix_ms":root_birth,"post_trace_events_streamed":trace.marks.count,"normal_sample_count":samples.len(),"normal_phase_count":82,"private_250_mib_passed":r["provisional_250_mib_target"]["sampled_private_bytes_below_target"],"working_set_250_mib_passed":r["provisional_250_mib_target"]["sampled_sum_working_set_below_target"],"birth_qualification":"Live creation <= root creation + previous sample elapsed -1000ms; first sample unknown. Endpoint clock drift <=100ms; unobserved clock changes not attested.","scope":"Process labels are not thread allocations or causal/independent app costs. All PIDs/bytes remain in each total; post-only tracing processes absent from prefix add no bytes."}),
    )
}
fn main() -> Result<()> {
    let dirs: Vec<_> = std::env::args_os().skip(1).collect();
    if dirs.len() != 2 {
        return Err(fail("provide two full normal-post-binding directories"));
    }
    let runs = dirs
        .iter()
        .map(|p| analyze(Path::new(p)))
        .collect::<Result<Vec<_>>>()?;
    for field in [
        "artifact",
        "browser",
        "archive",
        "package_ids",
        "source_workload_sha256",
    ] {
        if runs[0][field] != runs[1][field] {
            return Err(fail("mismatched repeated workload/source identity"));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"experiment":"MISER-EXP-020","runs":runs}))?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_ambiguous_marker() {
        let mut m = Marks::default();
        m.pids.insert("m".into(), BTreeSet::from([1, 2]));
        assert!(marker_pid(&m, "m").is_err());
        assert!(marker_pid(&m, "missing").is_err());
    }
    #[test]
    fn birth_after_sample_and_first_sample_stay_unknown() {
        let b = BTreeMap::from([(1, 5000)]);
        let r = BTreeMap::from([(1, "known".into())]);
        assert_eq!(role(1, None, 1000, &b, &r), "unclassified");
        assert_eq!(role(1, Some(2000), 1000, &b, &r), "unclassified");
        assert_eq!(role(1, Some(6000), 1000, &b, &r), "known");
    }
    #[test]
    fn missing_birth_stays_unknown() {
        assert_eq!(
            role(
                1,
                Some(6000),
                1000,
                &BTreeMap::new(),
                &BTreeMap::from([(1, "known".into())])
            ),
            "unclassified"
        );
    }
    #[test]
    fn every_unknown_byte_is_counted() {
        let s = Sample {
            phase: "test".into(),
            elapsed_ms: 10,
            processes: vec![
                Process {
                    id: 1,
                    private_bytes: 10,
                    working_set_bytes: 10,
                },
                Process {
                    id: 2,
                    private_bytes: 20,
                    working_set_bytes: 20,
                },
            ],
        };
        let b = breakdown(&s, None, 0, &BTreeMap::new(), &BTreeMap::new()).expect("breakdown");
        assert_eq!(b["private_bytes"], 30);
        assert_eq!(b["private_bytes_by_role"]["unclassified"], 30);
    }
    #[test]
    fn duplicate_sample_pids_are_rejected() {
        let s = Sample {
            phase: "test".into(),
            elapsed_ms: 10,
            processes: vec![
                Process {
                    id: 1,
                    private_bytes: 10,
                    working_set_bytes: 10,
                },
                Process {
                    id: 1,
                    private_bytes: 20,
                    working_set_bytes: 20,
                },
            ],
        };
        assert!(breakdown(&s, None, 0, &BTreeMap::new(), &BTreeMap::new()).is_err());
    }
    #[test]
    fn boundary_rejects_early_attribution_and_clock_drift() {
        let mut r = json!({"completed":true,"normal_boundary":{"sampler_exit_code":0,"sample_count":2,"monotonic_ns":"100"},"post_binding":{"verified":true,"trace_complete":{"dataLossOccurred":false},"started_monotonic_ns":"101","finished_monotonic_ns":"102"},"post_binding_no_new_samples":true,"host_clock_start":{"utc_ms":1000,"monotonic_ns":"0"},"host_clock_end":{"utc_ms":1001,"monotonic_ns":"1000000"}});
        assert!(boundary(&r, 2).is_ok());
        r["post_binding"]["started_monotonic_ns"] = json!("99");
        assert!(boundary(&r, 2).is_err());
        r["post_binding"]["started_monotonic_ns"] = json!("101");
        r["host_clock_end"]["utc_ms"] = json!(1200);
        assert!(boundary(&r, 2).is_err());
        assert!(boundary(&r, 3).is_err());
    }
    #[test]
    fn overflowing_private_counters_are_rejected() {
        let s = Sample {
            phase: "test".into(),
            elapsed_ms: 1,
            processes: vec![
                Process {
                    id: 1,
                    private_bytes: u64::MAX,
                    working_set_bytes: 1,
                },
                Process {
                    id: 2,
                    private_bytes: 1,
                    working_set_bytes: 1,
                },
            ],
        };
        assert!(breakdown(&s, None, 0, &BTreeMap::new(), &BTreeMap::new()).is_err());
    }
}
