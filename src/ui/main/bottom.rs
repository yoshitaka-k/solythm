use crate::BASE_COLOR;
use crate::{state, lang, ui, solythm};
use crate::ui::size;
use crate::ui::assets::svg;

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
                let spacing = ui.spacing().item_spacing.x;

                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add(
                    egui::Image::new(svg::BEDTIME)
                        .tint(ui.visuals().text_color())
                        .max_size(size::BOTTOM_ICON_SIZE)
                );
                ui.spacing_mut().item_spacing.x = spacing;

                // リセット日の合計数を描画
                labeled_value(ui,
                    lang::current().main_bottom.total,
                    &solythm.len().to_string(),
                    BASE_COLOR,
                    Some(","),
                );

                // 選択されている年のリセット日の数を描画
                labeled_value(ui,
                    &format!("{}{}", state.date.year(), lang::current().main_bottom.year),
                    &solythm.year_len(state.date.year()).to_string(),
                    BASE_COLOR,
                    Some(","),
                );

                // 選択されている月のリセット日の数を描画
                labeled_value(ui,
                    &month_label(state.date.month()),
                    &solythm.month_len(state.date.year(), state.date.month()).to_string(),
                    BASE_COLOR,
                    None,
                );
            },
            |_ui| {
                // 何もしない
            }
        );
    });
}

/// 月のラベルを取得
/// * `month` - 月
/// * `return` - 月のラベル
fn month_label(month: i8) -> String {
    if lang::current().code == "ja" {
        format!("{}{}", month, lang::current().main_bottom.month)
    } else {
        solythm::month_name(month).to_string()
    }
}

/// ラベル付き値を描画
/// * `ui` - UI
/// * `label` - ラベル
/// * `value` - 値
/// * `color` - カラー
/// * `separator` - セパレータ
/// * `return` - ラベル付き値のレスポンス
fn labeled_value(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    color: egui::Color32,
    separator: Option<&str>,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(format!("{}: ", label));
        let rich_text = egui::RichText::new(value).color(color);
        ui.label(rich_text);
        if let Some(separator) = separator {
            ui.label(separator);
        }
    }).response
}
