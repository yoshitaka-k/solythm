mod view;
mod calendar;
mod detail;

pub(crate) use view::view;
use calendar::view as calendar_view;
use detail::view as detail_view;

use crate::{state, lang, event};
use crate::ui::assets::{size, svg};

/// 上部バーを描画する
/// * `ui` - ウィジェットのUI
/// * `pending_actions` - 処理予約されたアクション
/// * `id` - 日付の状態 ID
/// * `state` - 選択している日付の状態
fn calendar_topbar_view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
    id: egui::Id,
    state: &mut state::SelectedState,
) {
    let prev_svg = egui::Image::new(svg::KEYBOARD_ARROW_LEFT).max_size(size::HISTORY_TOPBAR_ICON_SIZE);
    let next_svg = egui::Image::new(svg::KEYBOARD_ARROW_RIGHT).max_size(size::HISTORY_TOPBAR_ICON_SIZE);

    ui.horizontal(|ui| {
        let available_width = ui.available_width();

        let response = ui.add(egui::Button::new(lang::current().main_history.today));
        let today_width = response.rect.width();
        if response.clicked() {
            let today = jiff::Zoned::now().date();
            state.year = today.year();
            state.month = today.month();
            state.day = today.day();
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        let content_width = 142.0;
        ui.add_space(((available_width - content_width) / 2.0 - today_width).max(0.0));

        let response = ui.add(egui::Button::new(prev_svg))
            .on_hover_text("Previous month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth { id, direction: -1 });
        }

        let label = format!("{:04}/{:02}", state.year, state.month);
        ui.label(egui::RichText::new(label).size(size::HISTORY_TOPBAR_TEXT_SIZE));

        let response = ui.add(egui::Button::new(next_svg))
            .on_hover_text("Next month");
        if response.clicked() {
            pending_actions.push(event::EventAction::MoveMonth { id, direction: 1 });
        }
    });
}
