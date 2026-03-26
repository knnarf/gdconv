use crate::error::ConverterError;
use crate::models::{Button, Event, Player, Replay};
use std::io::{self, Read, Seek, SeekFrom};

pub fn read_input_event<R: Read>(reader: &mut R) -> io::Result<Event> {
    let mut b1 = [0u8; 1];
    let mut b4 = [0u8; 4];
    let mut pad = [0u8; 3];

    reader.read_exact(&mut b4)?;
    let frame = u32::from_le_bytes(b4);
    reader.read_exact(&mut b1)?;
    let hold = b1[0] != 0;
    reader.read_exact(&mut pad)?;

    reader.read_exact(&mut b4)?;
    let raw_button = i32::from_le_bytes(b4);
    let button = match raw_button {
        2 => Button::Left,
        3 => Button::Right,
        _ => Button::Jump,
    };

    reader.read_exact(&mut b1)?;
    let player = if b1[0] != 0 { Player::One } else { Player::Two };
    reader.read_exact(&mut pad)?;

    Ok(Event {
        frame,
        button,
        hold,
        player,
    })
}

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
    let total_physics = u32::from_le_bytes(b4);
    reader.read_exact(&mut b4)?;
    let total_inputs = u32::from_le_bytes(b4);

    let physics_to_skip = total_physics as u64 * 32;
    reader
        .seek(SeekFrom::Current(physics_to_skip as i64))
        .map_err(|_| ConverterError::CorruptFile("unexpected end of file".into()))?;

    let mut replay = Replay::new(tps as f64, total_inputs as usize);

    for _ in 0..total_inputs {
        let event = read_input_event(&mut reader)
            .map_err(|_| ConverterError::CorruptFile("invalid input data".into()))?;
        replay.add_event(event);
    }

    // v1 is already sorted, but for security reasons we maintain the sorting.
    replay.inputs.sort_by_key(|a| a.frame);

    Ok(replay)
}
