use crate::BASE_COLOR;
use crate::{state, ui, solythm};

/// ボトムメニューバーを描画
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
    state: &state::MainState,
    solythm: &solythm::Solythm,
) {
    let style = ui::panel_bar_style(ui, ui::BOTTOM_PANEL_INNER_MARGIN);

    // ボトムメニューバーを作成
    egui::Panel::bottom(ui::BOTTOM_PANEL_NAME).frame(style).show(ui, |ui| {
        egui::Sides::new().shrink_left().truncate().show(ui,
            |ui| {
                labeled_value(ui,
                    Some("Total days: "),
                    &solythm.len().to_string(),
                    BASE_COLOR,
                );

                ui.separator();

                labeled_value(ui,
                    Some("Month days: "),
                    &solythm.month_len(state.date.year(), state.date.month()).to_string(),
                    BASE_COLOR,
                );
            },
            |_ui| {
                // 何もしない
            }
        );
    });
}

/// ラベル付き値を描画
/// * `ui` - UI
/// * `label` - ラベル
/// * `value` - 値
/// * `color` - カラー
/// * `return` - ラベル付き値のレスポンス
fn labeled_value(
    ui: &mut egui::Ui,
    label: Option<&str>,  // filesize は None
    value: &str,
    color: egui::Color32,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if let Some(label) = label {
            ui.label(label);
        }
        let rich_text = egui::RichText::new(value).color(color);
        ui.label(rich_text);
    }).response
}
