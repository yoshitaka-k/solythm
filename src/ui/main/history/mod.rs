mod view;
mod calendar;
mod detail;

pub(crate) use view::view;
use calendar::view as calendar_view;
use detail::view as detail_view;

use crate::{state, lang};
use crate::ui::assets::{size, svg};

/// 月の最後の日を取得する
/// * `year` - 年
/// * `month` - 月
/// * `return` - 月の最後の日
fn last_day_of_month(year: i16, month: i8) -> i8 {
    jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month()
}

/// 上部バーを描画する
/// * `ui` - ウィジェットのUI
/// * `id` - 選択している日付の状態 ID
/// * `state` - 選択している日付の状態
fn calendar_topbar_view(
    ui: &mut egui::Ui,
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
            move_month(ui, id, state, -1);
        }

        let label = format!("{:04}/{:02}", state.year, state.month);
        ui.label(egui::RichText::new(label).size(size::HISTORY_TOPBAR_TEXT_SIZE));

        let response = ui.add(egui::Button::new(next_svg))
            .on_hover_text("Next month");
        if response.clicked() {
            move_month(ui, id, state, 1);
        }
    });
}

/// 月を移動する
/// * `state` - 選択している日付の状態
/// * `month` - 月
fn move_month(
    ui: &mut egui::Ui,
    id: egui::Id,
    state: &mut state::SelectedState,
    direction: i8,
) {
    // 年が1未満か2050より大きい場合、何もしない
    if state.year < 2020 as i16 || state.year > 2050 as i16 {
        return;
    }

    // 月を移動する
    let month = state.month + direction as i8;

    // 月が1未満の場合、年を1減らして月を12にする
    if month < 1 {
        state.year -= 1;
        state.month = 12;

    // 月が12より大きい場合、年を1増やして月を1にする
    } else if month > 12 {
        state.year += 1;
        state.month = 1;

    // 月が1から12の場合、月を更新する
    } else {
        state.month = month;
    }

    // 日付が月の最後の日を超えている場合、日付を月の最後の日にする
    if state.day > last_day_of_month(state.year, state.month) {
        state.day = last_day_of_month(state.year, state.month);
    }

    // 日付の状態を保存する
    ui.data_mut(|data| data.insert_temp(id, state.clone()));
}
