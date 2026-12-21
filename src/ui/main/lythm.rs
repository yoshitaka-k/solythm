use date_picker::DatePicker;
use crate::{BASE_COLOR};
use crate::{state, lang, event, solythm, ui};

/// リズム画面を表示
/// * `ui` - UI
/// * `pending_actions` - 処理予約されたアクション
/// * `solythm` - リズム
/// * `lythm_state` - リズム登録画面の状態
pub(crate) fn view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
    solythm: &solythm::Solythm,
    lythm_state: &mut state::LythmState,
) {
    let spacing = ui.style().spacing.clone();

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.add_space(16.0);

        let lythm = match solythm.lythm_days() {
            Ok(lythm) => format!("{} {}", lythm, lang::current().main_lythm.days),
            Err(_) => "--".to_string(),
        };
        let label = egui::RichText::new(format!("{}\n{}", lang::current().main_lythm.lythm, lythm))
            .size(ui::MAIN_LYTHM_DAY_SIZE);
        ui.label(label);

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(16.0);

        // 日付ピッカーを描画する
        ui.add(
            DatePicker::new(&mut lythm_state.date)
                .selected_color(BASE_COLOR)
                .button_font_size(ui::MAIN_DATE_PICKER_SIZE)
                .pupup_position(egui::Pos2::new(14.0, 90.0))
        );

        ui.add_space(8.0);

        // スコアを描画する
        let label = egui::RichText::new(if lythm_state.score == 0 {
            lang::current().main_lythm.no_score.to_string()
        } else {
            format!("{}: {}", lang::current().main_lythm.score, lythm_state.score)
        }).size(ui::MAIN_SCORE_SIZE);
        ui.label(label);

        // スコアスライダーを描画する
        ui.add_sized(
            [spacing.slider_width, spacing.slider_rail_height],
            egui::Slider::new(&mut lythm_state.score, state::SCORE_RANGE).show_value(false)
        );

        ui.add_space(16.0);

        // リズムを保存するボタンを描画する
        let label = egui::RichText::new(lang::current().main_lythm.save)
            .size(ui::MAIN_SAVE_SIZE)
            .color(egui::Color32::WHITE);
        let button = egui::Button::new(label)
            .fill(BASE_COLOR);

        if ui.add_sized([120.0, 30.0], button).clicked() {
            pending_actions.push(event::EventAction::Now {
                date: lythm_state.date.to_string(),
                score: lythm_state.score,
            });
        }
    });
}
