use crate::{state, config, solythm, lang};
use crate::ui::assets;

/// 情報を表示
/// * `ui` - UI
/// * `solythm` - ソリズム
/// * `state` - 選択している日付の状態
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    solythm: &mut solythm::Solythm,
    state: &mut state::SelectedState,
    remove_token: &mut state::RemoveToken,
) {
    let lythms = solythm.lythms().clone();
    let date = jiff::civil::Date::new(state.year, state.month, state.day)
        .expect("Failed to create date");
    let lythm = lythms.iter().find(|lythm| lythm.reset_date == date);
    let Some(lythm) = lythm else {
        return;
    };

    ui.label(format!("Id: {}", lythm.id));
    ui.label(format!("Reset Date: {}", lythm.reset_date.strftime("%Y/%m/%d")));
    ui.label(format!("Score: {}", lythm.score));

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let button = egui::Button::new(lang::current().main_history.remove)
            .fill(assets::remove_button_color(config));
        if ui.add(button).clicked() {
            remove_token.open = true;
            remove_token.id = Some(lythm.id);
        }
    });
}
