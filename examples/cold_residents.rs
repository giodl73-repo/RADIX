//! EXP024: independent parity/owner-peak accounting; native thresholds do not waive browser gates.
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn n(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned counter"))
}
fn list(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing list"))
}
fn memory(v: &Value, packages: u64) -> Result<()> {
    if n(&v["packages_loaded"])? != packages
        || v["post_drop_delta"] != 0
        || list(&v["switches"])?.len() != 16
    {
        return Err(fail("incomplete memory scope"));
    }
    let initial = n(&v["retained_requested_bytes"])?;
    let mut owner = initial;
    if n(&v["construction_peak_requested_bytes"])? < initial {
        return Err(fail("construction peak below retention"));
    }
    for (i, s) in list(&v["switches"])?.iter().enumerate() {
        let delta = s["live_delta"]
            .as_i64()
            .ok_or_else(|| fail("missing signed delta"))?;
        let peak = n(&s["peak_over_start"])?;
        if n(&s["key_index"])? != (i % 8) as u64
            || owner.checked_add(peak) != Some(n(&s["peak_engine_requested_bytes"])?)
            || (delta > 0 && peak < delta as u64)
        {
            return Err(fail("invalid switch owner peak"));
        }
        owner = (i128::from(owner) + i128::from(delta)).try_into()?;
        n(&s["elapsed_ns"])?;
        n(&s["allocation_calls"])?;
        n(&s["cumulative_requested_bytes"])?;
        let hash = list(&s["query_results_sha256"])?;
        if hash.len() != 32 || hash.iter().any(|b| b.as_u64().is_none_or(|v| v > 255)) {
            return Err(fail("invalid complete query digest"));
        }
    }
    if owner != initial {
        return Err(fail("complete switch cycle leaked requested bytes"));
    }
    Ok(())
}
fn equivalent(a: &Value, b: &Value) -> Result<()> {
    if a["semantics"] != b["semantics"] {
        return Err(fail("complete lifecycle semantic drift"));
    }
    for key in ["first_eight", "all75"] {
        for (x, y) in list(&a[key]["switches"])?
            .iter()
            .zip(list(&b[key]["switches"])?)
        {
            if x["query_results_sha256"] != y["query_results_sha256"] {
                return Err(fail("resident query drift"));
            }
        }
    }
    Ok(())
}
fn percentile(values: &[u64], percent: usize) -> Result<u64> {
    if values.is_empty() || !(1..=100).contains(&percent) || values.windows(2).any(|w| w[0] > w[1])
    {
        return Err(fail("invalid sorted percentile input"));
    }
    let rank = values
        .len()
        .checked_mul(percent)
        .ok_or_else(|| fail("percentile rank overflow"))?
        .div_ceil(100);
    Ok(values[rank - 1])
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return Err(fail("provide12-report matrix directory"));
    }
    let mut data = BTreeMap::new();
    for backend in ["default", "sparse"] {
        for cache in ["warm", "cold"] {
            for repetition in 1..=3 {
                let path =
                    Path::new(&args[0]).join(format!("{backend}-{cache}-r{repetition}.json"));
                if fs::metadata(&path)?.len() > 16 << 20 {
                    return Err(fail("report exceeds bound"));
                }
                let r: Value = serde_json::from_slice(&fs::read(path)?)?;
                if r["experiment"] != "MISER-EXP-024"
                    || r["sparse"] != (backend == "sparse")
                    || r["cold"] != (cache == "cold")
                    || list(&r["semantics"]["states"])?.len() != 95
                    || r["semantics"]["rejected_input_and_selection_preserved"] != true
                {
                    return Err(fail("wrong feature/input/lifecycle identity"));
                }
                memory(&r["first_eight"], 8)?;
                memory(&r["all75"], 75)?;
                data.insert(format!("{backend}-{cache}-r{repetition}"), r);
            }
        }
    }
    let reference = &data["default-warm-r1"];
    for r in data.values() {
        equivalent(reference, r)?;
    }
    let mut summary = BTreeMap::new();
    for backend in ["default", "sparse"] {
        let mut states = BTreeMap::new();
        for state in ["first_eight", "all75"] {
            let warm = &data[&format!("{backend}-warm-r1")][state];
            let cold = &data[&format!("{backend}-cold-r1")][state];
            let expected = match (backend, state) {
                ("default", "first_eight") => 20479341,
                ("default", _) => 12660316,
                ("sparse", "first_eight") => 12678257,
                _ => 8784976,
            };
            if n(&warm["retained_requested_bytes"])? != expected {
                return Err(fail("feature-off retention differs from EXP023"));
            }
            let mut times = Vec::new();
            let mut peaks = Vec::new();
            for repetition in 1..=3 {
                for cache in ["warm", "cold"] {
                    let m = &data[&format!("{backend}-{cache}-r{repetition}")][state];
                    let base = if cache == "warm" { warm } else { cold };
                    if m["retained_requested_bytes"] != base["retained_requested_bytes"] {
                        return Err(fail("repeated retention differs"));
                    }
                    for s in list(&m["switches"])? {
                        if cache == "cold" {
                            times.push(n(&s["elapsed_ns"])?);
                            peaks.push(n(&s["peak_engine_requested_bytes"])?);
                        } else if s["live_delta"] != 0 || s["allocation_calls"] != 0 {
                            return Err(fail("warm selection unexpectedly allocates"));
                        }
                    }
                }
            }
            times.sort_unstable();
            let p95 = percentile(&times, 95)?;
            let max = *times.last().ok_or_else(|| fail("missing timing"))?;
            let warm_bytes = n(&warm["retained_requested_bytes"])?;
            let cold_bytes = n(&cold["retained_requested_bytes"])?;
            let saving = 1.0 - cold_bytes as f64 / warm_bytes as f64;
            states.insert(state,json!({"warm_retained_bytes":warm_bytes,"cold_retained_bytes":cold_bytes,"retained_reduction_fraction":saving,"warm_construction_peak_bytes":warm["construction_peak_requested_bytes"],"cold_construction_peak_bytes":cold["construction_peak_requested_bytes"],"cold_maximum_switch_peak_bytes":peaks.iter().max(),"cold_reselect_ms":{"p50":percentile(&times,50)? as f64/1e6,"p95":p95 as f64/1e6,"max":max as f64/1e6},"retained20_percent_pass":u128::from(cold_bytes)*5<=u128::from(warm_bytes)*4,"native_latency_pass":p95<=100_000_000&&max<=250_000_000}));
        }
        summary.insert(backend, states);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-024","fresh_processes":data.len(),"complete95_state_and_resident_query_parity":true,"native":summary,"scope":"Isolated opt-in native candidate only; actual WASM/browser/Android/default adoption gates remain open"})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        let samples:Vec<_>=(0..16).map(|i|json!({"key_index":i%8,"live_delta":0,"peak_over_start":0,"peak_engine_requested_bytes":100,"elapsed_ns":1,"allocation_calls":0,"cumulative_requested_bytes":0,"query_results_sha256":vec![0;32]})).collect();
        json!({"packages_loaded":8,"retained_requested_bytes":100,"construction_peak_requested_bytes":110,"switches":samples,"post_drop_delta":0})
    }
    #[test]
    fn nearest_rank_percentiles_handle_even_samples_and_invalid_input() {
        assert_eq!(percentile(&[1, 2, 3, 4], 50).unwrap(), 2);
        assert_eq!(percentile(&[1, 2, 3, 4], 95).unwrap(), 4);
        assert!(percentile(&[], 50).is_err());
        assert!(percentile(&[2, 1], 50).is_err());
        assert!(percentile(&[1], 0).is_err());
    }
    #[test]
    fn accepts_conserved_signed_deallocation() {
        let mut f = fixture();
        f["switches"][0]["live_delta"] = json!(-10);
        f["switches"][1]["live_delta"] = json!(10);
        f["switches"][1]["peak_over_start"] = json!(10);
        assert!(memory(&f, 8).is_ok());
    }
    #[test]
    fn rejects_unsigned_underflow_or_leak() {
        let mut f = fixture();
        f["switches"][15]["live_delta"] = json!(-101);
        assert!(memory(&f, 8).is_err());
        f = fixture();
        f["switches"][15]["live_delta"] = json!(-1);
        assert!(memory(&f, 8).is_err());
    }
    #[test]
    fn rejects_dropped_peak_or_missing_scope() {
        let mut f = fixture();
        f["switches"][0]["peak_engine_requested_bytes"] = json!(99);
        assert!(memory(&f, 8).is_err());
        f = fixture();
        f["switches"].as_array_mut().unwrap().pop();
        assert!(memory(&f, 8).is_err());
    }
    #[test]
    fn rejects_query_digest_corruption() {
        let mut f = fixture();
        f["switches"][0]["query_results_sha256"][0] = json!(256);
        assert!(memory(&f, 8).is_err());
    }
    #[test]
    fn rejects_post_drop_and_construction_errors() {
        let mut f = fixture();
        f["post_drop_delta"] = json!(1);
        assert!(memory(&f, 8).is_err());
        f = fixture();
        f["construction_peak_requested_bytes"] = json!(99);
        assert!(memory(&f, 8).is_err());
    }
    #[test]
    fn rejects_semantic_drift() {
        let a = json!({"semantics":{"v":1},"first_eight":{"switches":[]},"all75":{"switches":[]}});
        assert!(equivalent(&a, &a).is_ok());
        let mut b = a.clone();
        b["semantics"]["v"] = json!(2);
        assert!(equivalent(&a, &b).is_err());
    }
}
