//! Independent provider/metric observations; no additive retained-byte estimate.
use serde_json::{Value, json};
use std::{error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PATHS: [&str; 10] = [
    "blink_gc/main/heap",
    "blink_objects",
    "partition_alloc/partitions/array_buffer",
    "partition_alloc/partitions/buffer",
    "malloc/partitions/allocator",
    "malloc/partitions/allocator/thread_cache",
    "v8/main/heap",
    "v8/workers/heap",
    "cc",
    "gpu/shared_images",
];
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn read(path: &Path) -> Result<Value> {
    if fs::metadata(path)?.len() > 32 << 20 {
        return Err(fail("metadata exceeds32MiB"));
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn number(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned value"))
}
fn optional(v: &Value) -> Result<Option<u64>> {
    if v.is_null() {
        Ok(None)
    } else {
        Ok(Some(number(v)?))
    }
}
fn metric(node: &Value, name: &str) -> Result<Option<u64>> {
    let decoded = optional(&node["byte_values"][name])?;
    let raw = &node["raw_attributes"][name];
    if raw.is_null() {
        if decoded.is_some() {
            return Err(fail("decoded bytes lack raw attribute"));
        }
        return Ok(None);
    }
    if raw["units"] != "bytes" || raw["type"] != "scalar" {
        return Err(fail("family metric is not scalar bytes"));
    }
    let text = raw["value"]
        .as_str()
        .ok_or_else(|| fail("raw byte metric lacks hex text"))?;
    let parsed = u64::from_str_radix(text.strip_prefix("0x").unwrap_or(text), 16)?;
    if decoded != Some(parsed) {
        return Err(fail("decoded/raw family bytes disagree"));
    }
    Ok(decoded)
}
fn idle_protocol(report: &Value) -> Result<()> {
    let idle = &report["allocator_idle"];
    let clock = |key: &str| -> Result<u128> {
        Ok(idle[key]
            .as_str()
            .ok_or_else(|| fail("missing idle clock"))?
            .parse()?)
    };
    let elapsed = clock("finished_monotonic_ns")?
        .checked_sub(clock("started_monotonic_ns")?)
        .ok_or_else(|| fail("backwards idle clock"))?;
    if !(40_000_000_000..=45_000_000_000).contains(&elapsed)
        || idle["requested_ms"] != 40000
        || idle["diagnostic"] != true
        || idle["acceptance_eligible"] != false
        || idle["root_alive_before"] != true
        || idle["root_alive_after"] != true
    {
        return Err(fail("idle protocol mismatch"));
    }
    Ok(())
}
fn comparison(a: Option<u64>, b: Option<u64>, same: bool) -> Result<Value> {
    let delta = if same {
        a.zip(b).map(|(a, b)| i128::from(b) - i128::from(a))
    } else {
        None
    };
    let qualifies = same
        && a.zip(b)
            .is_some_and(|(a, b)| a.saturating_sub(b) >= 10 * 1048576);
    let delta = serde_json::to_value(delta)?;
    Ok(
        json!({"before_bytes":a,"after_bytes":b,"delta_bytes":delta,"same_process":same,"qualifies_10_mib_decline":qualifies}),
    )
}
fn record<'a>(records: &'a [Value], role: &str, phase: &str) -> Result<&'a Value> {
    let matches = records
        .iter()
        .filter(|r| r["role"] == role && r["phase"] == phase)
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(fail("missing/duplicate role checkpoint"));
    }
    Ok(matches[0])
}
fn node<'a>(record: &'a Value, path: &str) -> &'a Value {
    if path.contains('/') {
        &record["inventory"]["selected_children_and_ancestors"][path]
    } else {
        &record["inventory"]["roots"][path]
    }
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err(fail("provide children JSON,strict JSON,capture root"));
    }
    let children = read(Path::new(&args[0]))?;
    let strict = read(Path::new(&args[1]))?;
    let root = Path::new(&args[2]);
    let provenance = read(&root.join("provenance.json"))?;
    if children["experiment"] != "MISER-EXP-035"
        || strict["experiment"] != "MISER-EXP-035"
        || provenance["experiment"] != "MISER-EXP-035"
        || provenance["completed"] != true
        || array(&children["runs"])?.len() != 2
        || array(&strict["runs"])?.len() != 2
        || array(&provenance["runs"])?.len() != 2
    {
        return Err(fail("unqualified idle study"));
    }
    let mut results = Vec::new();
    for index in 0..2 {
        let name = format!("run{}", index + 1);
        let report = read(&root.join(&name).join("report.json"))?;
        idle_protocol(&report)?;
        let r = &children["runs"][index];
        let linked = &strict["runs"][index];
        let records = array(&r["records"])?;
        if provenance["runs"][index]["directory"] != name
            || provenance["runs"][index]["exit_code"] != 0
            || report["completed"] != true
            || report["experiment"] != "MISER-EXP-035"
            || report["diagnostic"] != true
            || report["acceptance_eligible"] != false
            || report["allocator_idle"]["requested_ms"] != 40000
            || report["artifact"] != r["artifact"]
            || report["artifact"] != linked["artifact"]
            || report["trace_events"] != r["events_streamed"]
            || report["trace_events"] != linked["trace_events_streamed"]
            || records.len() != 20
            || linked["allocator_provider_dumps"]["data_sufficient"] != true
            || array(&linked["allocator_provider_dumps"]["snapshots"])?.len() != 10
        {
            return Err(fail("incomplete/changed allocator study"));
        }
        let mut families = Vec::new();
        for role in ["application_renderer", "gpu"] {
            let before = record(records, role, "diagnostic_engine_restarted")?;
            let after = record(records, role, "diagnostic_restart_idle_40s")?;
            for endpoint in [before, after] {
                let links = array(&linked["allocator_provider_dumps"]["snapshots"])?;
                let matches = links
                    .iter()
                    .filter(|l| l["phase"] == endpoint["phase"])
                    .collect::<Vec<_>>();
                if matches.len() != 1 {
                    return Err(fail("native endpoint link missing/duplicate"));
                }
                let l = matches[0];
                if l["exported_id"] != endpoint["exported_id"]
                    || l["native_span_start"] != endpoint["native_span_start"]
                    || l["native_span_end"] != endpoint["native_span_end"]
                    || number(&endpoint["native_span_start"])?
                        > number(&endpoint["native_span_end"])?
                {
                    return Err(fail("endpoint native linkage drift"));
                }
                if endpoint["phase"] == "diagnostic_restart_idle_40s"
                    && !(40_000_000..=50_000_000).contains(&number(&l["idle_native_wait_us"])?)
                {
                    return Err(fail("native idle interval missing/short"));
                }
                let snapshots = array(&report["snapshots"])?;
                let matches = snapshots
                    .iter()
                    .filter(|s| s["phase"] == endpoint["phase"])
                    .collect::<Vec<_>>();
                if matches.len() != 1 {
                    return Err(fail("endpoint report snapshot missing/duplicate"));
                }
                let expected = if role == "application_renderer" {
                    number(&linked["page_pid"])?
                } else {
                    let gpus = array(&matches[0]["process_types"])?
                        .iter()
                        .filter(|p| p["type"] == "GPU")
                        .collect::<Vec<_>>();
                    if gpus.len() != 1 {
                        return Err(fail("GPU ambiguity"));
                    }
                    number(&gpus[0]["id"])?
                };
                if endpoint["pid"] != expected {
                    return Err(fail("endpoint process mismatch"));
                }
            }
            let same = before["pid"] == after["pid"];
            for path in PATHS {
                let a = node(before, path);
                let b = node(after, path);
                for metric in [
                    "size",
                    "effective_size",
                    "committed_size",
                    "allocated_objects_size",
                ] {
                    let mut row =
                        comparison(self::metric(a, metric)?, self::metric(b, metric)?, same)?;
                    row["role"] = json!(role);
                    row["exact_path"] = json!(path);
                    row["metric"] = json!(metric);
                    row["before_node_present"] = json!(!a.is_null());
                    row["after_node_present"] = json!(!b.is_null());
                    row["before_pid"] = before["pid"].clone();
                    row["after_pid"] = after["pid"].clone();
                    families.push(row);
                }
            }
        }
        results.push(json!({"directory":name,"families":families}));
    }
    let mut repeated = Vec::new();
    for first in array(&results[0]["families"])? {
        if first["qualifies_10_mib_decline"] != true {
            continue;
        }
        let matches = array(&results[1]["families"])?
            .iter()
            .filter(|r| {
                r["role"] == first["role"]
                    && r["exact_path"] == first["exact_path"]
                    && r["metric"] == first["metric"]
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(fail("family matrix mismatch"));
        }
        if matches[0]["qualifies_10_mib_decline"] == true {
            repeated.push(json!({"role":first["role"],"exact_path":first["exact_path"],"metric":first["metric"],"run1_delta_bytes":first["delta_bytes"],"run2_delta_bytes":matches[0]["delta_bytes"]}));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-035","diagnostic":true,"acceptance_eligible":false,"repeated_family_leads":repeated,"runs":results,"scope":"Independent overlapping provider metrics, not summed or mapped to saved OS bytes. Dumps alter lifetime; not normal resource acceptance."})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decoded_inventory_cannot_disagree_with_raw_bytes_or_invent_a_zero() {
        let mut n = json!({"byte_values":{"size":16},"raw_attributes":{"size":{"type":"scalar","units":"bytes","value":"10"}}});
        assert_eq!(metric(&n, "size").unwrap(), Some(16));
        n["byte_values"]["size"] = json!(0);
        assert!(metric(&n, "size").is_err());
        assert_eq!(metric(&Value::Null, "size").unwrap(), None);
    }
    #[test]
    fn missing_is_not_zero_and_new_pid_is_not_reclamation() {
        assert_eq!(
            comparison(Some(20 * 1048576), None, true).unwrap()["delta_bytes"],
            Value::Null
        );
        assert_eq!(
            comparison(Some(20 * 1048576), Some(0), true).unwrap()["qualifies_10_mib_decline"],
            true
        );
        assert_eq!(
            comparison(Some(20 * 1048576), Some(0), false).unwrap()["delta_bytes"],
            Value::Null
        );
        assert_eq!(
            comparison(Some(0), Some(20 * 1048576), true).unwrap()["qualifies_10_mib_decline"],
            false
        );
    }
    #[test]
    fn family_attributes_reject_wrong_types_without_narrowing() {
        assert!(comparison(Some(u64::MAX), Some(0), true).is_err());
        assert!(optional(&json!(-1)).is_err());
        assert!(optional(&json!(1.5)).is_err());
        assert_eq!(optional(&json!(u64::MAX)).unwrap(), Some(u64::MAX));
    }
}
