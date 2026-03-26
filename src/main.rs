mod error;
mod formats;
mod models;

use clap::Parser;
use error::ConverterError;
use models::{Args, InputFormat, OutputFormat};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

fn main() {
    let args = Args::parse();

    if let Err(e) = handle_conversion(&args.input, args.output) {
        eprintln!("\n[ERROR] {e}");
        std::process::exit(1);
    }
}

fn handle_conversion(path: &Path, output: OutputFormat) -> Result<(), ConverterError> {
    let metadata = fs::metadata(path)?;

    if metadata.is_file() {
        process_file(path, output)?;
    } else if metadata.is_dir() {
        process_folder(path, output)?;
    } else {
        return Err(ConverterError::InvalidPath(
            "path is neither a file nor a directory".to_string(),
        ));
    }

    Ok(())
}

fn process_file(path: &Path, output: OutputFormat) -> Result<(), ConverterError> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let input_format = InputFormat::from_ext(ext)
        .ok_or_else(|| ConverterError::UnsupportedFormat(ext.to_string()))?;

    let output_dir = path.parent().unwrap_or_else(|| Path::new("."));
    convert_file(path, output_dir, input_format, &output)?;
    Ok(())
}

fn process_folder(path: &Path, output: OutputFormat) -> Result<(), ConverterError> {
    let folder_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ConverterError::InvalidPath(path.to_string_lossy().into_owned()))?;

    let output_folder_name = format!("{}_{}", folder_name, output.extension());

    let output_dir = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(output_folder_name);

    fs::create_dir_all(&output_dir)?;

    let mut success = 0;
    let mut errors = 0;
    let mut skipped = 0;

    println!("\n  Starting conversion...");
    println!("  Output: {}\n", output_dir.to_string_lossy());

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();

        if file_path.is_dir() {
            skipped += 1;
            continue;
        }

        let ext = file_path.extension().and_then(|s| s.to_str()).unwrap_or("");

        if let Some(input_format) = InputFormat::from_ext(ext) {
            match convert_file(&file_path, &output_dir, input_format, &output) {
                Ok(_) => success += 1,
                Err(e) => {
                    let raw_name = file_path.file_name().unwrap_or_default().to_string_lossy();
                    let display_name = if raw_name.len() > 30 {
                        format!("{}...", &raw_name[..27])
                    } else {
                        raw_name.into_owned()
                    };

                    eprintln!("\x1b[31m ✗  {:<30}  ->  {}\x1b[0m", display_name, e);
                    errors += 1;
                }
            }
        } else {
            skipped += 1;
        }
    }

    println!("{:-<51}", "");
    println!(
        "Success: {} | Errors: {} | Ignored: {}",
        success, errors, skipped
    );

    Ok(())
}

fn convert_file(
    input_path: &Path,
    output_dir: &Path,
    input_format: InputFormat,
    output_format: &OutputFormat,
) -> Result<(), ConverterError> {
    let input_file = File::open(input_path)?;
    let reader = BufReader::new(input_file);

    let replay = match input_format {
        InputFormat::Re => formats::re::read(reader)?,
        InputFormat::Re3 => formats::re3::read(reader)?,
        InputFormat::Slc => formats::slc::read(reader)?,
        InputFormat::Json => formats::json::read(reader)?,
    };

    let file_stem = input_path
        .file_stem()
        .ok_or_else(|| ConverterError::InvalidPath(input_path.to_string_lossy().into_owned()))?;

    let mut output_path = PathBuf::from(output_dir);
    output_path.push(file_stem);
    output_path.set_extension(output_format.extension());

    let output_file = File::create(&output_path)?;
    let mut writer = BufWriter::new(output_file);

    match output_format {
        OutputFormat::Slc => formats::slc::write(&mut writer, replay)?,
        OutputFormat::Json => formats::json::write(&mut writer, replay)?,
    }

    writer.flush()?;

    let raw_input = input_path.file_name().unwrap_or_default().to_string_lossy();
    let input_name = if raw_input.len() > 30 {
        format!("{}...", &raw_input[..27])
    } else {
        raw_input.into_owned()
    };

    let output_name = output_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    println!(" ✓  {:<30}  ->  {}", input_name, output_name);

    Ok(())
}
