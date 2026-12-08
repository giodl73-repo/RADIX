//! Stream trace events, retaining only the small set needed for process attribution.
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs::File,
    io::{self, BufReader},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[path = "support/allocators.rs"]
mod allocators;

#[derive(Deserialize)]
struct Event {
    name: String,
    #[serde(default)]
    pid: u32,
    #[serde(default)]
    tid: i64,
    #[serde(default)]
    ph: String,
    #[serde(default)]
    ts: u64,
    #[serde(default)]
    id: Value,
    #[serde(default)]
    id2: Value,
    #[serde(default)]
    args: Value,
}
#[derive(Default, Serialize)]
struct Trace {
    events: usize,
    commits: Vec<Commit>,
    workers: Vec<Worker>,
    process_names: BTreeMap<u32, String>,
}
#[derive(Serialize)]
struct Commit {
    pid: u32,
    frame: String,
    url: String,
}
#[derive(Serialize)]
struct Worker {
    pid: u32,
    tid: u32,
    id: String,
    url: String,
}
#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "traceEvents", deserialize_with = "stream_events")]
    trace: Trace,
}

fn stream_events<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Trace, D::Error> {
    struct Events;
    impl<'de> de::Visitor<'de> for Events {
        type Value = Trace;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("trace event array")
        }
        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Trace, A::Error> {
            let mut trace = Trace::default();
            while let Some(event) = seq.next_element::<Event>()? {
                trace.events += 1;
                let data = &event.args["data"];
                if event.name == "CommitLoad" {
                    if let (Some(frame), Some(url)) = (data["frame"].as_str(), data["url"].as_str())
                    {
                        trace.commits.push(Commit {
                            pid: event.pid,
                            frame: frame.into(),
                            url: url.into(),
                        });
                    }
                } else if event.name == "TracingSessionIdForWorker" {
                    let field = |key| {
                        data[key]
                            .as_str()
                            .map(String::from)
                            .ok_or_else(|| de::Error::custom("missing worker identity"))
                    };
                    trace.workers.push(Worker {
                        pid: event.pid,
                        tid: event
                            .tid
                            .try_into()
                            .map_err(|_| de::Error::custom("invalid worker thread ID"))?,
                        id: field("workerId")?,
                        url: field("url")?,
                    });
                } else if event.name == "process_name"
                    && let Some(name) = event.args["name"].as_str()
                {
                    trace.process_names.insert(event.pid, name.into());
                }
            }
            Ok(trace)
        }
    }
    deserializer.deserialize_seq(Events)
}

#[derive(Deserialize)]
struct Target {
    #[serde(rename = "targetId")]
    id: String,
    #[serde(rename = "type")]
    kind: String,
    url: String,
    attached: bool,
}
#[derive(Deserialize)]
struct ProcessType {
    id: u32,
    #[serde(rename = "type")]
    kind: String,
}
#[derive(Deserialize)]
struct Snapshot {
    phase: String,
    sample_before_index: usize,
    sample_after_index: usize,
    process_types: Vec<ProcessType>,
    target_infos: Vec<Target>,
    engine_workers: Vec<Value>,
    frame_tree: Value,
    main_heap: Value,
    state: Value,
    #[serde(default)]
    dump_request: Option<DumpRequest>,
    #[serde(default)]
    dump_response: Option<DumpResponse>,
}
#[derive(Deserialize)]
struct DumpRequest {
    deterministic: bool,
    #[serde(rename = "levelOfDetail")]
    level: String,
}
#[derive(Deserialize)]
struct DumpResponse {
    success: bool,
    #[serde(rename = "dumpGuid")]
    guid: String,
}
#[derive(Deserialize)]
struct Report {
    #[serde(default)]
    experiment: String,
    #[serde(default)]
    allocator_idle: Option<Value>,
    completed: bool,
    artifact: Value,
    browser: String,
    trace_events: usize,
    trace_complete: Value,
    snapshots: Vec<Snapshot>,
    #[serde(default)]
    allocator_dumps: bool,
    #[serde(default)]
    workload_mode: String,
    #[serde(default)]
    packages: Vec<Value>,
    #[serde(default)]
    imports: Vec<Value>,
    #[serde(default)]
    warm_query_ms: Vec<f64>,
}
#[derive(Deserialize)]
struct Process {
    id: u32,
    private_bytes: u64,
}
#[derive(Deserialize)]
struct Sample {
    phase: String,
    elapsed_ms: u64,
    processes: Vec<Process>,
}

fn fail(message: &str) -> Box<dyn Error> {
    io::Error::other(message).into()
}
fn read<T: de::DeserializeOwned>(path: &Path, limit: u64) -> Result<T> {
    let file = File::open(path)?;
    if file.metadata()?.len() > limit {
        return Err(fail("input exceeds analysis bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(file))?)
}
fn app_pid(trace: &Trace, frame: &str, url: &str) -> Result<u32> {
    let pids: BTreeSet<_> = trace
        .commits
        .iter()
        .filter(|c| c.frame == frame && c.url == url)
        .map(|c| c.pid)
        .collect();
    if pids.len() != 1 || pids.contains(&0) {
        return Err(fail("missing/ambiguous application PID"));
    }
    Ok(*pids.first().ok_or_else(|| fail("missing PID"))?)
}
fn worker_links(
    trace: &Trace,
    targets: &BTreeMap<&str, &Target>,
    url: &str,
) -> Result<(u32, BTreeSet<u32>)> {
    let mut sw = BTreeSet::new();
    let mut engines = BTreeSet::new();
    let mut seen = BTreeMap::new();
    for worker in trace.workers.iter().filter(|w| w.url.starts_with(url)) {
        let target = targets
            .get(worker.id.as_str())
            .ok_or_else(|| fail("worker has no captured target identity"))?;
        if target.url != worker.url || worker.pid == 0 {
            return Err(fail("worker URL/PID mismatch"));
        }
        if seen
            .insert(&worker.id, worker.pid)
            .is_some_and(|pid| pid != worker.pid)
        {
            return Err(fail("worker moved between PIDs"));
        }
        if worker.url == format!("{url}sw.js") && target.kind == "service_worker" {
            sw.insert(worker.pid);
        } else if worker.url == format!("{url}src/worker.js") && target.kind == "worker" {
            engines.insert(worker.pid);
        } else {
            return Err(fail("unexpected application worker identity"));
        }
    }
    if sw.len() != 1 || engines.is_empty() {
        return Err(fail("missing/ambiguous worker mapping"));
    }
    Ok((*sw.first().ok_or_else(|| fail("missing SW PID"))?, engines))
}
const STARTUP_PHASES: &[&str] = &[
    "diagnostic_blank",
    "diagnostic_catalog_ready",
    "diagnostic_offline_ready",
    "diagnostic_idle_15s",
    "diagnostic_idle_40s",
    "diagnostic_loaded_one",
    "diagnostic_engine_restarted",
];
const FULL_PHASES: &[&str] = &[
    "diagnostic_blank",
    "diagnostic_catalog_ready",
    "diagnostic_offline_ready",
    "diagnostic_after_8",
    "diagnostic_after_9",
    "diagnostic_after_75",
    "diagnostic_archive_regular",
    "diagnostic_archive_playoff",
    "diagnostic_queries_settled",
    "diagnostic_engine_restarted",
];
fn idle_mode(report: &Report) -> Result<bool> {
    let Some(idle) = &report.allocator_idle else {
        if report.experiment == "MISER-EXP-035" {
            return Err(fail("idle metadata missing"));
        }
        return Ok(false);
    };
    let clock = |name: &str| -> Result<u128> {
        Ok(idle[name]
            .as_str()
            .ok_or_else(|| fail("idle clock missing"))?
            .parse()?)
    };
    let duration = clock("finished_monotonic_ns")?
        .checked_sub(clock("started_monotonic_ns")?)
        .ok_or_else(|| fail("backwards idle clock"))?;
    if report.experiment != "MISER-EXP-035"
        || report.workload_mode != "full75"
        || idle["requested_ms"] != 40000
        || idle["diagnostic"] != true
        || idle["acceptance_eligible"] != false
        || idle["root_alive_before"] != true
        || idle["root_alive_after"] != true
        || !(40_000_000_000..=45_000_000_000).contains(&duration)
    {
        return Err(fail("invalid allocator idle protocol"));
    }
    Ok(true)
}
fn validate_coverage(report: &Report) -> Result<()> {
    let idle = idle_mode(report)?;
    let mut expected = match report.workload_mode.as_str() {
        "" | "startup" => STARTUP_PHASES,
        "full75" => FULL_PHASES,
        _ => return Err(fail("unknown workload mode")),
    }
    .to_vec();
    if idle {
        expected.push("diagnostic_restart_idle_40s");
    }
    if report
        .snapshots
        .iter()
        .map(|s| s.phase.as_str())
        .ne(expected.iter().copied())
    {
        return Err(fail("wrong diagnostic phase coverage"));
    }
    if report.workload_mode == "full75" {
        let ids: BTreeSet<_> = report
            .packages
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();
        if report.packages.len() != 75
            || ids.len() != 75
            || report
                .packages
                .iter()
                .any(|p| !matches!(p["resident_windows"].as_u64(), Some(1..=8)))
            || report.imports.len() != 2
            || report.imports[0]["season_type"] != "regular"
            || report.imports[0]["rows"] != 905
            || report.imports[1]["season_type"] != "playoff"
            || report.imports[1]["rows"] != 332
            || report.warm_query_ms.len() != 20
            || report
                .warm_query_ms
                .iter()
                .any(|ms| !ms.is_finite() || *ms < 0.0)
        {
            return Err(fail("incomplete/invalid full workload"));
        }
        if report
            .snapshots
            .iter()
            .filter(|s| s.dump_request.is_some())
            .count()
            != 9 + usize::from(idle)
            || report.snapshots[1].dump_request.is_some()
        {
            return Err(fail("wrong full-workload dump coverage"));
        }
    }
    Ok(())
}
fn analyze(dir: &Path) -> Result<Value> {
    let report: Report = read(&dir.join("report.json"), 16 << 20)?;
    let trace: Envelope = read(
        &dir.join("trace.json"),
        if idle_mode(&report)? {
            192 << 20
        } else {
            128 << 20
        },
    )?;
    let samples: Vec<Sample> = read(&dir.join("samples.json"), 32 << 20)?;
    if !report.completed
        || report.trace_complete["dataLossOccurred"] != false
        || report.trace_events != trace.trace.events
    {
        return Err(fail("incomplete/lossy diagnostic"));
    }
    validate_coverage(&report)?;
    let url = report.snapshots[1].state["url"]
        .as_str()
        .ok_or_else(|| fail("missing application URL"))?;
    let frame = report.snapshots[1].frame_tree["frameTree"]["frame"]["id"]
        .as_str()
        .ok_or_else(|| fail("missing root frame"))?;
    let page_pid = app_pid(&trace.trace, frame, url)?;
    let targets: BTreeMap<_, _> = report
        .snapshots
        .iter()
        .flat_map(|s| &s.target_infos)
        .map(|t| (t.id.as_str(), t))
        .collect();
    let (sw_pid, engine_pids) = worker_links(&trace.trace, &targets, url)?;
    let ui_pids: BTreeSet<_> = trace
        .trace
        .commits
        .iter()
        .filter(|c| c.url.starts_with("chrome://omnibox-popup.top-chrome/"))
        .map(|c| c.pid)
        .collect();
    let mut phases = Vec::new();
    for (i, snap) in report.snapshots.iter().enumerate() {
        let count = samples.iter().filter(|s| s.phase == snap.phase).count();
        let sample = samples
            .get(snap.sample_before_index)
            .ok_or_else(|| fail("bad snapshot sample index"))?;
        if count < 8
            || sample.phase != snap.phase
            || snap.sample_after_index < snap.sample_before_index
            || snap.sample_after_index >= samples.len()
        {
            return Err(fail("insufficient/misaligned stage samples"));
        }
        if snap.engine_workers.len()
            != usize::from(
                i >= if report.workload_mode == "full75" {
                    3
                } else {
                    5
                },
            )
        {
            return Err(fail("unexpected engine-worker lifecycle"));
        }
        let roles: BTreeMap<_, _> = snap
            .process_types
            .iter()
            .map(|p| (p.id, p.kind.as_str()))
            .collect();
        let sample_pids: BTreeSet<_> = sample.processes.iter().map(|p| p.id).collect();
        if roles.len() != snap.process_types.len() || sample_pids.len() != sample.processes.len() {
            return Err(fail("duplicate process IDs in attribution sample"));
        }
        if i > 0
            && (roles.get(&page_pid) != Some(&"renderer")
                || !sample.processes.iter().any(|p| p.id == page_pid))
        {
            return Err(fail("application PID is not a sampled renderer"));
        }
        let mut bytes = BTreeMap::<String, u64>::new();
        for p in &sample.processes {
            let role = if p.id == page_pid {
                "workbench_renderer"
            } else if ui_pids.contains(&p.id) {
                "chrome_omnibox_renderer"
            } else {
                roles.get(&p.id).copied().unwrap_or("unmapped")
            };
            *bytes.entry(role.into()).or_default() += p.private_bytes;
        }
        let sw_attached = snap
            .target_infos
            .iter()
            .filter(|t| t.kind == "service_worker")
            .all(|t| t.attached);
        phases.push(json!({"phase":snap.phase,"samples":count,"sample_elapsed_ms":sample.elapsed_ms,"private_bytes_by_role":bytes,"main_heap":snap.main_heap,"engine_workers":snap.engine_workers.len(),"service_worker_targets":snap.target_infos.iter().filter(|t| t.kind=="service_worker").count(),"all_service_workers_attached":sw_attached}));
    }
    if report.workload_mode == "full75" {
        for (phase, snapshot) in phases.iter_mut().zip(&report.snapshots) {
            phase["state"] = snapshot.state.clone();
        }
        for package in &report.packages {
            let id = package["id"]
                .as_str()
                .ok_or_else(|| fail("package ID missing"))?;
            let phase = format!("package_{id}");
            if samples
                .iter()
                .filter(|sample| sample.phase == phase)
                .count()
                < 2
            {
                return Err(fail("missing package samples"));
            }
        }
    }
    let mut gaps: Vec<_> = samples
        .windows(2)
        .map(|pair| {
            pair[1]
                .elapsed_ms
                .checked_sub(pair[0].elapsed_ms)
                .filter(|gap| *gap > 0)
                .ok_or_else(|| fail("nonmonotonic sampler clock"))
        })
        .collect::<Result<_>>()?;
    gaps.sort_unstable();
    Ok(
        json!({"artifact":report.artifact,"browser":report.browser,"page_pid":page_pid,"service_worker_pid":sw_pid,"engine_pids":engine_pids,"chrome_omnibox_pids":ui_pids,"all_app_workers_share_page_pid":sw_pid==page_pid && engine_pids.iter().all(|pid| *pid==page_pid),"trace_events_streamed":trace.trace.events,"retained_frame_commits":trace.trace.commits,"retained_worker_markers":trace.trace.workers,"process_names":trace.trace.process_names,"median_sampler_gap_ms":gaps.get(gaps.len()/2),"maximum_sampler_gap_ms":gaps.last(),"phases":phases}),
    )
}
fn main() -> Result<()> {
    let mut dirs: Vec<_> = std::env::args_os().skip(1).collect();
    let allow_incomplete = dirs
        .last()
        .is_some_and(|arg| arg == "--allow-incomplete-dumps");
    if allow_incomplete {
        dirs.pop();
    }
    let with_allocators = dirs.last().is_some_and(|arg| arg == "--allocators");
    if with_allocators {
        dirs.pop();
    }
    if dirs.len() != 2 {
        return Err(fail(
            "provide two fresh diagnostic output directories [--allocators [--allow-incomplete-dumps]]",
        ));
    }
    if allow_incomplete && !with_allocators {
        return Err(fail("incomplete mode requires allocators"));
    }
    let runs: Vec<_> = dirs
        .iter()
        .map(|dir| {
            let mut run = analyze(Path::new(dir))?;
            if with_allocators {
                let pid = run["page_pid"]
                    .as_u64()
                    .ok_or_else(|| fail("missing app PID"))?
                    .try_into()?;
                run["allocator_provider_dumps"] =
                    allocators::analyze(Path::new(dir), pid, allow_incomplete)?;
            }
            Ok(run)
        })
        .collect::<Result<_>>()?;
    let refuted = runs
        .iter()
        .all(|run| run["all_app_workers_share_page_pid"] == true);
    let modes: Vec<Report> = dirs
        .iter()
        .map(|dir| read(&Path::new(dir).join("report.json"), 16 << 20))
        .collect::<Result<_>>()?;
    if modes[0].workload_mode != modes[1].workload_mode {
        return Err(fail("mixed diagnostic workload modes"));
    }
    if idle_mode(&modes[0])? != idle_mode(&modes[1])? {
        return Err(fail("mixed allocator idle modes"));
    }
    let experiment = if idle_mode(&modes[0])? {
        if !with_allocators {
            return Err(fail("idle workload requires allocator analysis"));
        }
        "MISER-EXP-035"
    } else if modes[0].workload_mode == "full75" {
        if !with_allocators {
            return Err(fail("full workload requires allocator analysis"));
        }
        "MISER-EXP-016"
    } else if with_allocators {
        "MISER-EXP-015"
    } else {
        "MISER-EXP-014"
    };
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":experiment,"scope":"Instrumented diagnostic, not normal resource acceptance. OS phase-end samples and CDP snapshots are not simultaneous; per-process bytes do not isolate thread allocations.","separate_service_worker_renderer_hypothesis_refuted":refuted,"runs":runs})
        )?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_may_use_a_negative_thread_sentinel() {
        let result: Envelope = serde_json::from_str(
            r#"{"traceEvents":[{"name":"periodic_interval","pid":1,"tid":-1}]}"#,
        )
        .expect("metadata");
        assert_eq!(result.trace.events, 1);
    }
    #[test]
    fn streams_ignored_events_without_retaining_them() {
        let input = r#"{"traceEvents":[{"name":"Other","pid":1,"args":{"large":[1,2,3]}},{"name":"CommitLoad","pid":2,"args":{"data":{"frame":"f","url":"u"}}},{"name":"Other","pid":3}]}"#;
        let result: Envelope = serde_json::from_str(input).expect("trace");
        assert_eq!(result.trace.events, 3);
        assert_eq!(result.trace.commits.len(), 1);
        assert!(result.trace.workers.is_empty());
    }
    #[test]
    fn refuses_ambiguous_page_process_identity() {
        let trace = Trace {
            commits: vec![
                Commit {
                    pid: 1,
                    frame: "f".into(),
                    url: "u".into(),
                },
                Commit {
                    pid: 2,
                    frame: "f".into(),
                    url: "u".into(),
                },
            ],
            ..Trace::default()
        };
        assert!(app_pid(&trace, "f", "u").is_err());
    }
    #[test]
    fn refuses_worker_marker_without_matching_target() {
        let trace = Trace {
            workers: vec![Worker {
                pid: 1,
                tid: 2,
                id: "missing".into(),
                url: "u/sw.js".into(),
            }],
            ..Trace::default()
        };
        assert!(worker_links(&trace, &BTreeMap::new(), "u/").is_err());
    }
}

#[cfg(test)]
mod full_tests {
    use super::*;
    fn fixture() -> Report {
        serde_json::from_value(json!({
            "completed":true,"artifact":{},"browser":"test","trace_events":0,"trace_complete":{},
            "allocator_dumps":true,"workload_mode":"full75",
            "packages":(0..75).map(|i| json!({"id":format!("p{i}"),"resident_windows":8})).collect::<Vec<_>>(),
            "imports":[{"season_type":"regular","rows":905},{"season_type":"playoff","rows":332}],
            "warm_query_ms":vec![1;20],
            "snapshots":FULL_PHASES.iter().enumerate().map(|(i,p)| json!({
                "phase":p,"sample_before_index":0,"sample_after_index":0,"process_types":[],"target_infos":[],
                "engine_workers":[],"frame_tree":{},"main_heap":{},"state":{},
                "dump_request":if i==1 {Value::Null} else {json!({"deterministic":false,"levelOfDetail":"detailed"})}
            })).collect::<Vec<_>>()
        })).expect("fixture")
    }
    #[test]
    fn idle_mode_requires_exact_metadata_and_extra_checkpoint() {
        let mut r = fixture();
        r.experiment = "MISER-EXP-035".into();
        assert!(validate_coverage(&r).is_err());
        r.allocator_idle = Some(
            json!({"requested_ms":40000,"diagnostic":true,"acceptance_eligible":false,"root_alive_before":true,"root_alive_after":true,"started_monotonic_ns":"0","finished_monotonic_ns":"40000000000"}),
        );
        assert!(validate_coverage(&r).is_err());
        r.snapshots.push(serde_json::from_value(json!({"phase":"diagnostic_restart_idle_40s","sample_before_index":0,"sample_after_index":0,"process_types":[],"target_infos":[],"engine_workers":[],"frame_tree":{},"main_heap":{},"state":{},"dump_request":{"deterministic":false,"levelOfDetail":"detailed"}})).unwrap());
        assert!(validate_coverage(&r).is_ok());
        r.allocator_idle.as_mut().unwrap()["acceptance_eligible"] = json!(true);
        assert!(validate_coverage(&r).is_err());
    }
    #[test]
    fn full_coverage_rejects_swapped_or_missing_checkpoint() {
        let mut report = fixture();
        assert!(validate_coverage(&report).is_ok());
        report.snapshots.swap(3, 4);
        assert!(validate_coverage(&report).is_err());
        report.snapshots.swap(3, 4);
        report.snapshots.pop();
        assert!(validate_coverage(&report).is_err());
    }
    #[test]
    fn full_coverage_rejects_incomplete_workload_and_residency() {
        let mut report = fixture();
        report.packages.pop();
        assert!(validate_coverage(&report).is_err());
        let mut report = fixture();
        report.packages[0]["resident_windows"] = json!(9);
        assert!(validate_coverage(&report).is_err());
        let mut report = fixture();
        report.imports[1]["rows"] = json!(331);
        assert!(validate_coverage(&report).is_err());
        let mut report = fixture();
        report.warm_query_ms.pop();
        assert!(validate_coverage(&report).is_err());
        let mut report = fixture();
        report.snapshots[0].dump_request = None;
        assert!(validate_coverage(&report).is_err());
    }
}
