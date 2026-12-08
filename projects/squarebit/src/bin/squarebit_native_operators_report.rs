use squarebit::{
    generate_squarebit_native_operator_reference_report, serialize_squarebit_native_operator_report,
};
use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let output = parse_output_path()?;
    let report = generate_squarebit_native_operator_reference_report()?;
    let text = serialize_squarebit_native_operator_report(&report)?;
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, text)?;
    println!("{}", output.display());
    Ok(())
}

fn parse_output_path() -> Result<PathBuf, io::Error> {
    let mut arguments = env::args().skip(1);
    let output = arguments.next().unwrap_or_else(|| {
        "target/research/squarebit-native-operators/synthetic-operator-report.txt".to_owned()
    });
    if arguments.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: squarebit_native_operators_report [OUTPUT.txt]",
        ));
    }
    Ok(Path::new(&output).to_path_buf())
}
