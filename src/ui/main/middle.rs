use date_picker::DatePicker;
use crate::BASE_COLOR;
use crate::{state, event, solythm};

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
        // 日付ピッカーを描画する
        ui.add(
            DatePicker::new(date)
                .selected_color(BASE_COLOR)
        );

        if ui.button("Now").clicked() {
            pending_actions.push(event::EventAction::Now {
                date: date.to_string(),
                score: *score,
            });
        }

        ui.label(format!("Value: {}", if *score == 0 {
            "No score".to_string()
        } else {
            score.to_string()
        }));

        ui.add(egui::Slider::new(score, state::SCORE_RANGE).show_value(false));

        let lythm = match solythm.lythm() {
            Ok(lythm) => format!("{} days", lythm),
            Err(_) => "--".to_string(),
        };
        ui.label(format!("Lythm: {}", lythm));
    });
}
