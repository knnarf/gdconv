use crate::error::ConverterError;
use crate::models::Replay;
use std::io::{Read, Write};

pub fn read<R: Read>(reader: R) -> Result<Replay, ConverterError> {
    let replay: Replay = serde_json::from_reader(reader)
        .map_err(|e| ConverterError::Json(format!("at line {}: {}", e.line(), e)))?;

    Ok(replay)
}

pub fn write<W: Write>(writer: &mut W, replay: Replay) -> Result<(), ConverterError> {
    serde_json::to_writer_pretty(writer, &replay)
        .map_err(|e| ConverterError::Json(format!("serialization failed: {}", e)))?;

    Ok(())
}
