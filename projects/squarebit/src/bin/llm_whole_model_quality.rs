use squarebit::{
    run_whole_model_quality, serialize_whole_model_quality_report, WholeModelEvaluationMode,
};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    let output = arguments.next().ok_or_else(|| {
        invalid_input("usage: llm_whole_model_quality OUTPUT.txt [--diagnostic-max-blocks COUNT]")
    })?;
    let mode = match arguments.next() {
        None => WholeModelEvaluationMode::AcceptedFullCorpus,
        Some(flag) if flag == "--diagnostic-max-blocks" => {
            let count = arguments
                .next()
                .ok_or_else(|| invalid_input("missing COUNT after --diagnostic-max-blocks"))?;
            if arguments.next().is_some() {
                return Err(invalid_input(
                    "usage: llm_whole_model_quality OUTPUT.txt [--diagnostic-max-blocks COUNT]",
                )
                .into());
            }
            WholeModelEvaluationMode::DiagnosticBoundedBlocks {
                max_complete_blocks: parse_block_count(&count)?,
            }
        }
        Some(_) => {
            return Err(invalid_input(
                "usage: llm_whole_model_quality OUTPUT.txt [--diagnostic-max-blocks COUNT]",
            )
            .into())
        }
    };

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let report = run_whole_model_quality(&repo_root, mode)?;
    let text = serialize_whole_model_quality_report(&report)?;
    let output_path = PathBuf::from(output);
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(output_path, text)?;
    Ok(())
}

fn parse_block_count(value: &std::ffi::OsStr) -> Result<usize, Box<dyn Error>> {
    value
        .to_str()
        .ok_or_else(|| invalid_input("diagnostic block count must be valid UTF-8"))?
        .parse::<usize>()
        .map_err(|error| invalid_input(format!("invalid diagnostic block count: {error}")).into())
}

fn invalid_input(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message.into())
}
