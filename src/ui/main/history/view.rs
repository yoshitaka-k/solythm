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
    selected_state: &mut state::SelectedState,
    remove_token: &mut state::RemoveToken,
) {
    let id = ui.make_persistent_id(ui::MAIN_HISTORY_ID);
    *selected_state = ui.data_mut(|data| {
        data.get_temp::<state::SelectedState>(id)
    }).unwrap_or_default();

    if !selected_state.setup {
        selected_state.year = date.year();
        selected_state.month = date.month();
        selected_state.day = date.day();
        selected_state.setup = true;
    }

    // 上部バーを表示
    history::calendar_topbar_view(ui, pending_actions, id, selected_state);

    // カレンダーを表示
    history::calendar_view(ui, &config, id, selected_state, solythm.lythms());

    ui.separator();

    // 情報を表示
    history::detail_view(
        ui,
        config,
        solythm,
        selected_state,
        remove_token,
    );
}
