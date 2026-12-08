//! EXP021: OS discovery identities; every selected byte remains in totals.
use serde::Deserialize;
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
fn read<T: serde::de::DeserializeOwned>(p: &Path, limit: u64) -> Result<T> {
    let f = File::open(p)?;
    if f.metadata()?.len() > limit {
        return Err(fail("input exceeds bound"));
    }
    Ok(serde_json::from_reader(BufReader::new(f))?)
}
#[derive(Clone, Deserialize)]
struct Record {
    id: u32,
    parent_id: u32,
    birth_utc_ms: u64,
    name: String,
    chrome_type: Option<String>,
    utility_type: Option<String>,
    command_line_available: bool,
}
#[derive(Clone, Deserialize)]
struct Process {
    id: u32,
    birth_utc_ms: u64,
    name: String,
    counter_elapsed_ms: u64,
    private_bytes: u64,
    working_set_bytes: u64,
}
#[derive(Deserialize)]
struct Sample {
    phase: String,
    elapsed_ms: u64,
    root_birth_utc_ms: u64,
    discovery_seq: u64,
    discovery_start_ms: u64,
    discovery_end_ms: u64,
    discovery_records: Vec<Record>,
    processes: Vec<Process>,
}
fn same_birth(a: u64, b: u64) -> bool {
    a.abs_diff(b) <= 1
}
fn name(s: &str) -> String {
    s.to_ascii_lowercase().trim_end_matches(".exe").to_owned()
}
fn identity(p: &Process, records: &BTreeMap<u32, Record>, root: u32, birth: u64) -> &'static str {
    let Some(r) = records.get(&p.id) else {
        return "missing_discovery";
    };
    if !same_birth(p.birth_utc_ms, r.birth_utc_ms) {
        return "counter_discovery_birth_mismatch";
    }
    if name(&p.name) != name(&r.name) {
        return "counter_discovery_name_mismatch";
    }
    let mut seen = BTreeSet::new();
    let mut current = r;
    loop {
        if !seen.insert(current.id) {
            return "ancestry_cycle";
        }
        if current.id == root {
            return if same_birth(current.birth_utc_ms, birth) {
                "qualified"
            } else {
                "root_birth_mismatch"
            };
        }
        let Some(parent) = records.get(&current.parent_id) else {
            return "missing_parent";
        };
        if parent.birth_utc_ms > current.birth_utc_ms
            && !same_birth(parent.birth_utc_ms, current.birth_utc_ms)
        {
            return "parent_younger_than_child";
        }
        current = parent;
    }
}
fn role(r: &Record, root: u32) -> String {
    if name(&r.name) != "chrome" {
        return format!("other_executable:{}", r.name);
    }
    if r.id == root {
        return "browser".into();
    }
    if !r.command_line_available {
        return "unknown_chrome_type".into();
    }
    match r.chrome_type.as_deref() {
        Some("utility") => format!(
            "utility:{}",
            r.utility_type.as_deref().unwrap_or("unknown_subtype")
        ),
        Some(t) => t.to_owned(),
        None => "unknown_chrome_type".into(),
    }
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| fail("counter sum overflow"))
}
fn analyze(dir: &Path) -> Result<Value> {
    let report: Value = read(&dir.join("report.json"), 16 << 20)?;
    let samples: Vec<Sample> = read(&dir.join("samples.json"), 32 << 20)?;
    let root: u32 = report["root_process_id"]
        .as_u64()
        .ok_or_else(|| fail("root missing"))?
        .try_into()?;
    if root == 0
        || samples.is_empty()
        || report["completed"] != true
        || report["diagnostic"] != true
        || report["experiment"] != "MISER-EXP-021"
    {
        return Err(fail("not complete EXP021 diagnostic"));
    }
    let birth = samples[0].root_birth_utc_ms;
    let mut prior_elapsed = 0;
    let mut prior_seq = 0;
    let mut peak = 0;
    let mut working_peak = 0;
    let mut peak_detail = Value::Null;
    let mut profiles = BTreeMap::<(u32, u64, String), Value>::new();
    let mut issues = BTreeMap::<String, u64>::new();
    for (index, s) in samples.iter().enumerate() {
        if s.root_birth_utc_ms != birth
            || (index > 0 && s.elapsed_ms <= prior_elapsed)
            || s.discovery_seq == 0
            || s.discovery_seq < prior_seq
            || s.discovery_start_ms > s.discovery_end_ms
            || s.discovery_end_ms > s.elapsed_ms
        {
            return Err(fail("invalid discovery/clock/root"));
        }
        prior_elapsed = s.elapsed_ms;
        prior_seq = s.discovery_seq;
        let mut records = BTreeMap::new();
        for r in &s.discovery_records {
            if r.id == 0 || r.birth_utc_ms == 0 || records.insert(r.id, r.clone()).is_some() {
                return Err(fail("duplicate/zero discovery identity"));
            }
        }
        let mut seen = BTreeSet::new();
        let mut total = 0;
        let mut working = 0;
        let mut by_role = BTreeMap::<String, u64>::new();
        let mut details = Vec::new();
        for p in &s.processes {
            if p.id == 0
                || p.birth_utc_ms == 0
                || !seen.insert(p.id)
                || p.counter_elapsed_ms < s.discovery_end_ms
                || p.counter_elapsed_ms > s.elapsed_ms
            {
                return Err(fail("invalid sampled identity/time"));
            }
            let status = identity(p, &records, root, birth);
            if status != "qualified" {
                *issues.entry(status.into()).or_default() += 1;
            }
            let r = records.get(&p.id);
            let label = if status == "qualified" {
                role(r.ok_or_else(|| fail("qualified record missing"))?, root)
            } else {
                "unclassified".into()
            };
            total = add(total, p.private_bytes)?;
            working = add(working, p.working_set_bytes)?;
            let value = by_role.entry(label.clone()).or_default();
            *value = add(*value, p.private_bytes)?;
            details.push(json!({"pid":p.id,"birth_utc_ms":p.birth_utc_ms,"name":p.name,"parent_id":r.map(|x|x.parent_id),"chrome_type":r.and_then(|x|x.chrome_type.clone()),"utility_type":r.and_then(|x|x.utility_type.clone()),"identity":status,"role":label,"private_bytes":p.private_bytes}));
            let entry=profiles.entry((p.id,p.birth_utc_ms,p.name.clone())).or_insert_with(||json!({"pid":p.id,"birth_utc_ms":p.birth_utc_ms,"name":p.name,"first_sample_elapsed_ms":s.elapsed_ms,"first_phase":s.phase,"sample_count":0,"maximum_private_bytes":0,"identities":[],"roles":[]}));
            entry["sample_count"] = json!(
                entry["sample_count"]
                    .as_u64()
                    .ok_or_else(|| fail("profile count"))?
                    + 1
            );
            entry["last_sample_elapsed_ms"] = json!(s.elapsed_ms);
            entry["last_phase"] = json!(s.phase);
            entry["maximum_private_bytes"] = json!(
                entry["maximum_private_bytes"]
                    .as_u64()
                    .ok_or_else(|| fail("profile bytes"))?
                    .max(p.private_bytes)
            );
            for (key, value) in [("identities", status.to_owned()), ("roles", label)] {
                let a = entry[key]
                    .as_array_mut()
                    .ok_or_else(|| fail("profile labels"))?;
                if !a.contains(&json!(value)) {
                    a.push(json!(value));
                }
            }
        }
        if seen.is_empty() || by_role.values().try_fold(0, |a, b| add(a, *b))? != total {
            return Err(fail("empty or unconserved sample"));
        }
        working_peak = working_peak.max(working);
        if total > peak {
            peak = total;
            peak_detail = json!({"phase":s.phase,"elapsed_ms":s.elapsed_ms,"private_bytes":total,"private_bytes_by_role":by_role,"processes":details});
        }
    }
    if report["sampled_peak_private_bytes"].as_u64() != Some(peak)
        || report["sampled_peak_working_set_bytes"].as_u64() != Some(working_peak)
        || report["normal_boundary"]["sample_count"].as_u64() != Some(samples.len() as u64)
    {
        return Err(fail("raw/report maximum/count mismatch"));
    }
    let one_sample: Vec<_> = profiles
        .values()
        .filter(|p| p["sample_count"] == 1)
        .cloned()
        .collect();
    Ok(
        json!({"experiment":"MISER-EXP-021","diagnostic":true,"root_pid":root,"sample_count":samples.len(),"root_birth_utc_ms":birth,"peak":peak_detail,"peak_working_set_bytes":working_peak,"identity_issue_counter_rows":issues,"one_sample_processes":one_sample,"profiles":profiles.values().collect::<Vec<_>>(),"limitations":"Observed sampled spans are not exact process lifetimes. All selected bytes remain counted; diagnostics cannot retroactively identify EXP020's transient or replace normal acceptance."}),
    )
}
fn main() -> Result<()> {
    let dirs: Vec<_> = std::env::args().skip(1).collect();
    if dirs.is_empty() {
        return Err(fail("provide full diagnostic output directories"));
    }
    let results = dirs
        .iter()
        .map(|d| analyze(Path::new(d)))
        .collect::<Result<Vec<_>>>()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"runs":results}))?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn record(id: u32, parent_id: u32, birth: u64) -> Record {
        Record {
            id,
            parent_id,
            birth_utc_ms: birth,
            name: "chrome.exe".into(),
            chrome_type: Some("renderer".into()),
            utility_type: None,
            command_line_available: true,
        }
    }
    fn process() -> Process {
        Process {
            id: 2,
            birth_utc_ms: 200,
            name: "chrome".into(),
            counter_elapsed_ms: 10,
            private_bytes: 3,
            working_set_bytes: 4,
        }
    }
    fn records() -> BTreeMap<u32, Record> {
        [(1, record(1, 100, 100)), (2, record(2, 1, 200))].into()
    }
    #[test]
    fn qualifies_exact_chain_and_rounding() {
        let mut p = process();
        assert_eq!(identity(&p, &records(), 1, 100), "qualified");
        p.birth_utc_ms += 1;
        assert_eq!(identity(&p, &records(), 1, 100), "qualified");
    }
    #[test]
    fn rejects_sample_pid_reuse() {
        let mut p = process();
        p.birth_utc_ms = 300;
        assert_eq!(
            identity(&p, &records(), 1, 100),
            "counter_discovery_birth_mismatch"
        );
    }
    #[test]
    fn rejects_name_mismatch() {
        let mut p = process();
        p.name = "other".into();
        assert_eq!(
            identity(&p, &records(), 1, 100),
            "counter_discovery_name_mismatch"
        );
    }
    #[test]
    fn rejects_reused_parent_younger_than_child() {
        let mut r = records();
        r.get_mut(&1).unwrap().birth_utc_ms = 300;
        assert_eq!(
            identity(&process(), &r, 1, 100),
            "parent_younger_than_child"
        );
    }
    #[test]
    fn rejects_cycles_missing_and_reused_root() {
        let mut r = records();
        r.get_mut(&2).unwrap().parent_id = 2;
        assert_eq!(identity(&process(), &r, 1, 100), "ancestry_cycle");
        r.remove(&2);
        assert_eq!(identity(&process(), &r, 1, 100), "missing_discovery");
        assert_eq!(identity(&process(), &records(), 1, 99), "qualified");
        assert_eq!(
            identity(&process(), &records(), 1, 90),
            "root_birth_mismatch"
        );
        r.insert(2, record(2, 3, 200));
        assert_eq!(identity(&process(), &r, 1, 100), "missing_parent");
    }
    #[test]
    fn preserves_unknown_and_utility_roles() {
        let mut r = record(2, 1, 200);
        r.chrome_type = Some("utility".into());
        r.utility_type = Some("media.mojom.MediaFoundationServiceBroker".into());
        assert_eq!(
            role(&r, 1),
            "utility:media.mojom.MediaFoundationServiceBroker"
        );
        r.command_line_available = false;
        assert_eq!(role(&r, 1), "unknown_chrome_type");
        r.name = "other.exe".into();
        assert_eq!(role(&r, 1), "other_executable:other.exe");
    }
    #[test]
    fn refuses_byte_overflow() {
        assert!(add(u64::MAX, 1).is_err());
        assert_eq!(add(3, 4).unwrap(), 7);
    }
}
