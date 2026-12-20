use crate::{state, config, solythm, ui};
use crate::ui::assets::{self, size, svg};

/// 情報を表示
/// * `ui` - UI
/// * `solythm` - ソリズム
/// * `state` - 選択している日付の状態
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    solythm: &mut solythm::Solythm,
    state: &mut state::HistoryState,
    remove_token: &mut state::RemoveToken,
) {
    let lythms = solythm.lythms().clone();
    let date = jiff::civil::Date::new(state.year, state.month, state.day)
        .expect("Failed to create date");
    let days = lythms.iter().filter(|lythm| lythm.reset_date == date).collect::<Vec<_>>();
    if days.is_empty() { return; }

    // リスト行の高さと行数を取得
    let row_height = ui.text_style_height(&egui::TextStyle::Body)
        .max(size::HISTORY_DETAIL_ICON_SIZE) + 4.0;

    let available_width = ui.available_width();
    let available_height = ui.available_height();

    ui.allocate_ui(egui::vec2(available_width, ui::HISTORY_DETAIL_HEIGHT), |ui| {
        let scroll_area = egui::ScrollArea::vertical()
            .id_salt((ui::HISTORY_DETAIL_ID, state.year, state.month, state.day))
            .auto_shrink([false; 2])
            .max_height(available_height);

        scroll_area.show_rows(
            ui, row_height, days.len(),
            |ui, _raw_range|
        {
            for (index, day) in days.iter().enumerate() {
                let (row_rect, _response) = ui.allocate_exact_size(
                    egui::vec2(available_width, row_height),
                    egui::Sense::click(),
                );

                // 削除ボタン
                let del_icon = egui::Image::new(svg::DELETE)
                    .max_height(size::HISTORY_DETAIL_ICON_SIZE);
                let del_button = egui::Button::image(del_icon)
                    .fill(assets::remove_button_color(config));

                // スコア
                let mut value = String::new();
                for _ in 0..day.score { value.push_str("■"); }

                // コンテンツの描画
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(row_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.label(day.id.to_string());
                    ui.separator();
                    ui.label(format!("{}", day.reset_date.strftime("%Y/%m/%d")));
                    ui.separator();
                    ui.label(value);

                    // 右から左に配置
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // スクロールバーとかぶるので、スペースを追加
                        ui.add_space(8.0);

                        // 削除ボタン
                        if ui.add(del_button).clicked() {
                            remove_token.open = true;
                            remove_token.id = Some(day.id);
                        }
                    });
                });

                if index < days.len() - 1 {
                    ui.separator();
                }
            }
        });
    });
}
