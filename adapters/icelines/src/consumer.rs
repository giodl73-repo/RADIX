//! Build the same measurement adapter against an explicit clean local consumer.
use super::*;

pub(super) fn build(root: &Path, output: &Path) -> Result<(), String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let root_text = root.to_str().ok_or("non-UTF8 consumer path")?;
    if !text_command(&["git", "-C", root_text, "status", "--porcelain"])?.is_empty() {
        return Err("consumer must be committed and clean before a representative build".into());
    }
    let revision = text_command(&["git", "-C", root_text, "rev-parse", "HEAD"])?;
    if output.exists() {
        return Err("consumer output directory already exists".into());
    }
    fs::create_dir_all(output).map_err(|e| e.to_string())?;
    let output = output.canonicalize().map_err(|e| e.to_string())?;
    let manifest = manifest_for(&root)?;
    let manifest_text = toml::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    let manifest_path = output.join("Cargo.toml");
    fs::write(&manifest_path, &manifest_text).map_err(|e| e.to_string())?;
    build_from_manifest(&root, &output, &revision, &manifest_text, &manifest_path)
}

fn manifest_for(root: &Path) -> Result<toml::Value, String> {
    let mut manifest: toml::Value =
        toml::from_str(include_str!("../Cargo.toml")).map_err(|e| e.to_string())?;
    manifest["package"]["name"] = "miser-icelines-consumer".into();
    for name in [
        "icelines-core",
        "icelines-data",
        "icelines-sources",
        "icelines-wasm",
    ] {
        let mut dependency = toml::map::Map::new();
        dependency.insert(
            "path".into(),
            root.join(name)
                .to_str()
                .ok_or("non-UTF8 crate path")?
                .into(),
        );
        manifest["dependencies"][name] = toml::Value::Table(dependency);
    }
    let mut binary = toml::map::Map::new();
    binary.insert("name".into(), "miser-icelines-consumer".into());
    binary.insert(
        "path".into(),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/main.rs")
            .to_str()
            .ok_or("non-UTF8 adapter path")?
            .into(),
    );
    manifest
        .as_table_mut()
        .ok_or("invalid manifest root")?
        .insert(
            "bin".into(),
            toml::Value::Array(vec![toml::Value::Table(binary)]),
        );
    Ok(manifest)
}

fn build_from_manifest(
    root: &Path,
    output: &Path,
    revision: &str,
    manifest_text: &str,
    manifest_path: &Path,
) -> Result<(), String> {
    let root_text = root.to_str().ok_or("non-UTF8 consumer path")?;
    // Preserve every non-consumer version/checksum. Only bind the existing
    // consumer packages to local paths and rename the measurement root package.
    let mut lock: toml::Value =
        toml::from_str(include_str!("../Cargo.lock")).map_err(|e| e.to_string())?;
    for package in lock["package"]
        .as_array_mut()
        .ok_or("invalid adapter lock")?
    {
        let name = package["name"]
            .as_str()
            .ok_or("invalid lock package")?
            .to_owned();
        if name == "miser-icelines" {
            package["name"] = "miser-icelines-consumer".into();
        }
        if name.starts_with("icelines-") {
            package.as_table_mut().unwrap().remove("source");
        }
    }
    fs::write(
        output.join("Cargo.lock"),
        toml::to_string(&lock).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let lock_hash = hash(&fs::read(output.join("Cargo.lock")).map_err(|e| e.to_string())?);
    let status = Command::new("cargo")
        .args([
            "+1.95.0",
            "build",
            "--release",
            "--locked",
            "--offline",
            "--manifest-path",
        ])
        .arg(manifest_path)
        .arg("--target-dir")
        .arg(output.join("target"))
        .env("CARGO_INCREMENTAL", "0")
        .env("MISER_CONSUMER_REVISION", revision)
        .env(
            "MISER_CONSUMER_MANIFEST_SHA256",
            hash(manifest_text.as_bytes()),
        )
        .env("MISER_CONSUMER_LOCK_SHA256", &lock_hash)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("consumer measurement build failed".into());
    }
    if revision != text_command(&["git", "-C", root_text, "rev-parse", "HEAD"])?
        || !text_command(&["git", "-C", root_text, "status", "--porcelain"])?.is_empty()
    {
        return Err("consumer changed during the measurement build".into());
    }
    println!(
        "{}",
        json!({"consumer_revision":revision,"manifest_sha256":hash(manifest_text.as_bytes()),"lock_sha256":lock_hash,
        "output":output,"scope":"same adapter with explicit local-path consumer; separate resolved lock, not the production binary"})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_manifest_adds_binary_and_binds_only_consumer_dependencies() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let value = manifest_for(root).unwrap();
        assert_eq!(
            value["bin"][0]["name"].as_str(),
            Some("miser-icelines-consumer")
        );
        assert!(
            value["bin"][0]["path"]
                .as_str()
                .unwrap()
                .ends_with("src/main.rs")
        );
        let dependency = value["dependencies"]["icelines-core"].as_table().unwrap();
        assert!(dependency.contains_key("path"));
        assert!(!dependency.contains_key("git"));
        let roundtrip: toml::Value = toml::from_str(&toml::to_string(&value).unwrap()).unwrap();
        assert_eq!(value, roundtrip);
    }
}
