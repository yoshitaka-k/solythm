mod view;
mod calendar;
mod detail;

pub(crate) use view::view;
use calendar::view as calendar_view;
use detail::view as detail_view;

use crate::{lang, event, ui};
use crate::ui::assets::{size, svg};

/// 上部バーを描画する
/// * `ui` - ウィジェットのUI
/// * `pending_actions` - 処理予約されたアクション
/// * `date` - 選択している日付
fn calendar_topbar_view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
    date: &mut jiff::civil::Date,
) {
    let prev_button = ui::icon_button(ui, svg::KEYBOARD_ARROW_LEFT);
    let next_button = ui::icon_button(ui, svg::KEYBOARD_ARROW_RIGHT);

    ui.horizontal(|ui| {
        let available_width = ui.available_width();
        let today_label = egui::RichText::new(lang::current().main_history.today)
            .color(ui.visuals().text_color());

        // 今日ボタンを描画
        let response = ui.add_sized(
            size::ICON_BUTTON_SIZE,
            egui::Button::new(today_label)
        );
        if response.clicked() {
            let today = jiff::Zoned::now().date();
            *date = today;
        }

        // 余白を計算
        let today_width = response.rect.width();
        let content_width = 170.0;
        ui.add_space(((available_width - content_width) / 2.0 - today_width).max(0.0));

        // 前月ボタンを描画
        let response = ui.add(prev_button)
            .on_hover_text("Previous month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth {
                direction: event::MonthDirection::Prev
            });
        }

        // 月を表示
        let label = format!("{:04}/{:02}", date.year(), date.month());
        ui.label(egui::RichText::new(label).size(size::HISTORY_TOPBAR_TEXT_SIZE));

        // 次月ボタンを描画
        let response = ui.add(next_button)
            .on_hover_text("Next month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth {
                direction: event::MonthDirection::Next
            });
        }
    });
}
