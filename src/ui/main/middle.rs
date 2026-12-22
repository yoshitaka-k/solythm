use crate::{state, event, ui};
use crate::ui::main::{lythm, history};

/// 中央パネルを表示
/// * `ui` - UI
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    state: &mut state::State,
    pending_actions: &mut Vec<event::EventAction>,
) {
    let style = ui::panel_style(ui, ui::TOP_PANEL_INNER_MARGIN);

    egui::CentralPanel::default().frame(style).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = ui::MAIN_WINDOW_CENTER_SPACING;

        ui.columns(2, |column| {
            lythm::view(
                &mut column[0],
                pending_actions,
                &state.solythm,
                &mut state.main,
            );

            history::view(
                &mut column[1],
                &state.config,
                pending_actions,
                &mut state.solythm,
                &mut state.main,
                &mut state.remove_token,
            );
        });

        let rect = ui.max_rect();
        ui.painter().vline(
            rect.center().x,
            rect.y_range(),
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
    });
}
