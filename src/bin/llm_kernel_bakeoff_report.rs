use squarebit::{run_llm_kernel_bakeoff, serialize_llm_kernel_bakeoff_report, KernelBakeoffMode};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let output = arguments
        .next()
        .ok_or_else(|| {
            invalid_input(
                "usage: llm_kernel_bakeoff_report OUTPUT.txt [--quick] [--reproduce-against REPORT.txt]",
            )
        })?;
    let mut mode = KernelBakeoffMode::AcceptedFullMatrix;
    let mut reproduce_against = None;
    while let Some(argument) = arguments.next() {
        if argument == "--quick" {
            if matches!(mode, KernelBakeoffMode::QuickDiagnostic) {
                return Err(invalid_input("duplicate --quick flag").into());
            }
            mode = KernelBakeoffMode::QuickDiagnostic;
            continue;
        }
        if argument == "--reproduce-against" {
            let path = arguments.next().ok_or_else(|| {
                invalid_input(
                    "usage: llm_kernel_bakeoff_report OUTPUT.txt [--quick] [--reproduce-against REPORT.txt]",
                )
            })?;
            if reproduce_against.replace(PathBuf::from(path)).is_some() {
                return Err(invalid_input("duplicate --reproduce-against flag").into());
            }
            continue;
        }
        return Err(
            invalid_input(
                "usage: llm_kernel_bakeoff_report OUTPUT.txt [--quick] [--reproduce-against REPORT.txt]",
            )
            .into(),
        );
    }

    if matches!(mode, KernelBakeoffMode::QuickDiagnostic) && reproduce_against.is_some() {
        return Err(invalid_input(
            "--quick reports are bounded diagnostics and cannot be reproduced for admission",
        )
        .into());
    }

    if matches!(mode, KernelBakeoffMode::AcceptedFullMatrix) && cfg!(debug_assertions) {
        return Err(invalid_input(
            "llm_kernel_bakeoff_report accepted mode must be run with cargo run --release",
        )
        .into());
    }

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut report = run_llm_kernel_bakeoff(&repo_root, mode)?;
    if let Some(reference_path) = reproduce_against {
        let reference_report_text = fs::read_to_string(reference_path)?;
        report.apply_second_process_reproduction(&reference_report_text)?;
    }
    let text = serialize_llm_kernel_bakeoff_report(&report)?;
    let output_path = PathBuf::from(output);
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(output_path, text)?;
    Ok(())
}

fn invalid_input(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message.into())
}
