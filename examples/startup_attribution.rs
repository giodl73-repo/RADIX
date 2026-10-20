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
    completed: bool,
    artifact: Value,
    browser: String,
    trace_events: usize,
    trace_complete: Value,
    snapshots: Vec<Snapshot>,
    #[serde(default)]
    allocator_dumps: bool,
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
fn analyze(dir: &Path) -> Result<Value> {
    let report: Report = read(&dir.join("report.json"), 16 << 20)?;
    let trace: Envelope = read(&dir.join("trace.json"), 128 << 20)?;
    let samples: Vec<Sample> = read(&dir.join("samples.json"), 32 << 20)?;
    if !report.completed
        || report.trace_complete["dataLossOccurred"] != false
        || report.trace_events != trace.trace.events
    {
        return Err(fail("incomplete/lossy diagnostic"));
    }
    let expected = [
        "diagnostic_blank",
        "diagnostic_catalog_ready",
        "diagnostic_offline_ready",
        "diagnostic_idle_15s",
        "diagnostic_idle_40s",
        "diagnostic_loaded_one",
        "diagnostic_engine_restarted",
    ];
    if report
        .snapshots
        .iter()
        .map(|s| s.phase.as_str())
        .ne(expected)
    {
        return Err(fail("wrong diagnostic phase coverage"));
    }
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
        if snap.engine_workers.len() != usize::from(i >= 5) {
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
    let with_allocators = dirs.last().is_some_and(|arg| arg == "--allocators");
    if with_allocators {
        dirs.pop();
    }
    if dirs.len() != 2 {
        return Err(fail(
            "provide two fresh diagnostic output directories [--allocators]",
        ));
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
                run["allocator_provider_dumps"] = allocators::analyze(Path::new(dir), pid)?;
            }
            Ok(run)
        })
        .collect::<Result<_>>()?;
    let refuted = runs
        .iter()
        .all(|run| run["all_app_workers_share_page_pid"] == true);
    let experiment = if with_allocators {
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
