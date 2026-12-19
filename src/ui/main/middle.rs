use crate::{state, event};
use crate::ui::main::{lythm, history};

/// 中央パネルを表示
/// * `ui` - UI
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    state: &mut state::State,
    pending_actions: &mut Vec<event::EventAction>,
) {
    egui::CentralPanel::default().show(ui, |ui| {
        match state.main_token.tab {
            state::MainTab::Lythm => lythm::view(ui, pending_actions,
                &state.solythm,
                &mut state.lythm_token.date,
                &mut state.lythm_token.score,
            ),
            state::MainTab::History => history::view(ui,
                &state.config,
                pending_actions,
                &mut state.solythm,
                &state.lythm_token.date,
                &mut state.history_token.selected_state,
                &mut state.remove_token,
            ),
        }
    });
}
