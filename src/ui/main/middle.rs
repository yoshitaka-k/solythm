use date_picker::DatePicker;
use crate::{BASE_COLOR};
use crate::{state, event, solythm, ui};

/// 中央パネルを表示
/// * `ui` - UI
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
    solythm: &solythm::Solythm,
    date: &mut jiff::civil::Date,
    score: &mut u32,
) {
    egui::CentralPanel::default().show(ui, |ui| {
        let spacing = ui.style().spacing.clone();

        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.add_space(16.0);

            let lythm = match solythm.lythm() {
                Ok(lythm) => format!("{} days", lythm),
                Err(_) => "--".to_string(),
            };
            let label = egui::RichText::new(format!("Lythm\n{}", lythm))
                .size(ui::MAIN_LYTHM_DAY_SIZE);
            ui.label(label);

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(16.0);

            // 日付ピッカーを描画する
            ui.add(
                DatePicker::new(date)
                    .selected_color(BASE_COLOR)
                    .button_font_size(ui::MAIN_DATE_PICKER_SIZE)
            );

            ui.add_space(8.0);

            // スコアを描画する
            let label = egui::RichText::new(if *score == 0 {
                "No score".to_string()
            } else {
                format!("Score: {}", score)
            }).size(ui::MAIN_SCORE_SIZE);
            ui.label(label);

            // スコアスライダーを描画する
            ui.add_sized(
                [spacing.slider_width, spacing.slider_rail_height],
                egui::Slider::new(score, state::SCORE_RANGE).show_value(false)
            );

            ui.add_space(16.0);

            // リズムを保存するボタンを描画する
            let label = egui::RichText::new("Save Lythm")
                .size(ui::MAIN_SAVE_SIZE);
            if ui.button(label).clicked() {
                pending_actions.push(event::EventAction::Now {
                    date: date.to_string(),
                    score: *score,
                });
            }
        });
    });
}
