pub(crate) mod handler;
pub(crate) mod button;
pub(crate) mod input;

pub(crate) use handler::{main_handle, setting_handle};

use std::path::PathBuf;
use crate::state;

/// メインウィンドウのイベントアクション
pub(crate) enum MainAction {
    SettingOpen(Option<egui::Pos2>),
    Now { date: String, score: u32 },
    MoveMonth { direction: MonthDirection },
    RemoveRecord(u32),
}
/// 設定ウィンドウのイベントアクション
pub(crate) enum SettingAction {
    SettingClose,
    CheckForUpdate,
    ImportConfirm { path: PathBuf, mode: state::ImportMode },
    ImportExecute { mode: state::ImportMode },
    ExportExecute { path: PathBuf },
    RemoveAll,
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
