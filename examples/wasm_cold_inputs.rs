//! Emit exact Rust Value import bytes; the coordinator verifies native revision hashes.
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path};
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("provide corpus, historical query report, fresh fixture directory".into());
    }
    let root = Path::new(&args[0]);
    let old: Value = serde_json::from_slice(&fs::read(&args[1])?)?;
    let out = Path::new(&args[2]);
    fs::create_dir(out)?;
    let queries = old["queries"].as_array().ok_or("missing query oracle")?;
    if queries.len() != 20 {
        return Err("expected20 queries".into());
    }
    fs::write(out.join("queries.json"), serde_json::to_vec(queries)?)?;
    let catalog: Value = serde_json::from_slice(&fs::read(root.join("catalog.json"))?)?;
    let packages = catalog["packages"].as_array().ok_or("missing catalog")?;
    for (i, p) in packages.iter().take(2).enumerate() {
        let relative = Path::new(p["url"].as_str().ok_or("missing path")?);
        if relative.is_absolute()
            || relative
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err("unsafe fixture path".into());
        }
        let mut value: Value = serde_json::from_slice(&fs::read(root.join(relative))?)?;
        value["source"] = json!(format!("miser-cold-import-{i}"));
        fs::write(
            out.join(format!("import-{i}.json")),
            serde_json::to_vec(&value)?,
        )?;
    }
    let relative = Path::new(packages[0]["url"].as_str().ok_or("missing path")?);
    let mut bad: Value = serde_json::from_slice(&fs::read(root.join(relative))?)?;
    bad["schema_version"] = json!(2);
    fs::write(out.join("invalid-schema.json"), serde_json::to_vec(&bad)?)?;
    bad["schema_version"] = json!(1);
    bad["source"] = json!("");
    fs::write(out.join("invalid-source.json"), serde_json::to_vec(&bad)?)?;
    Ok(())
}
