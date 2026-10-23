//! Keep request GUIDs and exported IDs distinct; never sum overlapping roots.
use super::{DumpRequest, DumpResponse, Event, Report, Result, fail, read};
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, PartialEq, Eq)]
struct RequestGuid(String);
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct ExportId(String);
struct Marker {
    pid: u32,
    key: String,
    phase: String,
    ts: u64,
    guid: Option<RequestGuid>,
    explicit_detailed: bool,
}
#[derive(Serialize)]
struct Root {
    guid: Value,
    raw_attributes: Value,
    byte_values: BTreeMap<String, u64>,
}
#[derive(Serialize)]
struct Record {
    pid: u32,
    timestamp: u64,
    exported_id: ExportId,
    level: String,
    allocator_nodes: usize,
    ownership_edges: usize,
    process_totals: Value,
    top_level_roots: BTreeMap<String, Root>,
    v8_domains: BTreeMap<String, Root>,
    compositor_nodes: BTreeMap<String, Root>,
    global_only: bool,
}
#[derive(Default)]
struct Memory {
    events: usize,
    markers: Vec<Marker>,
    records: Vec<Record>,
    clocks: BTreeMap<String, u64>,
}
#[derive(Deserialize)]
struct Envelope {
    #[serde(rename = "traceEvents", deserialize_with = "stream_memory")]
    memory: Memory,
}

fn byte_attribute(value: &Value) -> Result<Option<u64>> {
    if value["type"] != "scalar" || value["units"] != "bytes" {
        return Ok(None);
    }
    let text = value["value"]
        .as_str()
        .ok_or_else(|| fail("expected hexadecimal byte scalar"))?;
    Ok(Some(u64::from_str_radix(
        text.strip_prefix("0x").unwrap_or(text),
        16,
    )?))
}
fn root(node: &Value) -> Result<Root> {
    let mut byte_values = BTreeMap::new();
    if let Some(attrs) = node["attrs"].as_object() {
        for (name, attribute) in attrs {
            if let Some(bytes) = byte_attribute(attribute)? {
                byte_values.insert(name.clone(), bytes);
            }
        }
    }
    Ok(Root {
        guid: node["guid"].clone(),
        raw_attributes: node["attrs"].clone(),
        byte_values,
    })
}
fn stream_memory<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Memory, D::Error> {
    struct Events;
    impl<'de> de::Visitor<'de> for Events {
        type Value = Memory;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("memory trace event array")
        }
        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Memory, A::Error> {
            let mut memory = Memory::default();
            while let Some(event) = seq.next_element::<Event>()? {
                memory.events += 1;
                if event.name == "clock_sync" {
                    if let Some(phase) = event.args["sync_id"]
                        .as_str()
                        .filter(|name| name.starts_with("diagnostic_"))
                        && memory.clocks.insert(phase.into(), event.ts).is_some()
                    {
                        return Err(de::Error::custom("duplicate diagnostic clock marker"));
                    }
                } else if event.name == "GlobalMemoryDump" && (event.ph == "b" || event.ph == "e") {
                    if event.id2.is_null() {
                        return Err(de::Error::custom("missing async dump identity"));
                    }
                    memory.markers.push(Marker {
                        pid: event.pid,
                        key: serde_json::to_string(&event.id2).map_err(de::Error::custom)?,
                        phase: event.ph,
                        ts: event.ts,
                        guid: event.args["dump_guid"]
                            .as_str()
                            .map(|text| RequestGuid(text.into())),
                        explicit_detailed: event.args["dump_type"] == "explicitly_triggered"
                            && event.args["level_of_detail"] == "detailed"
                            && event.args["success"] == true,
                    });
                } else if event.ph == "v" && event.args.get("dumps").is_some() {
                    let dump = &event.args["dumps"];
                    let id = event
                        .id
                        .as_str()
                        .ok_or_else(|| de::Error::custom("missing exported dump ID"))?;
                    let allocators = dump["allocators"].as_object();
                    let mut roots = BTreeMap::new();
                    let mut domains = BTreeMap::new();
                    let mut compositor = BTreeMap::new();
                    if let Some(nodes) = allocators {
                        for (name, node) in nodes {
                            if name.starts_with("cc/") {
                                compositor
                                    .insert(name.clone(), root(node).map_err(de::Error::custom)?);
                            }
                            if !name.contains('/') {
                                roots.insert(name.clone(), root(node).map_err(de::Error::custom)?);
                            } else if name.starts_with("v8/")
                                && name.bytes().filter(|c| *c == b'/').count() == 1
                            {
                                domains
                                    .insert(name.clone(), root(node).map_err(de::Error::custom)?);
                            }
                        }
                    }
                    memory.records.push(Record {
                        pid: event.pid,
                        timestamp: event.ts,
                        exported_id: ExportId(id.into()),
                        level: dump["level_of_detail"].as_str().unwrap_or("").into(),
                        allocator_nodes: allocators.map_or(0, |nodes| nodes.len()),
                        ownership_edges: dump["allocators_graph"].as_array().map_or(0, Vec::len),
                        process_totals: dump["process_totals"].clone(),
                        top_level_roots: roots,
                        v8_domains: domains,
                        compositor_nodes: compositor,
                        global_only: allocators.is_some_and(|nodes| {
                            !nodes.is_empty()
                                && nodes
                                    .keys()
                                    .all(|name| name == "global" || name.starts_with("global/"))
                        }),
                    });
                }
            }
            Ok(memory)
        }
    }
    deserializer.deserialize_seq(Events)
}
fn span(memory: &Memory, guid: &RequestGuid) -> Result<(u64, u64)> {
    let starts: Vec<_> = memory
        .markers
        .iter()
        .filter(|m| m.phase == "b" && m.guid.as_ref() == Some(guid) && m.explicit_detailed)
        .collect();
    if starts.len() != 1 {
        return Err(fail("missing/ambiguous original request GUID marker"));
    }
    let start = starts[0];
    let ends: Vec<_> = memory
        .markers
        .iter()
        .filter(|m| m.phase == "e" && m.pid == start.pid && m.key == start.key && m.ts >= start.ts)
        .collect();
    if ends.len() != 1 {
        return Err(fail("missing/ambiguous async dump completion"));
    }
    Ok((start.ts, ends[0].ts))
}
fn select<'a>(
    memory: &'a Memory,
    guid: &RequestGuid,
    pid: u32,
) -> Result<(&'a Record, &'a Record)> {
    let (start, end) = span(memory, guid)?;
    let records: Vec<_> = memory
        .records
        .iter()
        .filter(|r| r.pid == pid && r.timestamp >= start && r.timestamp <= end)
        .collect();
    let ids: BTreeSet<_> = records.iter().map(|r| &r.exported_id).collect();
    if ids.len() != 1 {
        return Err(fail("ambiguous exported dump within native request span"));
    }
    let roots: Vec<_> = records
        .iter()
        .copied()
        .filter(|r| r.allocator_nodes > 0 && !r.global_only)
        .collect();
    let totals: Vec<_> = records
        .iter()
        .copied()
        .filter(|r| !r.process_totals.is_null())
        .collect();
    if roots.len() != 1 || totals.len() != 1 || roots[0].level != "detailed" {
        return Err(fail("missing/split app allocator snapshot"));
    }
    Ok((roots[0], totals[0]))
}
fn available(
    request: &DumpRequest,
    response: &DumpResponse,
    allow_incomplete: bool,
) -> Result<bool> {
    if request.deterministic || request.level != "detailed" {
        return Err(fail("unsupported/forced-GC dump"));
    }
    if !response.success && !allow_incomplete {
        return Err(fail("failed dump; strict validation rejected"));
    }
    Ok(response.success)
}
pub(super) fn analyze(dir: &Path, pid: u32, allow_incomplete: bool) -> Result<Value> {
    let report: Report = read(&dir.join("report.json"), 16 << 20)?;
    if !report.allocator_dumps {
        return Err(fail("allocator capture flag missing"));
    }
    let idle = super::idle_mode(&report)?;
    let memory: Envelope = read(
        &dir.join("trace.json"),
        if idle { 192 << 20 } else { 128 << 20 },
    )?;
    if memory.memory.events != report.trace_events {
        return Err(fail("trace event count mismatch"));
    }
    if allow_incomplete && report.workload_mode != "full75" {
        return Err(fail("incomplete analysis only available for full workload"));
    }
    let mut result = Vec::new();
    let mut all_successful = true;
    for (index, snapshot) in report.snapshots.iter().enumerate() {
        let Some(request) = &snapshot.dump_request else {
            continue;
        };
        let response = snapshot
            .dump_response
            .as_ref()
            .ok_or_else(|| fail("dump response missing"))?;
        if !available(request, response, allow_incomplete)? {
            all_successful = false;
            result.push(json!({"phase":snapshot.phase,"request_guid":response.guid,"global_dump_success":false,"provider_values_unavailable":true}));
            continue;
        }
        let guid = RequestGuid(response.guid.clone());
        let (start, end) = span(&memory.memory, &guid)?;
        let phase_start = memory
            .memory
            .clocks
            .get(&snapshot.phase)
            .ok_or_else(|| fail("phase clock missing"))?;
        let next = report
            .snapshots
            .get(index + 1)
            .and_then(|s| memory.memory.clocks.get(&s.phase));
        if start < *phase_start || next.is_some_and(|next| end > *next) {
            return Err(fail("dump crosses diagnostic phase boundary"));
        }
        let idle_wait = if idle && snapshot.phase == "diagnostic_restart_idle_40s" {
            Some(idle_native_wait(start, *phase_start)?)
        } else {
            None
        };
        let (record, totals) = select(&memory.memory, &guid, pid)?;
        for name in ["malloc", "partition_alloc", "v8"] {
            if !record
                .top_level_roots
                .get(name)
                .is_some_and(|root| root.byte_values.contains_key("effective_size"))
            {
                return Err(fail("required provider byte metric missing"));
            }
        }
        result.push(json!({"phase":snapshot.phase,"request_guid":response.guid,"exported_id":record.exported_id,"native_span_start":start,"native_span_end":end,"allocator_event_timestamp":record.timestamp,"pid":pid,"allocator_nodes":record.allocator_nodes,"ownership_edges":record.ownership_edges,"process_totals":totals.process_totals,"top_level_roots":record.top_level_roots,"v8_domains":record.v8_domains}));
        if let Some(wait) = idle_wait {
            result.last_mut().expect("inserted dump")["idle_native_wait_us"] = json!(wait);
        }
    }
    if report.workload_mode == "full75" {
        for (snapshot, output) in report
            .snapshots
            .iter()
            .filter(|s| s.dump_request.is_some())
            .zip(&mut result)
        {
            let response = snapshot
                .dump_response
                .as_ref()
                .ok_or_else(|| fail("missing response"))?;
            if !response.success {
                continue;
            }
            output["global_dump_success"] = json!(true);
            let (record, _) = select(&memory.memory, &RequestGuid(response.guid.clone()), pid)?;
            output["compositor_nodes"] = serde_json::to_value(&record.compositor_nodes)?;
            let (start, end) = span(&memory.memory, &RequestGuid(response.guid.clone()))?;
            output["supplemental_global_records"] = json!(memory.memory.records.iter()
                .filter(|r| r.pid == pid && r.global_only && r.timestamp >= start && r.timestamp <= end)
                .map(|r| json!({"scope":"global namespace; separate from process-local roots", "exported_id":r.exported_id,"allocator_nodes":r.allocator_nodes,"ownership_edges":r.ownership_edges,"roots":r.top_level_roots}))
                .collect::<Vec<_>>());
        }
    }
    let expected = if report.workload_mode == "full75" {
        9 + usize::from(idle)
    } else {
        5
    };
    if result.len() != expected {
        return Err(fail("wrong number of linked allocator snapshots"));
    }
    Ok(
        json!({"scope":"Raw provider attributes and byte-decoded scalars. Roots/children/ownership-adjusted values are not summed or equated with OS private bytes.","data_sufficient":all_successful,"snapshots":result}),
    )
}
fn idle_native_wait(start: u64, phase_start: u64) -> Result<u64> {
    start
        .checked_sub(phase_start)
        .filter(|us| (40_000_000..=50_000_000).contains(us))
        .ok_or_else(|| fail("native idle interval not40-50s"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_idle_clock_must_independently_cover_forty_seconds() {
        assert!(idle_native_wait(100, 200).is_err());
        assert!(idle_native_wait(40_000_099, 100).is_err());
        assert_eq!(idle_native_wait(40_000_100, 100).unwrap(), 40_000_000);
        assert!(idle_native_wait(50_000_101, 100).is_err());
    }
    #[test]
    fn failed_dumps_require_explicit_partial_mode_and_gc_stays_rejected() {
        let mut request = DumpRequest {
            deterministic: false,
            level: "detailed".into(),
        };
        let mut response = DumpResponse {
            success: false,
            guid: "0x1".into(),
        };
        assert!(available(&request, &response, false).is_err());
        assert!(!available(&request, &response, true).expect("unavailable"));
        request.deterministic = true;
        assert!(available(&request, &response, true).is_err());
        request.deterministic = false;
        response.success = true;
        assert!(available(&request, &response, false).expect("available"));
    }
    #[test]
    fn byte_scalars_are_hexadecimal_and_object_units_are_not_bytes() {
        assert_eq!(
            byte_attribute(&json!({"type":"scalar","units":"bytes","value":"10"})).expect("scalar"),
            Some(16)
        );
        assert_eq!(
            byte_attribute(&json!({"type":"scalar","units":"objects","value":"10"})).expect("unit"),
            None
        );
        assert!(byte_attribute(&json!({"type":"scalar","units":"bytes","value":"bad!"})).is_err());
    }
    fn fixture(second_id: bool) -> Memory {
        let mut records = vec![
            Record {
                pid: 9,
                timestamp: 15,
                exported_id: ExportId("0x0".into()),
                level: "detailed".into(),
                allocator_nodes: 1,
                ownership_edges: 0,
                process_totals: Value::Null,
                top_level_roots: BTreeMap::new(),
                v8_domains: BTreeMap::new(),
                compositor_nodes: BTreeMap::new(),
                global_only: false,
            },
            Record {
                pid: 9,
                timestamp: 15,
                exported_id: ExportId("0x0".into()),
                level: "detailed".into(),
                allocator_nodes: 0,
                ownership_edges: 0,
                process_totals: json!({}),
                top_level_roots: BTreeMap::new(),
                v8_domains: BTreeMap::new(),
                compositor_nodes: BTreeMap::new(),
                global_only: false,
            },
        ];
        if second_id {
            records.push(Record {
                pid: 9,
                timestamp: 16,
                exported_id: ExportId("0x1".into()),
                level: "detailed".into(),
                allocator_nodes: 0,
                ownership_edges: 0,
                process_totals: Value::Null,
                top_level_roots: BTreeMap::new(),
                v8_domains: BTreeMap::new(),
                compositor_nodes: BTreeMap::new(),
                global_only: false,
            });
        }
        Memory {
            markers: vec![
                Marker {
                    pid: 1,
                    key: "k".into(),
                    phase: "b".into(),
                    ts: 10,
                    guid: Some(RequestGuid("0x3".into())),
                    explicit_detailed: true,
                },
                Marker {
                    pid: 1,
                    key: "k".into(),
                    phase: "e".into(),
                    ts: 20,
                    guid: None,
                    explicit_detailed: false,
                },
            ],
            records,
            ..Memory::default()
        }
    }
    #[test]
    fn original_and_exported_ids_link_through_native_span() {
        let memory = fixture(false);
        let (record, _) = select(&memory, &RequestGuid("0x3".into()), 9).expect("mapping");
        assert_eq!(record.exported_id.0, "0x0");
    }
    #[test]
    fn separate_global_namespace_does_not_hide_duplicate_process_snapshots() {
        let mut memory = fixture(false);
        memory.records.push(Record {
            pid: 9,
            timestamp: 15,
            exported_id: ExportId("0x0".into()),
            level: "detailed".into(),
            allocator_nodes: 2,
            ownership_edges: 1,
            process_totals: Value::Null,
            top_level_roots: BTreeMap::new(),
            v8_domains: BTreeMap::new(),
            compositor_nodes: BTreeMap::new(),
            global_only: true,
        });
        assert!(select(&memory, &RequestGuid("0x3".into()), 9).is_ok());
        memory.records.last_mut().expect("global").global_only = false;
        assert!(select(&memory, &RequestGuid("0x3".into()), 9).is_err());
    }
    #[test]
    fn ambiguous_exported_ids_are_rejected() {
        assert!(select(&fixture(true), &RequestGuid("0x3".into()), 9).is_err());
    }
}
