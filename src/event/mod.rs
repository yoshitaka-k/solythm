pub(crate) mod handler;
pub(crate) mod button;
pub(crate) mod input;

pub(crate) use handler::handle;

/// イベントアクション
pub(crate) enum EventAction {
    SettingOpen(Option<egui::Pos2>),
    SettingClose,
    CheckForUpdate,
    Now { date: String, score: u32 },
    MoveMonth { id: egui::Id, direction: i8 },
    RemoveRecord(u32),
}
