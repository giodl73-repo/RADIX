//! EXP023 independent checked arithmetic and reversed-order/repeated component checks.
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn n(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned count"))
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b)
        .ok_or_else(|| fail("component byte overflow"))
}
fn allocation(a: &Value, count: u64) -> Result<()> {
    if n(&a["packages_loaded"])? != count
        || a["post_drop_requested_delta"] != 0
        || a["release_new_calls"] != 0
        || a["release_new_requested_bytes"] != 0
    {
        return Err(fail("incomplete or allocating release"));
    }
    let keys = [
        "inactive_repositories",
        "active_repository",
        "inactive_sources",
        "active_source",
    ];
    let components = a["components"]
        .as_object()
        .ok_or_else(|| fail("components missing"))?;
    if components.len() != 4 {
        return Err(fail("unexpected component count"));
    }
    let sum = keys
        .iter()
        .try_fold(0, |sum, k| add(sum, n(&components[*k])?))?;
    let envelope = n(&a["remaining_envelope_bytes"])?;
    if add(sum, envelope)? != n(&a["retained_engine_requested_bytes"])?
        || add(
            n(&a["resident_ring_buffer_bytes"])?,
            n(&a["revision_string_capacity_bytes"])?,
        )? != envelope
        || n(&a["construction_peak_requested_bytes"])? < n(&a["retained_engine_requested_bytes"])?
    {
        return Err(fail("component/envelope/whole accounting mismatch"));
    }
    Ok(())
}
fn report(r: &Value) -> Result<()> {
    if r["experiment"] != "MISER-EXP-023"
        || !matches!(r["backend"].as_str(), Some("default" | "sparse"))
        || r["catalog_sha256"] != "77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206"
    {
        return Err(fail("wrong experiment/backend/corpus"));
    }
    for (key, count) in [("first_eight", 8), ("all75", 75)] {
        allocation(&r[key]["allocation"], count)?;
        let s = &r[key]["semantics"];
        if s["resident_revisions"]
            .as_array()
            .is_none_or(|a| a.len() != 8)
            || n(&s["queries_per_resident"])? != 20
            || n(&s["complete_query_rows"])? == 0
            || n(&s["full_details"])? == 0
            || s["complete_semantics_sha256"]
                .as_str()
                .is_none_or(|s| s.len() != 64)
        {
            return Err(fail("incomplete pre-release semantics"));
        }
    }
    Ok(())
}
fn compare(a: &Value, b: &Value) -> Result<()> {
    for key in ["first_eight", "all75"] {
        if a[key]["semantics"] != b[key]["semantics"] {
            return Err(fail("pre-release semantics drift"));
        }
        for field in [
            "retained_engine_requested_bytes",
            "components",
            "remaining_envelope_bytes",
            "resident_ring_buffer_bytes",
            "revision_string_capacity_bytes",
        ] {
            if a[key]["allocation"][field] != b[key]["allocation"][field] {
                return Err(fail("release order/repetition affects attributed bytes"));
            }
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return Err(fail("provide twelve-report directory"));
    }
    let root = Path::new(&args[0]);
    let mut reports = BTreeMap::new();
    for backend in ["default", "sparse"] {
        for order in ["repositories-first", "sources-first"] {
            for repetition in 1..=3 {
                let name = format!("{backend}-{order}-r{repetition}.json");
                let path = root.join(&name);
                if fs::metadata(&path)?.len() > 8 << 20 {
                    return Err(fail("report exceeds bound"));
                }
                let r: Value = serde_json::from_slice(&fs::read(path)?)?;
                report(&r)?;
                if r["backend"] != backend
                    || r["first_eight"]["allocation"]["release_order"] != order
                    || r["all75"]["allocation"]["release_order"] != order
                {
                    return Err(fail("run/backend/order identity mismatch"));
                }
                reports.insert(name, r);
            }
        }
    }
    let mut summary = BTreeMap::new();
    for backend in ["default", "sparse"] {
        let base = &reports[&format!("{backend}-repositories-first-r1.json")];
        for r in reports.values().filter(|r| r["backend"] == backend) {
            compare(base, r)?;
        }
        let mut states = BTreeMap::new();
        for key in ["first_eight", "all75"] {
            let a = &base[key]["allocation"];
            let cold = n(&a["components"]["inactive_repositories"])?;
            let total = n(&a["retained_engine_requested_bytes"])?;
            if total == 0 {
                return Err(fail("zero engine total"));
            }
            states.insert(key,json!({"allocation":a,"semantics":base[key]["semantics"],"inactive_repository_fraction":cold as f64/total as f64,"meets20_percent_prototype_lead":u128::from(cold)*5>=u128::from(total)}));
        }
        summary.insert(backend, states);
    }
    for key in ["first_eight", "all75"] {
        if summary["default"][key]["semantics"] != summary["sparse"][key]["semantics"] {
            return Err(fail("default/sparse semantic drift"));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-023","native_requested_components":summary,"fresh_processes":reports.len(),"reversed_order_exact":true,"per_backend_repeated_exact":true,"default_sparse_semantic_parity":true,"limits":"Destructive component attribution, not implemented saving, RSS/WASM/browser acceptance or rebuild-latency evidence."})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        json!({"packages_loaded":8,"post_drop_requested_delta":0,"release_new_calls":0,"release_new_requested_bytes":0,"components":{"inactive_repositories":40,"active_repository":10,"inactive_sources":30,"active_source":5},"remaining_envelope_bytes":15,"resident_ring_buffer_bytes":10,"revision_string_capacity_bytes":5,"retained_engine_requested_bytes":100,"construction_peak_requested_bytes":110})
    }
    #[test]
    fn validates_conserved_components() {
        assert!(allocation(&fixture(), 8).is_ok());
    }
    #[test]
    fn rejects_missing_or_double_counted_bytes() {
        let mut a = fixture();
        a["components"]["inactive_repositories"] = json!(41);
        assert!(allocation(&a, 8).is_err());
        a = fixture();
        a["components"]
            .as_object_mut()
            .unwrap()
            .remove("active_source");
        assert!(allocation(&a, 8).is_err());
    }
    #[test]
    fn rejects_allocating_or_nonzero_post_drop() {
        let mut a = fixture();
        a["release_new_calls"] = json!(1);
        assert!(allocation(&a, 8).is_err());
        a = fixture();
        a["post_drop_requested_delta"] = json!(1);
        assert!(allocation(&a, 8).is_err());
    }
    #[test]
    fn rejects_bad_envelope_or_peak() {
        let mut a = fixture();
        a["revision_string_capacity_bytes"] = json!(6);
        assert!(allocation(&a, 8).is_err());
        a = fixture();
        a["construction_peak_requested_bytes"] = json!(99);
        assert!(allocation(&a, 8).is_err());
    }
    #[test]
    fn rejects_overflow() {
        assert!(add(u64::MAX, 1).is_err());
    }
    #[test]
    fn reversed_order_and_semantics_must_match() {
        let a = json!({"first_eight":{"allocation":fixture(),"semantics":{"digest":"a"}},"all75":{"allocation":fixture(),"semantics":{"digest":"b"}}});
        assert!(compare(&a, &a).is_ok());
        let mut b = a.clone();
        b["all75"]["allocation"]["components"]["active_source"] = json!(4);
        assert!(compare(&a, &b).is_err());
        b = a.clone();
        b["first_eight"]["semantics"]["digest"] = json!("c");
        assert!(compare(&a, &b).is_err());
    }
}
