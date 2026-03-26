use super::re::read_input_event;
use crate::error::ConverterError;
use crate::models::Replay;
use std::io::{Read, Seek, SeekFrom};

// read_input_event function is the same as in version 1; the structure of an input is the same.
pub fn read<R: Read + Seek>(mut reader: R) -> Result<Replay, ConverterError> {
    let mut b4 = [0u8; 4];

    reader.read_exact(&mut b4)?;
    let tps = f32::from_le_bytes(b4);

    if tps <= 0.0 {
        return Err(ConverterError::CorruptFile(format!(
            "invalid TPS, found {tps}"
        )));
    }

    reader.read_exact(&mut b4)?;
    let p1_physics_qty = u32::from_le_bytes(b4);
    reader.read_exact(&mut b4)?;
    let p2_physics_qty = u32::from_le_bytes(b4);
    reader.read_exact(&mut b4)?;
    let p1_inputs_qty = u32::from_le_bytes(b4);
    reader.read_exact(&mut b4)?;
    let p2_inputs_qty = u32::from_le_bytes(b4);

    let physics_to_skip = (p1_physics_qty as u64 + p2_physics_qty as u64) * 32;
    reader
        .seek(SeekFrom::Current(physics_to_skip as i64))
        .map_err(|_| ConverterError::CorruptFile("unexpected end of file".into()))?;

    let total_inputs = p1_inputs_qty + p2_inputs_qty;
    let mut replay = Replay::new(tps as f64, total_inputs as usize);

    for _ in 0..p1_inputs_qty {
        let event = read_input_event(&mut reader)
            .map_err(|_| ConverterError::CorruptFile("invalid input data".into()))?;
        replay.add_event(event);
    }

    for _ in 0..p2_inputs_qty {
        let event = read_input_event(&mut reader)
            .map_err(|_| ConverterError::CorruptFile("invalid input data".into()))?;
        replay.add_event(event);
    }

    replay.inputs.sort_by_key(|a| a.frame);

    Ok(replay)
}
