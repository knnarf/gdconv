use crate::error::ConverterError;
use crate::models::{Button, Event, Player, Replay};
use slc_oxide::{InputData, PlayerInput, Replay as SlcReplay};
use std::io::{Read, Seek, Write};

pub fn read<R: Read + Seek>(mut reader: R) -> Result<Replay, ConverterError> {
    let slc_replay = SlcReplay::<()>::read(&mut reader)?;
    let mut replay = Replay::new(slc_replay.tps, slc_replay.inputs.len());

    for input in slc_replay.inputs {
        let p_input = match input.data {
            InputData::Player(extract_data) => extract_data,
            _ => continue,
        };

        let button = match p_input.button {
            1 => Button::Jump,
            2 => Button::Left,
            3 => Button::Right,
            _ => continue,
        };

        let player = if p_input.player_2 {
            Player::Two
        } else {
            Player::One
        };

        replay.add_event(Event {
            frame: input.frame as u32,
            button,
            hold: p_input.hold,
            player,
        });
    }

    Ok(replay)
}

pub fn write<W: Write + Seek>(writer: &mut W, replay: Replay) -> Result<(), ConverterError> {
    let mut slc_replay = SlcReplay::<()>::new(replay.tps, ());

    for event in replay.inputs {
        let button_id = match event.button {
            Button::Jump => 1,
            Button::Left => 2,
            Button::Right => 3,
        };

        let data = InputData::Player(PlayerInput {
            button: button_id,
            hold: event.hold,
            player_2: matches!(event.player, Player::Two),
        });

        slc_replay.add_input(event.frame as u64, data);
    }

    slc_replay.write_v3(writer)?;

    Ok(())
}
