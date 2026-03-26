use clap::{Parser, ValueEnum};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(ValueEnum, Clone, Debug)]
#[clap(rename_all = "lower")]
pub enum OutputFormat {
    Slc,
    Json,
}

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "GD Macro Converter",
    long_about = "A tool to convert various macro formats into SLC or JSON.",
    override_usage = "gdconv.exe <INPUT> --output <OUTPUT>"
)]
pub struct Args {
    #[arg(value_name = "INPUT")]
    pub input: std::path::PathBuf,

    #[arg(short, long, value_enum)]
    pub output: OutputFormat,
}

impl OutputFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Slc => "slc",
            Self::Json => "json",
        }
    }
}

pub enum InputFormat {
    Re,
    Re3,
    Slc,
    Json,
}

impl InputFormat {
    pub fn from_ext(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "re" => Some(Self::Re),
            "re3" => Some(Self::Re3),
            "slc" => Some(Self::Slc),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

// Intermediate Representation

#[derive(Serialize, Deserialize)]
pub struct Replay {
    pub tps: f64,
    pub inputs: Vec<Event>,
}

impl Replay {
    pub fn new(tps: f64, capacity: usize) -> Self {
        Self {
            tps,
            inputs: Vec::with_capacity(capacity),
        }
    }

    pub fn add_event(&mut self, event: Event) {
        self.inputs.push(event);
    }
}

#[derive(Serialize, Deserialize)]
pub struct Event {
    pub frame: u32,
    pub button: Button,
    pub hold: bool,
    pub player: Player,
}

#[derive(Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Button {
    Jump = 1,
    Left = 2,
    Right = 3,
}

#[derive(Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum Player {
    One = 1,
    Two = 2,
}
