pub use serde::{Deserialize, Serialize};
pub mod ui_events;
pub use keyboard_types;
pub use ui_events::{Ime, InputEvent, TextEvent};

#[derive(Debug, Clone, Serialize, Deserialize, Copy)]
pub struct Rect {
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Copy)]
pub struct CursorChange {
    pub old_id: u64,
    pub new_id: u64,
    pub old_pos: u64,
    pub new_pos: u64,
}

/// command from core send to UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command {
    GridInsert {
        id: u64,
        pos: u64,
        content: String,
    },
    GridDelete {
        id: u64,
        pos: u64,
        len: u64,
    },
    NewFrame {
        id: u64,
        rect: Rect,
    },
    IntervalUpdate {
        id: u64,
        intervals: Vec<Interval>,
    },
    CursorChange(CursorChange),
    FocusChange(u64),
    UpdateModeline,
    UpdateWindowContent {
        wid: u64,
        content: String,
        intervals: Option<Vec<Interval>>,
    },
}

/// event from UI send to core
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    KeyInput(KeyInput),
    RequestBufferContent { buffer: u64, start: u64, len: u64 },
    RequestCursorChange(CursorChange),
    Exit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyInput {
    pub key: char,
    pub modifier: ModifiersState,
}

#[derive(Debug, Clone, Serialize, Deserialize, Copy)]
pub struct ModifiersState {
    shft: bool,
    ctrl: bool,
    meta: bool,
    supr: bool,
}

impl ModifiersState {
    pub fn new(shft: bool, ctrl: bool, meta: bool, supr: bool) -> Self {
        Self {
            shft,
            ctrl,
            meta,
            supr,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LayoutUpdate {
    pub new_layout: Vec<GridLayout>,
}

#[derive(Debug, Clone, Copy)]
pub struct GridLayout {
    pub gid: u64,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Interval {
    pub start: u64,
    pub end: u64,
    pub id: u64,
}

use std::io::Read;
use std::net::TcpStream;

pub fn parse_event(connection: &mut TcpStream, buffer: &mut [u8]) -> anyhow::Result<Command> {
    connection.read(buffer)?;
    let command = serde_json::from_slice(buffer)?;
    Ok(command)
}

pub use serde_json;
