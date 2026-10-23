//! Stream retained diagnostic traces; rank independent provider children, never sum.
use serde::{
    Deserialize, Deserializer,
    de::{self, DeserializeSeed, IgnoredAny},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs::{self, File},
    io::{self, BufReader},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[path = "support/viewport_layout.rs"]
mod viewport_layout;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn read(p: &Path) -> Result<Value> {
    if fs::metadata(p)?.len() > 16 << 20 {
        return Err(fail("metadata exceeds bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(File::open(p)?))?)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn unsigned(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned value"))
}
fn bytes(v: &Value) -> Result<BTreeMap<String, u64>> {
    let mut out = BTreeMap::new();
    // Structural placeholder nodes may have no attributes. Preserve absence;
    // never manufacture a zero-valued size/effective_size for them.
    if v.is_null() {
        return Ok(out);
    }
    for (key, a) in v.as_object().ok_or_else(|| fail("missing attributes"))? {
        if a["units"] == "bytes" {
            if a["type"] != "scalar" {
                return Err(fail("unsupported byte attribute type"));
            }
            let s = a["value"]
                .as_str()
                .ok_or_else(|| fail("byte scalar is not hex text"))?;
            out.insert(
                key.clone(),
                u64::from_str_radix(s.strip_prefix("0x").unwrap_or(s), 16)?,
            );
        } else if matches!(key.as_str(), "size" | "effective_size") {
            return Err(fail("size metric has wrong units"));
        }
    }
    Ok(out)
}
fn summarize(nodes: &serde_json::Map<String, Value>) -> Result<Value> {
    let globals = nodes
        .keys()
        .filter(|s| s.as_str() == "global" || s.starts_with("global/"))
        .count();
    let mut local = BTreeMap::new();
    for (name, n) in nodes {
        if name == "global" || name.starts_with("global/") {
            continue;
        }
        local.insert(
            name.clone(),
            json!({"guid":n["guid"],"raw_attributes":n["attrs"],"byte_values":bytes(&n["attrs"])?}),
        );
    }
    if local.is_empty() {
        return Err(fail("no process-local allocator nodes"));
    }
    let roots = local
        .iter()
        .filter(|(k, _)| !k.contains('/'))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut retained = BTreeSet::new();
    let mut ranks = serde_json::Map::new();
    let mut per_provider = serde_json::Map::new();
    for metric in ["effective_size", "size"] {
        let mut ranked = local
            .iter()
            .filter(|(k, _)| k.contains('/'))
            .filter_map(|(k, v)| v["byte_values"][metric].as_u64().map(|b| (b, k.clone())))
            .collect::<Vec<_>>();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let names = ranked
            .iter()
            .take(16)
            .map(|(_, name)| name.clone())
            .collect::<Vec<_>>();
        ranks.insert(metric.into(), json!(names));
        for (_, name) in ranked
            .iter()
            .filter(|(b, _)| *b >= 10 * 1048576)
            .chain(ranked.iter().take(16))
        {
            retained.insert(name.clone());
        }
        // Generic allocator aggregates otherwise crowd named Blink/GPU children
        // out of a global top list. Keep each provider's independent rankings.
        for provider in roots.keys() {
            let prefix = format!("{provider}/");
            let names = ranked
                .iter()
                .filter(|(_, name)| name.starts_with(&prefix))
                .take(16)
                .map(|(_, name)| name.clone())
                .collect::<Vec<_>>();
            for name in &names {
                retained.insert(name.clone());
            }
            let entry = per_provider
                .entry(provider.clone())
                .or_insert_with(|| json!({}));
            entry[metric] = json!(names);
        }
    }
    let selected = retained.clone();
    for name in selected {
        let mut parent = name.as_str();
        while let Some((prefix, _)) = parent.rsplit_once('/') {
            if local.contains_key(prefix) {
                retained.insert(prefix.into());
            }
            parent = prefix;
        }
    }
    let children = retained
        .into_iter()
        .map(|name| {
            let v = local.get(&name).expect("selected local node").clone();
            (name, v)
        })
        .collect::<BTreeMap<_, _>>();
    Ok(
        json!({"process_local_nodes":local.len(),"global_namespace_nodes_excluded_from_ranking":globals,"roots":roots,"ranked_child_paths":ranks,"per_provider_ranked_child_paths":per_provider,"selected_children_and_ancestors":children}),
    )
}
#[derive(Clone)]
struct Plan {
    phase: String,
    role: String,
    pid: u64,
    start: u64,
    end: u64,
    export: String,
    found: Option<Value>,
}
#[derive(Deserialize)]
struct Event {
    #[serde(default)]
    name: String,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    tid: i64,
    #[serde(default)]
    dur: Value,
    #[serde(default)]
    ph: String,
    #[serde(default)]
    pid: u64,
    #[serde(default)]
    ts: u64,
    #[serde(default)]
    id: Value,
    #[serde(default)]
    args: Value,
}
struct Stream<'a> {
    idle: bool,
    plans: &'a mut [Plan],
    events: usize,
    timeline: Option<viewport_layout::Timeline>,
    render_timeline: Option<viewport_layout::Timeline>,
}
impl Stream<'_> {
    fn event(&mut self, e: Event) -> Result<()> {
        self.events += 1;
        if let Some(timeline) = &mut self.render_timeline {
            timeline.observe(&e)?;
        }
        if let Some(timeline) = &mut self.timeline {
            timeline.observe(&e)?;
        }
        if e.ph != "v" || e.args.get("dumps").is_none() {
            return Ok(());
        }
        for p in self
            .plans
            .iter_mut()
            .filter(|p| p.pid == e.pid && p.start <= e.ts && e.ts <= p.end)
        {
            if e.id != p.export {
                return Err(fail("wrong export ID in native span"));
            }
            let dump = &e.args["dumps"];
            let Some(nodes) = dump["allocators"].as_object() else {
                continue;
            };
            if nodes.is_empty()
                || nodes
                    .keys()
                    .all(|k| k == "global" || k.starts_with("global/"))
            {
                continue;
            }
            if dump["level_of_detail"] != "detailed" {
                return Err(fail("wrong dump detail"));
            }
            if p.found.is_some() {
                return Err(fail("duplicate process-local block"));
            }
            let mut result = summarize(nodes)?;
            if self.idle {
                for path in [
                    "blink_gc/main/heap",
                    "partition_alloc/partitions/array_buffer",
                    "partition_alloc/partitions/buffer",
                    "malloc/partitions/allocator",
                    "malloc/partitions/allocator/thread_cache",
                    "v8/main/heap",
                    "v8/workers/heap",
                    "gpu/shared_images",
                ] {
                    if let Some(node) = nodes.get(path) {
                        result["selected_children_and_ancestors"][path] = json!({"guid":node["guid"],"raw_attributes":node["attrs"],"byte_values":bytes(&node["attrs"])?});
                    }
                }
            }
            result["timestamp"] = json!(e.ts);
            result["ownership_edge_count"] =
                json!(dump["allocators_graph"].as_array().map_or(0, Vec::len));
            p.found = Some(result);
        }
        Ok(())
    }
}
struct EventsSeed<'a, 'b>(&'a mut Stream<'b>);
impl<'de> DeserializeSeed<'de> for EventsSeed<'_, '_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de> de::Visitor<'de> for EventsSeed<'_, '_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("trace event array")
    }
    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> std::result::Result<(), A::Error> {
        while let Some(e) = seq.next_element::<Event>()? {
            self.0.event(e).map_err(de::Error::custom)?;
        }
        Ok(())
    }
}
struct EnvelopeSeed<'a, 'b>(&'a mut Stream<'b>);
impl<'de> DeserializeSeed<'de> for EnvelopeSeed<'_, '_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<(), D::Error> {
        d.deserialize_map(self)
    }
}
impl<'de> de::Visitor<'de> for EnvelopeSeed<'_, '_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("trace envelope")
    }
    fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> std::result::Result<(), A::Error> {
        let mut seen = false;
        while let Some(key) = map.next_key::<String>()? {
            if key == "traceEvents" {
                if seen {
                    return Err(de::Error::custom("duplicate traceEvents"));
                }
                map.next_value_seed(EventsSeed(self.0))?;
                seen = true;
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        if !seen {
            return Err(de::Error::custom("missing traceEvents"));
        }
        Ok(())
    }
}
fn plans(report: &Value, linked: &Value) -> Result<Vec<Plan>> {
    if report["completed"] != true
        || report["workload_mode"] != "full75"
        || report["trace_complete"]["dataLossOccurred"] != false
        || linked["allocator_provider_dumps"]["data_sufficient"] != true
        || report["artifact"] != linked["artifact"]
        || report["browser"] != linked["browser"]
        || report["trace_events"] != linked["trace_events_streamed"]
    {
        return Err(fail("unqualified prior diagnostic/replay"));
    }
    let idle = report["experiment"] == "MISER-EXP-035";
    let mut expected = vec![
        "diagnostic_blank",
        "diagnostic_offline_ready",
        "diagnostic_after_8",
        "diagnostic_after_9",
        "diagnostic_after_75",
        "diagnostic_archive_regular",
        "diagnostic_archive_playoff",
        "diagnostic_queries_settled",
        "diagnostic_engine_restarted",
    ];
    if idle {
        expected.push("diagnostic_restart_idle_40s");
    }
    let packages = array(&report["packages"])?;
    let queries = array(&report["warm_query_ms"])?;
    if report["allocator_dumps"] != true
        || packages.len() != 75
        || array(&report["imports"])?.len() != 2
        || report["imports"][0]["rows"] != 905
        || report["imports"][1]["rows"] != 332
        || queries.len() != 20
        || queries
            .iter()
            .any(|v| !v.as_f64().is_some_and(|n| n.is_finite() && n >= 0.))
    {
        return Err(fail("incomplete full workload"));
    }
    let mut package_ids = BTreeSet::new();
    for (i, p) in packages.iter().enumerate() {
        let id = p["id"]
            .as_str()
            .ok_or_else(|| fail("missing package identity"))?;
        if !package_ids.insert(id) || p["resident_windows"] != (i + 1).min(8) {
            return Err(fail("package identity/resident mismatch"));
        }
    }
    let links = array(&linked["allocator_provider_dumps"]["snapshots"])?;
    if links.len() != expected.len() {
        return Err(fail("expected9 linked checkpoints"));
    }
    let mut out = Vec::new();
    let mut phases = BTreeSet::new();
    for (index, l) in links.iter().enumerate() {
        let phase = l["phase"].as_str().ok_or_else(|| fail("missing phase"))?;
        if phase != expected[index] {
            return Err(fail("wrong phase order"));
        }
        if !phases.insert(phase) {
            return Err(fail("duplicate linked phase"));
        }
        let snapshots = array(&report["snapshots"])?;
        let matches = snapshots
            .iter()
            .filter(|s| s["phase"] == phase)
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(fail("ambiguous checkpoint"));
        }
        let snap = matches[0];
        if l["global_dump_success"] != true
            || snap["dump_response"]["success"] != true
            || snap["dump_response"]["dumpGuid"] != l["request_guid"]
            || snap["dump_request"]["deterministic"] != false
            || snap["dump_request"]["levelOfDetail"] != "detailed"
        {
            return Err(fail("dump request/replay mismatch"));
        }
        let start = unsigned(&l["native_span_start"])?;
        let end = unsigned(&l["native_span_end"])?;
        if start > end {
            return Err(fail("inverted native span"));
        }
        let types = array(&snap["process_types"])?;
        let gpu = types
            .iter()
            .filter(|p| p["type"] == "GPU")
            .collect::<Vec<_>>();
        if gpu.len() != 1 {
            return Err(fail("ambiguous GPU identity"));
        }
        let page = unsigned(&linked["page_pid"])?;
        if l["pid"] != page
            || !types
                .iter()
                .any(|p| p["id"] == page && p["type"] == "renderer")
        {
            return Err(fail("renderer identity mismatch"));
        }
        for (role, pid) in [
            ("application_renderer", page),
            ("gpu", unsigned(&gpu[0]["id"])?),
        ] {
            if pid == 0 || (role == "gpu" && pid == page) {
                return Err(fail("invalid role PID"));
            }
            out.push(Plan {
                phase: phase.into(),
                role: role.into(),
                pid,
                start,
                end,
                export: l["exported_id"]
                    .as_str()
                    .ok_or_else(|| fail("missing export identity"))?
                    .into(),
                found: None,
            });
        }
    }
    Ok(out)
}
fn analyze(dir: &Path, linked: &Value, with_draws: bool, with_renders: bool) -> Result<Value> {
    let report = read(&dir.join("report.json"))?;
    let mut plans = plans(&report, linked)?;
    let path = dir.join("trace.json");
    if fs::metadata(&path)?.len()
        > if report["experiment"] == "MISER-EXP-035" {
            192 << 20
        } else {
            128 << 20
        }
    {
        return Err(fail("trace exceeds bound"));
    }
    let mut stream = Stream {
        idle: report["experiment"] == "MISER-EXP-035",
        plans: &mut plans,
        events: 0,
        render_timeline: if with_renders {
            Some(viewport_layout::Timeline::new_render(unsigned(
                &linked["page_pid"],
            )?))
        } else {
            None
        },
        timeline: if with_draws {
            Some(viewport_layout::Timeline::new(unsigned(
                &linked["page_pid"],
            )?))
        } else {
            None
        },
    };
    let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(File::open(path)?));
    EnvelopeSeed(&mut stream).deserialize(&mut deserializer)?;
    deserializer.end()?;
    if report["trace_events"] != stream.events {
        return Err(fail("trace event count mismatch"));
    }
    let events = stream.events;
    let layout = stream
        .timeline
        .take()
        .map(|t| t.analyze(&report))
        .transpose()?;
    let render_layout = match (stream.render_timeline.take(), layout.as_ref()) {
        (Some(t), Some(d)) => Some(t.analyze_render(&report, d)?),
        (None, _) => None,
        _ => return Err(fail("render analysis requires nested draw validation")),
    };
    let records=plans.into_iter().map(|p|Ok(json!({"phase":p.phase,"role":p.role,"pid":p.pid,"exported_id":p.export,"native_span_start":p.start,"native_span_end":p.end,"inventory":p.found.ok_or_else(||fail("missing process-local role checkpoint"))?}))).collect::<Result<Vec<_>>>()?;
    let mut result = json!({"directory":dir,"artifact":report["artifact"],"events_streamed":events,"records":records});
    if let Some(layout) = layout {
        result["viewport_layout"] = layout;
    }
    if let Some(render) = render_layout {
        result["viewport_render"] = render;
    }
    Ok(result)
}
fn leads(runs: &[Value]) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for first in array(&runs[0]["records"])? {
        if !matches!(
            first["phase"].as_str(),
            Some("diagnostic_after_8" | "diagnostic_queries_settled")
        ) {
            continue;
        }
        let second = array(&runs[1]["records"])?
            .iter()
            .find(|v| v["phase"] == first["phase"] && v["role"] == first["role"])
            .ok_or_else(|| fail("unpaired role/phase"))?;
        let nodes = first["inventory"]["selected_children_and_ancestors"]
            .as_object()
            .ok_or_else(|| fail("missing nodes"))?;
        for (name, v) in nodes.iter().filter(|(name, _)| name.contains('/')) {
            let a = v["byte_values"]["effective_size"].as_u64();
            let b=second["inventory"]["selected_children_and_ancestors"][name]["byte_values"]["effective_size"].as_u64();
            if let (Some(a), Some(b)) = (a, b)
                && a >= 10 * 1048576
                && b >= 10 * 1048576
            {
                out.push(json!({"phase":first["phase"],"role":first["role"],"exact_child_path":name,"effective_bytes_run1":a,"effective_bytes_run2":b,"removable_or_application_owned":"not established"}));
            }
        }
    }
    Ok(out)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    let with_renders = args.last().is_some_and(|s| s == "--renders");
    let with_draws = with_renders || args.last().is_some_and(|s| s == "--draws");
    if with_draws {
        args.pop();
    }
    if args.len() != 3 {
        return Err(fail(
            "provide qualified replay JSON and two original run directories",
        ));
    }
    if fs::canonicalize(&args[1])? == fs::canonicalize(&args[2])? {
        return Err(fail("duplicate run directories"));
    }
    let replay = read(Path::new(&args[0]))?;
    if !matches!(
        replay["experiment"].as_str(),
        Some("MISER-EXP-016" | "MISER-EXP-035")
    ) || array(&replay["runs"])?.len() != 2
    {
        return Err(fail("expected strict full-workload replay"));
    }
    let runs = args[1..]
        .iter()
        .enumerate()
        .map(|(i, p)| analyze(Path::new(p), &replay["runs"][i], with_draws, with_renders))
        .collect::<Result<Vec<_>>>()?;
    if runs[0]["artifact"] != runs[1]["artifact"] {
        return Err(fail("artifact drift"));
    }
    let mut result = json!({"experiment":"MISER-EXP-028","scope":"Historical instrumented allocator inventory, no additive totals or normal acceptance","repeated_child_leads":leads(&runs)?,"runs":runs});
    if replay["experiment"] == "MISER-EXP-035" {
        if with_draws {
            return Err(fail("idle allocator run is not a viewport wrapper run"));
        }
        result["experiment"] = json!("MISER-EXP-035");
        result["scope"] = json!(
            "Instrumented allocator idle lifetime; fixed paths retained without ranking loss, no normal acceptance"
        );
    }
    if with_draws {
        result["experiment"] = json!("MISER-EXP-029");
        result["scope"] = json!(
            "Current retained-artifact instrumented viewport/layout linkage; no normal acceptance"
        );
        result["synchronous_draw_lead"] = json!(
            result["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["viewport_layout"]["synchronous_draw_lead"] == true)
        );
    }
    if with_renders {
        result["experiment"] = json!("MISER-EXP-030");
        result["scope"] = json!(
            "Instrumented outer render/native-layout linkage, excluding nested draw overlaps; no normal acceptance"
        );
        result["exclusive_outer_render_lead"] = json!(
            result["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["viewport_render"]["exclusive_outer_render_lead"] == true)
        );
    }
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_fixed_path_survives_a_crowded_provider_ranking() {
        let mut nodes = serde_json::Map::new();
        let node = |size: &str| json!({"guid":"a","attrs":{"size":{"type":"scalar","units":"bytes","value":size}}});
        nodes.insert("v8".into(), node("20000000"));
        for i in 0..20 {
            nodes.insert(format!("v8/main/item{i}"), node("1000000"));
        }
        nodes.insert("v8/workers/heap".into(), node("1"));
        let ordinary = summarize(&nodes).unwrap();
        assert!(
            ordinary["selected_children_and_ancestors"]
                .get("v8/workers/heap")
                .is_none()
        );
        let mut plans = [Plan {
            phase: "idle".into(),
            role: "application_renderer".into(),
            pid: 1,
            start: 10,
            end: 20,
            export: "0x0".into(),
            found: None,
        }];
        let mut stream = Stream {
            idle: true,
            plans: &mut plans,
            events: 0,
            timeline: None,
            render_timeline: None,
        };
        stream.event(serde_json::from_value(json!({"ph":"v","pid":1,"ts":15,"id":"0x0","args":{"dumps":{"level_of_detail":"detailed","allocators":nodes}}})).unwrap()).unwrap();
        assert_eq!(
            plans[0].found.as_ref().unwrap()["selected_children_and_ancestors"]["v8/workers/heap"]
                ["byte_values"]["size"],
            1
        );
    }
    #[test]
    fn byte_units_and_overflow_are_strict() {
        assert!(bytes(&Value::Null).unwrap().is_empty());
        assert_eq!(
            bytes(&json!({"size":{"units":"bytes","type":"scalar","value":"10"}})).unwrap()["size"],
            16
        );
        for a in [
            json!({"size":{"units":"objects","type":"scalar","value":"10"}}),
            json!({"size":{"units":"bytes","type":"scalar","value":"10000000000000000"}}),
            json!({"size":{"units":"bytes","type":"scalar","value":10}}),
        ] {
            assert!(bytes(&a).is_err());
        }
    }
    #[test]
    fn children_keep_ancestors_and_global_scopes_separate() {
        let n = |b: &str| json!({"guid":"a","attrs":{"effective_size":{"type":"scalar","units":"bytes","value":b}}});
        let nodes = json!({"gpu":n("3000000"),"gpu/textures":n("2000000"),"gpu/textures/cache":n("1000000"),"global/resource":n("f000000")});
        let s = summarize(nodes.as_object().unwrap()).unwrap();
        assert_eq!(s["global_namespace_nodes_excluded_from_ranking"], 1);
        assert_eq!(
            s["roots"]["gpu"]["byte_values"]["effective_size"],
            0x3000000
        );
        assert!(s["selected_children_and_ancestors"]["gpu/textures/cache"].is_object());
        assert!(
            s["selected_children_and_ancestors"]
                .get("global/resource")
                .is_none()
        );
    }
    #[test]
    fn duplicate_export_blocks_and_wrong_detail_reject() {
        let mut p = [Plan {
            phase: "phase".into(),
            role: "gpu".into(),
            pid: 1,
            start: 10,
            end: 20,
            export: "0x0".into(),
            found: None,
        }];
        let mut s = Stream {
            idle: false,
            plans: &mut p,
            events: 0,
            timeline: None,
            render_timeline: None,
        };
        let e = |id: &str, detail: &str| {
            serde_json::from_value(json!({"ph":"v","pid":1,"ts":15,"id":id,"args":{"dumps":{"level_of_detail":detail,"allocators":{"gpu":{"attrs":{}}}}}})).unwrap()
        };
        assert!(s.event(e("0x1", "detailed")).is_err());
        assert!(s.event(e("0x0", "light")).is_err());
        s.event(e("0x0", "detailed")).unwrap();
        assert!(s.event(e("0x0", "detailed")).is_err());
    }
    #[test]
    fn trace_envelope_cannot_hide_missing_or_duplicate_events() {
        for input in [r#"{}"#, r#"{"traceEvents":[],"traceEvents":[]}"#] {
            let mut plans = [];
            let mut stream = Stream {
                idle: false,
                plans: &mut plans,
                events: 0,
                timeline: None,
                render_timeline: None,
            };
            let mut d = serde_json::Deserializer::from_str(input);
            assert!(EnvelopeSeed(&mut stream).deserialize(&mut d).is_err());
        }
    }
}
