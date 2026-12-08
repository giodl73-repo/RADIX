//! Validate exact web-bytecode wasm32 captures; discard lifecycle objects after native comparison.
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, fs, io, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(s: &str) -> Box<dyn Error> {
    io::Error::other(s).into()
}
fn list(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| fail("missing array"))
}
fn n(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| fail("missing unsigned count"))
}
fn read(p: &Path) -> Result<Value> {
    if fs::metadata(p)?.len() > 32 << 20 {
        return Err(fail("input exceeds bound"));
    }
    let b = fs::read(p)?;
    Ok(serde_json::from_slice(&b)?)
}
fn stages(mode: &str) -> Vec<String> {
    let mut v = vec!["startup".into()];
    if mode == "lifecycle" {
        for i in 0..75 {
            v.extend([format!("load-{i}-loaded"), format!("load-{i}-complete")]);
        }
        for c in 0..2 {
            for i in 0..8 {
                v.extend([
                    format!("select-{c}-{i}-selected"),
                    format!("select-{c}-{i}-complete"),
                ]);
            }
        }
        for i in 0..2 {
            v.extend([format!("import-{i}-loaded"), format!("import-{i}-complete")]);
        }
        v.extend((0..3).map(|_| "rejected-refresh".into()));
        v.extend(["unload".into(), "select-after-unload-complete".into()]);
    } else {
        for i in 0..if mode == "first_eight" { 8 } else { 75 } {
            v.push(format!("load-{i}"));
        }
        for i in 0..16 {
            v.extend([format!("select-{i}"), format!("select-{i}-queried")]);
        }
    }
    v.push("engine-free".into());
    v
}
fn capacity(v: &Value, mode: &str) -> Result<()> {
    let c = list(&v["checkpoints"])?;
    let expected = stages(mode);
    if c.len() != expected.len() {
        return Err(fail("missing capacity checkpoint"));
    }
    let mut previous = 0;
    let mut maximum = 0;
    for (p, stage) in c.iter().zip(expected) {
        let size = n(&p["bytes"])?;
        if p["stage"] != stage || size == 0 || size % 65536 != 0 || size < previous {
            return Err(fail("invalid stage/unaligned/decreasing capacity"));
        }
        previous = size;
        maximum = maximum.max(size);
    }
    if n(&v["highwater_bytes"])? != maximum
        || n(&v["after_free_bytes"])? != maximum
        || v["before_free_bytes"] != v["after_free_bytes"]
    {
        return Err(fail("capacity maximum/free mismatch"));
    }
    Ok(())
}
fn percentile(a: &[u64], p: usize) -> Result<u64> {
    if a.is_empty() || !(1..=100).contains(&p) || a.windows(2).any(|w| w[0] > w[1]) {
        return Err(fail("invalid percentile"));
    }
    Ok(a[a
        .len()
        .checked_mul(p)
        .ok_or_else(|| fail("rank overflow"))?
        .div_ceil(100)
        - 1])
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err(fail("provide reports,native-reference,build-root"));
    }
    let native = read(Path::new(&args[1]))?;
    let mut captures = BTreeMap::new();
    let mut query_identity = None;
    let mut native_identity = None;
    let mut node_identity = None;
    for variant in ["default-warm", "default-cold", "sparse-warm", "sparse-cold"] {
        let build = read(&Path::new(&args[2]).join(variant).join("build.json"))?;
        if build["variant"] != variant {
            return Err(fail("wrong build identity"));
        }
        for mode in ["lifecycle", "first_eight", "all75"] {
            for repetition in 1..=3 {
                let name = format!("{variant}-{mode}-r{repetition}");
                let mut r = read(&Path::new(&args[0]).join(name.clone() + ".json"))?;
                if r["experiment"] != "MISER-EXP-025"
                    || r["complete"] != true
                    || r["variant"] != variant
                    || r["mode"] != mode
                    || r["exact_web_binding"] != true
                    || r["actual_wasm_sha256"] != build["targets"]["web"]["wasm_sha256"]
                    || r["generated_javascript_sha256"]
                        != build["targets"]["web"]["javascript_sha256"]
                    || r["loaded_browser_javascript_sha256"] != r["generated_javascript_sha256"]
                    || r["catalog_sha256"]
                        != "77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206"
                    || r["exec_argv"] != json!([])
                {
                    return Err(fail("capture/build/source identity mismatch"));
                }
                for (slot, key) in [
                    (&mut query_identity, "queries_sha256"),
                    (&mut native_identity, "native_reference_sha256"),
                    (&mut node_identity, "node"),
                ] {
                    if let Some(old) = slot.as_ref() {
                        if old != &r[key] {
                            return Err(fail("repeated query/native/runtime identity mismatch"));
                        }
                    } else {
                        *slot = Some(r[key].clone());
                    }
                }
                capacity(&r, mode)?;
                if mode == "lifecycle" {
                    if r["states"] != native["semantics"]["states"]
                        || r["native_validated_active_states"] != 94
                        || !list(&r["switches"])?.is_empty()
                    {
                        return Err(fail("full95 native lifecycle mismatch"));
                    }
                } else {
                    let selected = list(&r["switches"])?;
                    let expected = list(&native[mode]["switches"])?;
                    if selected.len() != 16 || !list(&r["states"])?.is_empty() {
                        return Err(fail("wrong independent window scope"));
                    }
                    for (i, (a, b)) in selected.iter().zip(expected).enumerate() {
                        if n(&a["key_index"])? != (i % 8) as u64
                            || a["query_results_sha256"] != b["query_results_sha256"]
                            || n(&a["before_bytes"])? > n(&a["after_bytes"])?
                            || n(&a["after_bytes"])? > n(&r["highwater_bytes"])?
                        {
                            return Err(fail("resident selection/query/capacity drift"));
                        }
                        n(&a["elapsed_ns"])?;
                    }
                }
                // Keep metadata, counters and timings; release95 full lifecycle objects now.
                r.as_object_mut()
                    .ok_or_else(|| fail("not report object"))?
                    .remove("states");
                captures.insert(name, r);
            }
        }
    }
    let mut result = BTreeMap::new();
    for backend in ["default", "sparse"] {
        let mut scopes = BTreeMap::new();
        for mode in ["lifecycle", "first_eight", "all75"] {
            let mut warm = Vec::new();
            let mut cold = Vec::new();
            let mut times = Vec::new();
            let mut passes = Vec::new();
            for repetition in 1..=3 {
                let w = &captures[&format!("{backend}-warm-{mode}-r{repetition}")];
                let c = &captures[&format!("{backend}-cold-{mode}-r{repetition}")];
                let a = n(&w["highwater_bytes"])?;
                let b = n(&c["highwater_bytes"])?;
                warm.push(a);
                cold.push(b);
                passes.push(u128::from(b) * 5 <= u128::from(a) * 4);
                for s in list(&c["switches"])? {
                    times.push(n(&s["elapsed_ns"])?);
                }
            }
            times.sort_unstable();
            let latency = if times.is_empty() {
                Value::Null
            } else {
                json!({"observations":times.len(),"p50_ms":percentile(&times,50)? as f64/1e6,"p95_ms":percentile(&times,95)? as f64/1e6,"max_ms":times.last().ok_or_else(||fail("empty timing"))?.to_owned() as f64/1e6,"native_style_node_screen_pass":percentile(&times,95)?<=100_000_000&&times.last().is_some_and(|v|*v<=250_000_000)})
            };
            let reductions: Vec<_> = warm
                .iter()
                .zip(&cold)
                .map(|(a, b)| 1.0 - *b as f64 / *a as f64)
                .collect();
            scopes.insert(mode,json!({"warm_highwater_bytes":warm,"cold_highwater_bytes":cold,"paired_reduction_fractions":reductions,"all_paired20_percent_pass":passes.iter().all(|v|*v),"warm_capacity_repeated_exact":warm.windows(2).all(|x|x[0]==x[1]),"cold_capacity_repeated_exact":cold.windows(2).all(|x|x[0]==x[1]),"selection_elapsed":latency}));
        }
        result.insert(backend, scopes);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"experiment":"MISER-EXP-025","fresh_processes":captures.len(),"exact_generated_browser_js_wasm":true,"native95_state_including_imports_parity":true,"independent_scope_instances":true,"wasm":result,"scope":"Actual wasm32 linear capacity and Node elapsed selection only; full Chromium/250MiB/Android/private Linux/adoption remain open"})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        let c: Vec<_> = stages("first_eight")
            .into_iter()
            .map(|stage| json!({"stage":stage,"bytes":65536}))
            .collect();
        json!({"checkpoints":c,"highwater_bytes":65536,"before_free_bytes":65536,"after_free_bytes":65536})
    }
    #[test]
    fn validates_complete_aligned_capacity() {
        assert!(capacity(&fixture(), "first_eight").is_ok());
        assert_eq!(stages("lifecycle").len(), 193);
        assert_eq!(stages("all75").len(), 109);
    }
    #[test]
    fn rejects_alignment_and_decreasing_memory() {
        let mut f = fixture();
        f["checkpoints"][0]["bytes"] = json!(1);
        assert!(capacity(&f, "first_eight").is_err());
        f = fixture();
        f["checkpoints"][0]["bytes"] = json!(131072);
        assert!(capacity(&f, "first_eight").is_err());
    }
    #[test]
    fn rejects_missing_or_wrong_stage() {
        let mut f = fixture();
        f["checkpoints"].as_array_mut().unwrap().pop();
        assert!(capacity(&f, "first_eight").is_err());
        f = fixture();
        f["checkpoints"][1]["stage"] = json!("skipped");
        assert!(capacity(&f, "first_eight").is_err());
    }
    #[test]
    fn rejects_free_shrink_and_forged_highwater() {
        let mut f = fixture();
        f["after_free_bytes"] = json!(0);
        assert!(capacity(&f, "first_eight").is_err());
        f = fixture();
        f["highwater_bytes"] = json!(131072);
        assert!(capacity(&f, "first_eight").is_err());
    }
    #[test]
    fn nearest_rank_percentiles_reject_unsorted_or_empty() {
        assert_eq!(percentile(&[1, 2, 3, 4], 50).unwrap(), 2);
        assert_eq!(percentile(&[1, 2, 3, 4], 95).unwrap(), 4);
        assert!(percentile(&[], 50).is_err());
        assert!(percentile(&[2, 1], 50).is_err());
    }
}
