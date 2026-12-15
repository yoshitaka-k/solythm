use crate::event;

/// 中央パネルを表示
/// * `ui` - UI
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
    score: &mut u32,
) {
    egui::CentralPanel::default().show(ui, |ui| {
        if ui.button("Now").clicked() {
            pending_actions.push(event::EventAction::Now {
                date: chrono::Local::now().to_string(),
                score: *score,
            });
        }

        ui.label(format!("Value: {}", if *score == 0 {
            "No score".to_string()
        } else {
            score.to_string()
        }));

        ui.add(egui::Slider::new(score, 0..=5).show_value(false));
    });
}
