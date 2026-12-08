use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tracker {
    schema_version: u32,
    tasks: Vec<Task>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    id: String,
    title: String,
    status: String,
    owner_role: String,
    artifact: String,
    acceptance: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Experiment {
    schema_version: u32,
    id: String,
    title: String,
    status: String,
    scope: String,
    baseline: String,
    candidate: String,
    parity: Vec<String>,
    metrics: Vec<String>,
    artifacts: Vec<String>,
    owner_role: String,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn reference(root: &Path, value: &str) -> Result<PathBuf, String> {
    let path = Path::new(value);
    if value.is_empty()
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!(
            "reference must be a root-relative path without traversal: {value}"
        ));
    }
    let resolved = root
        .join(path)
        .canonicalize()
        .map_err(|e| format!("{value}: {e}"))?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(format!(
            "reference escapes repository or is not a file: {value}"
        ));
    }
    Ok(resolved)
}

fn load(root: &Path) -> Result<Tracker, String> {
    let tracker: Tracker = read(&root.join("tracker.json"))?;
    if tracker.schema_version != 1 || tracker.tasks.is_empty() {
        return Err("invalid/empty tracker".into());
    }
    let mut ids = BTreeSet::new();
    for task in &tracker.tasks {
        if !ids.insert(&task.id)
            || !task.id.starts_with("MISER-")
            || task.title.trim().is_empty()
            || task.acceptance.trim().is_empty()
            || !["planned", "in-progress", "done", "blocked"].contains(&task.status.as_str())
        {
            return Err(format!("invalid or duplicate tracker task {}", task.id));
        }
        if !task.owner_role.starts_with(".roles/") {
            return Err("owner_role must reference .roles".into());
        }
        reference(root, &task.owner_role)?;
        reference(root, &task.artifact)?;
    }
    Ok(tracker)
}

fn render(tracker: &Tracker) -> String {
    let mut output = String::from(
        "# MISER tracker\n\nGenerated from `tracker.json` by `cargo run -- tracker --write .`.\nStatuses describe deliverables; they do not certify experimental claims.\n\n",
    );
    for task in &tracker.tasks {
        output.push_str(&format!("## {}: {}\n\nStatus: **{}**. Reviewer: [{}]({}).\n\nArtifact: [{}]({}).\n\nAcceptance: {}\n\n",
            task.id, task.title, task.status, task.owner_role, task.owner_role, task.artifact, task.artifact, task.acceptance));
    }
    output
}

pub fn write_tracker(root: &Path) -> Result<(), String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let tracker = load(&root)?;
    // Refuse a pre-existing output symlink that could write outside this repo.
    if fs::symlink_metadata(root.join("TRACKER.md")).is_ok() {
        reference(&root, "TRACKER.md")?;
    }
    fs::write(root.join("TRACKER.md"), render(&tracker)).map_err(|e| e.to_string())
}

pub fn check(root: &Path) -> Result<(), String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    for required in [
        "AGENTS.md",
        ".roles/ROLE.md",
        ".pitfall/PITFALL.md",
        "README.md",
        "design/INVARIANTS.md",
    ] {
        reference(&root, required)?;
    }
    let tracker = load(&root)?;
    let actual = fs::read_to_string(reference(&root, "TRACKER.md")?).map_err(|e| e.to_string())?;
    if actual != render(&tracker) {
        return Err("TRACKER.md drift: run miser tracker --write ROOT".into());
    }
    let mut ids = BTreeSet::new();
    for entry in fs::read_dir(root.join("experiments")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let relative = path
            .strip_prefix(&root)
            .map_err(|e| e.to_string())?
            .to_string_lossy();
        let experiment: Experiment = read(&reference(&root, &relative)?)?;
        if experiment.schema_version != 1
            || !experiment.id.starts_with("MISER-EXP-")
            || !ids.insert(experiment.id)
            || !["planned", "implemented", "measured", "rejected"]
                .contains(&experiment.status.as_str())
            || [
                &experiment.title,
                &experiment.scope,
                &experiment.baseline,
                &experiment.candidate,
            ]
            .iter()
            .any(|v| v.trim().is_empty())
            || experiment.parity.is_empty()
            || experiment.metrics.is_empty()
            || experiment.artifacts.is_empty()
            || experiment
                .parity
                .iter()
                .chain(&experiment.metrics)
                .any(|v| v.trim().is_empty())
        {
            return Err(format!("invalid experiment {}", path.display()));
        }
        if !experiment.owner_role.starts_with(".roles/") {
            return Err("experiment owner must reference .roles".into());
        }
        reference(&root, &experiment.owner_role)?;
        for artifact in experiment.artifacts {
            reference(&root, &artifact)?;
        }
    }
    if ids.is_empty() {
        return Err("no experiment specifications".into());
    }
    println!("Repository references, experiment schemas, task IDs, and generated tracker valid.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_traversal_absolute_and_missing_paths() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .canonicalize()
            .unwrap();
        for path in [
            "../Cargo.toml",
            "/Cargo.toml",
            "C:\\Cargo.toml",
            "",
            "not-present",
        ] {
            assert!(reference(&root, path).is_err(), "{path}");
        }
        assert!(reference(&root, "Cargo.toml").is_ok());
    }

    #[test]
    fn strict_schema_rejects_unknown_fields() {
        assert!(
            serde_json::from_str::<Tracker>(r#"{"schema_version":1,"tasks":[],"typo":1}"#).is_err()
        );
    }

    #[test]
    fn repository_check_rejects_drift_bad_status_duplicates_and_escaped_artifacts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("checker-fixture-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        for file in [
            "AGENTS.md",
            ".roles/ROLE.md",
            ".roles/safety.md",
            ".pitfall/PITFALL.md",
            "README.md",
            "design/INVARIANTS.md",
        ] {
            fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            fs::write(root.join(file), "fixture\n").unwrap();
        }
        fs::create_dir_all(root.join("experiments")).unwrap();
        let experiment = serde_json::json!({
            "schema_version":1,"id":"MISER-EXP-001","title":"fixture","status":"planned",
            "scope":"fixture","baseline":"a","candidate":"b","parity":["all fields"],
            "metrics":["bytes"],"artifacts":["README.md"],"owner_role":".roles/safety.md"
        });
        fs::write(
            root.join("experiments/fixture.json"),
            experiment.to_string(),
        )
        .unwrap();
        let tracker = serde_json::json!({"schema_version":1,"tasks":[{
            "id":"MISER-001","title":"fixture","status":"planned","owner_role":".roles/safety.md",
            "artifact":"README.md","acceptance":"field parity"
        }]});
        let save = |value: &serde_json::Value| {
            fs::write(root.join("tracker.json"), value.to_string()).unwrap()
        };
        save(&tracker);
        write_tracker(&root).unwrap();
        assert!(check(&root).is_ok());
        fs::write(root.join("TRACKER.md"), "drift").unwrap();
        assert!(check(&root).is_err());
        write_tracker(&root).unwrap();
        let mut invalid = tracker.clone();
        invalid["tasks"][0]["status"] = "probably-done".into();
        save(&invalid);
        assert!(check(&root).is_err());
        let mut invalid = tracker.clone();
        let duplicate = invalid["tasks"][0].clone();
        invalid["tasks"].as_array_mut().unwrap().push(duplicate);
        save(&invalid);
        assert!(check(&root).is_err());
        let mut invalid = tracker.clone();
        invalid["tasks"][0]["artifact"] = "../Cargo.toml".into();
        save(&invalid);
        assert!(check(&root).is_err());
        save(&tracker);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/passwd", root.join("escaped")).unwrap();
            let canonical = root.canonicalize().unwrap();
            assert!(reference(&canonical, "escaped").is_err());
        }
        // This fixed task-owned fixture is always below this crate's target directory.
        fs::remove_dir_all(&root).unwrap();
    }
}
