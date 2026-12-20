use crate::{state, ui, solythm, config, event};
use crate::ui::main::history;

/// 履歴画面を表示
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    pending_actions: &mut Vec<event::EventAction>,
    solythm: &mut solythm::Solythm,
    date: &jiff::civil::Date,
    history_state: &mut state::HistoryState,
    remove_token: &mut state::RemoveToken,
) {
    let id = ui.make_persistent_id(ui::MAIN_HISTORY_ID);
    *history_state = ui.data_mut(|data| {
        data.get_temp::<state::HistoryState>(id)
    }).unwrap_or_default();

    if !history_state.setup {
        history_state.year = date.year();
        history_state.month = date.month();
        history_state.day = date.day();
        history_state.setup = true;
    }

    // 上部バーを表示
    history::calendar_topbar_view(ui, pending_actions, id, history_state);

    // カレンダーを表示
    history::calendar_view(ui, &config, id, history_state, solythm.lythms());

    ui.separator();

    // 情報を表示
    history::detail_view(
        ui,
        config,
        solythm,
        history_state,
        remove_token,
    );
}
