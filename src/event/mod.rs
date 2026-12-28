pub(crate) mod handler;
pub(crate) mod button;
pub(crate) mod input;

pub(crate) use handler::handle;

use crate::state;
use std::path::PathBuf;

/// イベントアクション
pub(crate) enum EventAction {
    SettingOpen(Option<egui::Pos2>),
    SettingClose,
    CheckForUpdate,
    Now { date: String, score: u32 },
    MoveMonth { direction: MonthDirection },
    RemoveRecord(u32),
    RemoveAll,
    Import { path: PathBuf, mode: state::ImportMode },
}

/// 月を移動する方向
pub(crate) enum MonthDirection {
    Prev,
    Next,
}
impl MonthDirection {
    fn offset(&self) -> i32 {
        match self {
            MonthDirection::Prev => -1,
            MonthDirection::Next => 1,
        }
    }
}
