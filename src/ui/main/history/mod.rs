mod view;
mod calendar;
mod detail;

pub(crate) use view::view;
use calendar::view as calendar_view;
use detail::view as detail_view;

use crate::{lang, event};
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
    let prev_svg = egui::Image::new(svg::KEYBOARD_ARROW_LEFT)
        .tint(ui.visuals().text_color())
        .max_size(size::HISTORY_TOPBAR_ICON_SIZE);
    let next_svg = egui::Image::new(svg::KEYBOARD_ARROW_RIGHT)
        .tint(ui.visuals().text_color())
        .max_size(size::HISTORY_TOPBAR_ICON_SIZE);

    ui.horizontal(|ui| {
        let available_width = ui.available_width();

        let response = ui.add(egui::Button::new(lang::current().main_history.today));
        let today_width = response.rect.width();
        if response.clicked() {
            let today = jiff::Zoned::now().date();
            *date = today;
        }

        let content_width = 170.0;
        ui.add_space(((available_width - content_width) / 2.0 - today_width).max(0.0));

        let response = ui.add(egui::Button::new(prev_svg))
            .on_hover_text("Previous month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth {
                direction: event::MonthDirection::Prev
            });
        }

        let label = format!("{:04}/{:02}", date.year(), date.month());
        ui.label(egui::RichText::new(label).size(size::HISTORY_TOPBAR_TEXT_SIZE));

        let response = ui.add(egui::Button::new(next_svg))
            .on_hover_text("Next month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth {
                direction: event::MonthDirection::Next
            });
        }
    });
}
