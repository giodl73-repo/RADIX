//! EXP036 late-bundle qualification; all process bytes remain included.
use super::{Result, Value, array, clock, fail, json, n, read};
use std::{fs, path::Path};

fn gap(a: u128, b: u128, max: u128) -> Result<()> {
    if b.checked_sub(a).is_none_or(|v| v > max) {
        return Err(fail("observer ordering/gap mismatch"));
    }
    Ok(())
}
fn native(events: &[Value], key: &str) -> Result<u64> {
    let matches = events
        .iter()
        .filter(|e| e["name"] == "clock_sync" && e["args"]["sync_id"] == key)
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(fail("missing/duplicate observer native marker"));
    }
    n(&matches[0]["ts"])
}
fn trace(value: &Value, root: u64, count: u64) -> Result<Value> {
    let events = array(&value["traceEvents"])?;
    if events.len() as u64 != count {
        return Err(fail("observer trace count mismatch"));
    }
    for event in events.iter().filter(|e| e["name"] == "clock_sync") {
        if event["pid"] != root {
            return Err(fail("observer clock from wrong process"));
        }
    }
    let times = [
        native(events, "observer_before_dump")?,
        native(events, "observer_idle_start")?,
        native(events, "observer_idle_end")?,
        native(events, "observer_after_dump")?,
    ];
    if times.windows(2).any(|t| t[1] <= t[0])
        || !(40_000_000..=50_000_000).contains(&(times[2] - times[1]))
    {
        return Err(fail("native observer idle window invalid"));
    }
    let dumps = events
        .iter()
        .filter(|e| {
            e["ph"] == "v" && e["pid"] == root && e["args"]["dumps"]["process_totals"].is_object()
        })
        .collect::<Vec<_>>();
    if dumps.len() != 2 {
        return Err(fail("expected two root dump records"));
    }
    let mut ids = Vec::new();
    for (start, end) in [(times[0], times[1]), (times[2], times[3])] {
        let linked = dumps
            .iter()
            .filter(|e| e["ts"].as_u64().is_some_and(|t| t >= start && t <= end))
            .collect::<Vec<_>>();
        if linked.len() != 1
            || linked[0]["args"]["dumps"]["level_of_detail"] != "detailed"
            || !linked[0]["args"]["dumps"]["process_totals"].is_object()
        {
            return Err(fail("root detailed dump not bracketing idle"));
        }
        ids.push(
            linked[0]["id"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| fail("missing exported dump id"))?
                .to_owned(),
        );
    }
    if ids[0] == ids[1] {
        return Err(fail("duplicate exported dump id"));
    }
    Ok(json!({"native_markers_us":times,"exported_root_dump_ids":ids}))
}
pub(super) fn validate(dir: &Path, r: &Value, tail: &Value, index: usize) -> Result<Value> {
    let expected = ["A", "B", "B", "A"][index];
    let observer = read(&dir.join("observer-report.json"))?;
    if observer != r["observer_idle"]
        || observer["experiment"] != "MISER-EXP-036"
        || observer["condition"] != expected
        || observer["completed"] != true
        || observer["diagnostic"] != true
        || observer["acceptance_eligible"] != false
        || observer["trace_overflow"] != false
        || ["error", "trace_error", "detach_error"]
            .iter()
            .any(|key| !observer[key].is_null())
    {
        return Err(fail("observer report mismatch"));
    }
    let prefix_end = clock(&r["normal_boundary"]["monotonic_ns"])?;
    let started = clock(&observer["started_monotonic_ns"])?;
    let ended = clock(&observer["finished_monotonic_ns"])?;
    let tail_start = clock(&tail["started_monotonic_ns"])?;
    let tail_end = clock(&tail["finished_monotonic_ns"])?;
    gap(prefix_end, started, 5_000_000_000)?;
    gap(started, tail_start, 5_000_000_000)?;
    gap(prefix_end, tail_start, 5_000_000_000)?;
    gap(tail_end, ended, 25_000_000_000)?;
    gap(
        ended,
        clock(&r["post_binding"]["started_monotonic_ns"])?,
        1_000_000_000,
    )?;
    let requests = array(&observer["requests"])?;
    let qualified = if expected == "A" {
        if !requests.is_empty()
            || observer["events"] != 0
            || !observer["trace_complete"].is_null()
            || dir.join("observer-trace.json").exists()
        {
            return Err(fail("control contains observer trace/actions"));
        }
        Value::Null
    } else {
        if requests.len() != 2 || observer["trace_complete"]["dataLossOccurred"] != false {
            return Err(fail("observer dumps/trace incomplete"));
        }
        if requests[0]["response"]["dumpGuid"] == requests[1]["response"]["dumpGuid"] {
            return Err(fail("duplicate requested dump guid"));
        }
        for (i, request) in requests.iter().enumerate() {
            if request["phase"] != ["before", "after"][i]
                || request["deterministic"] != false
                || request["levelOfDetail"] != "detailed"
                || request["response"]["success"] != true
                || request["response"]["dumpGuid"]
                    .as_str()
                    .is_none_or(str::is_empty)
            {
                return Err(fail("observer dump request mismatch"));
            }
            let begin = clock(&request["started_monotonic_ns"])?;
            let end = clock(&request["finished_monotonic_ns"])?;
            gap(begin, end, 20_000_000_000)?;
            let (a, b) = if i == 0 {
                (started, tail_start)
            } else {
                (tail_end, ended)
            };
            if begin < a || end > b {
                return Err(fail("observer request crosses idle boundary"));
            }
        }
        let path = dir.join("observer-trace.json");
        if fs::metadata(&path)?.len() > 64 << 20 {
            return Err(fail("observer trace exceeds64MiB"));
        }
        trace(
            &serde_json::from_slice(&fs::read(path)?)?,
            n(&r["root_process_id"])?,
            n(&observer["events"])?,
        )?
    };
    Ok(
        json!({"condition":expected,"prefix_to_tail_ms":(tail_start-prefix_end)/1_000_000,"native_qualification":qualified}),
    )
}
fn paired(a: i64, b: i64) -> Result<i64> {
    b.checked_sub(a)
        .ok_or_else(|| fail("paired delta overflow"))
}
pub(super) fn compare(rows: &[Value]) -> Result<Value> {
    if rows.len() != 4 {
        return Err(fail("expected four ABBA runs"));
    }
    let mut pairs = Vec::new();
    for (a, b) in [(0, 1), (3, 2)] {
        let delta = |row: &Value, field: &str| {
            row[field]
                .as_i64()
                .ok_or_else(|| fail("missing signed delta"))
        };
        let private = paired(
            delta(&rows[a], "private_delta_bytes")?,
            delta(&rows[b], "private_delta_bytes")?,
        )?;
        let working = paired(
            delta(&rows[a], "working_delta_bytes")?,
            delta(&rows[b], "working_delta_bytes")?,
        )?;
        pairs.push(json!({"a_directory":rows[a]["directory"],"b_directory":rows[b]["directory"],"b_minus_a_private_delta_bytes":private,"b_minus_a_working_delta_bytes":working,"suppression_10_mib":private>=10*1048576}));
    }
    Ok(
        json!({"both_pairs_suppress_10_mib":pairs.iter().all(|p|p["suppression_10_mib"]==true),"pairs":pairs}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_screen_requires_both_reversed_pairs_and_counts_increases() {
        let row = |d| json!({"private_delta_bytes":d,"working_delta_bytes":d});
        let good = vec![
            row(-30 * 1048576),
            row(0),
            row(-10 * 1048576),
            row(-30 * 1048576),
        ];
        assert_eq!(compare(&good).unwrap()["both_pairs_suppress_10_mib"], true);
        let mut mixed = good;
        mixed[2] = row(-31 * 1048576);
        assert_eq!(
            compare(&mixed).unwrap()["both_pairs_suppress_10_mib"],
            false
        );
        assert!(paired(i64::MIN, i64::MAX).is_err());
        assert!(gap(100, 99, 10).is_err());
        assert!(gap(100, 111, 10).is_err());
    }
    #[test]
    fn native_window_rejects_duplicate_or_short_clocks() {
        let events = vec![json!({"name":"clock_sync","args":{"sync_id":"a"},"ts":100})];
        assert_eq!(native(&events, "a").unwrap(), 100);
        assert!(native(&events, "b").is_err());
        assert!(native(&[events[0].clone(), events[0].clone()], "a").is_err());
        assert!(trace(&json!({"traceEvents":events}), 1, 1).is_err());
    }
    #[test]
    fn root_totals_link_separately_from_allocator_records() {
        let mut events = [
            ("observer_before_dump", 1),
            ("observer_idle_start", 100),
            ("observer_idle_end", 40_000_100),
            ("observer_after_dump", 40_000_200),
        ]
        .map(|(key, ts)| json!({"name":"clock_sync","pid":1,"args":{"sync_id":key},"ts":ts}))
        .to_vec();
        for (id, ts) in [("0x0", 50), ("0x1", 40_000_150)] {
            events.push(json!({"ph":"v","pid":1,"id":id,"ts":ts,"args":{"dumps":{"level_of_detail":"detailed","process_totals":{}}}}));
            events.push(json!({"ph":"v","pid":1,"id":id,"ts":ts,"args":{"dumps":{"level_of_detail":"detailed","allocators":{}}}}));
        }
        let mut value = json!({"traceEvents":events});
        assert!(trace(&value, 1, 8).is_ok());
        value["traceEvents"][4]["ts"] = json!(101);
        assert!(trace(&value, 1, 8).is_err());
    }
}
