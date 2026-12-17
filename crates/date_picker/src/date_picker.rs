use crate::{
    DRAW_WIDTH, DATE_FORMAT,
    DATE_PICKER_ID, DATE_DRAW_ID, CALENDAR_GRID_ID,
    PICKER_ICON_SIZE, TOPBAR_ICON_SIZE, DAY_BUTTON_SIZE, GRID_SPACING,
    NONE_DAY, WEEK_DAYS,
    first_day_of_week, spacing_days, week_names, last_day_of_month,
    svg,
};

/// 日付ピッカーの状態
#[derive(Clone, Default)]
struct PickerState {
    visible: bool,
}

/// 日付の状態
#[derive(Clone, Default)]
struct DateState {
    year: i16,
    month: i8,
    day: i8,
    setup: bool,
}

/// 選択の状態
#[derive(Clone)]
struct SelectedResultState {
    selected: bool,
    closed: bool,
}

/// カレンダーのイベント
enum CalendarEvent {
    PrevMonth,
    NextMonth,
}

/// 日付ピッカー
pub struct DatePicker<'a> {
    id: &'a str,
    date: &'a mut jiff::civil::Date,
}

impl<'a> DatePicker<'a> {
    /// 日付ピッカーを初期化する
    /// * `return` - 日付ピッカー
    pub fn new(date: &'a mut jiff::civil::Date) -> Self {
        let id = DATE_PICKER_ID;
        Self {
            id,
            date,
        }
    }
}

/// 日付ピッカーを描画する
impl egui::Widget for DatePicker<'_> {
    fn ui(mut self, ui: &mut egui::Ui) -> egui::Response {
        // SVG ローダーをインストールする
        egui_extras::install_image_loaders(ui.ctx());

        // 日付ピッカーの状態を保存するIDを生成する
        let id = ui.make_persistent_id(self.id);

        // 日付ピッカーの状態を取得する
        let mut state = ui.data_mut(|data| {
            data.get_temp::<PickerState>(id)
        }).unwrap_or_default();

        // ボタンのラベルとアイコンを生成する
        let label = format!("{}", self.date.strftime(DATE_FORMAT));
        let icon = egui::Image::new(svg::CALENDAR_TODAY).max_size(PICKER_ICON_SIZE);


        // 日付ピッカーの表示ボタンを生成する
        let button = egui::Button::new((icon, label))
            .image_tint_follows_text_color(true);
        let mut response = ui.add(button);

        // ボタンがクリックされた場合、表示状態を更新する
        if response.clicked() {
            state.visible = true;
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        // 表示状態がtrueの場合、日付ピッカーを描画する
        if state.visible {
            let width = DRAW_WIDTH;
            let pos = response.rect.left_bottom();

            let egui::InnerResponse {
                inner: selected,
                response: area_response,
            } = egui::Area::new(id)
                .fixed_pos(pos)
                .kind(egui::UiKind::Picker)
                .order(egui::Order::Foreground)
                .show(ui, |ui| {
                    let frame = egui::Frame::popup(ui.style());
                    frame.show(ui, |ui| {
                        ui.set_min_width(width);
                        ui.set_max_width(width);

                        // 日付ピッカーを描画する
                        self.draw(ui, id)
                    }).inner
                });

            // 日付が選択された場合、ボタンを変更する
            if selected {
                response.mark_changed();
            }

            // 日付ピッカーが閉じられた場合、表示状態を更新する
            let any_popup_open = ui.any_popup_open();
            if !response.clicked()
                && !any_popup_open
                && area_response.clicked_elsewhere()
            {
                state.visible = false;
                ui.data_mut(|data| data.insert_temp(id, state.clone()));
            }
        }

        response
    }
}

/// 日付ピッカーを描画する
impl DatePicker<'_> {
    /// 日付ピッカーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `button_id` - ボタンのID
    /// * `return` - 保存状態と閉じ状態
    fn draw(&mut self,
        ui: &mut egui::Ui,
        button_id: egui::Id,
    ) -> bool {
        // 日付の状態を保存するIDを生成する
        let id = ui.make_persistent_id(DATE_DRAW_ID);

        // 日付の状態を取得する
        let mut state = ui.data_mut(|data| {
            data.get_temp::<DateState>(id)
        }).unwrap_or_default();

        // 日付の状態を初期化する
        if !state.setup {
            state.year = self.date.year();
            state.month = self.date.month();
            state.day = self.date.day();
            state.setup = true;

            // 日付の状態を保存する
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        // 日付ピッカーの内容を描画する
        let (selected, closed) = self.content_draw(ui, id, &mut state);

        // 日付ピッカーが閉じられた場合、表示状態を更新する
        if closed {
            state.setup = false;
            ui.data_mut(|data| {
                data.insert_temp(id, state.clone());
                data.get_temp_mut_or_default::<PickerState>(button_id)
                    .visible = false;
            });
        }

        return selected && closed;
    }

    /// 日付ピッカーの内容を描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 日付の状態
    /// * `return` - 保存状態と閉じ状態
    fn content_draw(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut DateState,
    ) -> (bool, bool) {
        // 選択状態と閉じ状態を初期化する
        let mut result_state = SelectedResultState {
            selected: false,
            closed: false,
        };

        // カレンダーの最初の曜日を生成する
        let first_day_of_week = first_day_of_week(state.year, state.month);
        // カレンダーの最後の日を生成する
        let last_day = last_day_of_month(state.year, state.month);
        // カレンダーの空白の日数を生成する
        let spacing_days = spacing_days(state.year, state.month);

        // カレンダーの日付を生成する
        let mut week_count = 0;
        let mut day_count = 0;
        let mut days = Vec::new();
        while day_count < last_day {
            if week_count < first_day_of_week {
                week_count += 1;
                days.push(NONE_DAY);
            } else {
                day_count += 1;
                days.push(day_count);
            }
        }

        // カレンダーの最後の日を生成する
        let max_days = day_count + spacing_days;
        while days.len() < max_days as usize {
            days.push(NONE_DAY);
        }

        // 上部バーを描画する
        self.top_bar(ui, id, state);

        ui.separator();

        // カレンダーを描画する
        self.calendar_draw(ui, id, state, days);

        ui.separator();

        // 下部バーを描画する
        self.bottom_bar(ui, state, &mut result_state);

        // 選択状態と閉じ状態を返す
        (result_state.selected, result_state.closed)
    }

    /// カレンダーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `id` - 日付の状態 ID
    /// * `state` - 日付の状態
    fn calendar_draw(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut DateState,
        days: Vec<i8>,
    ) {
        egui::Grid::new(CALENDAR_GRID_ID)
            .num_columns(WEEK_DAYS)
            .spacing(GRID_SPACING)
            .striped(true)
            .show(ui, |ui| {
                for week in week_names() {
                    ui.add_sized(DAY_BUTTON_SIZE, egui::Label::new(week));
                }
                ui.end_row();

                for (index, day) in days.iter().enumerate() {
                    let day_str = if *day == NONE_DAY {
                        "".to_string()
                    } else if *day == state.day {
                        format!("[{}]", day)
                    } else {
                        format!("{}", day)
                    };

                    if day_str.is_empty() {
                        ui.add_sized(DAY_BUTTON_SIZE, egui::Label::new(day_str));
                    } else {
                        if ui.add_sized(DAY_BUTTON_SIZE, egui::Button::new(day_str)).clicked() {
                            state.day = *day;
                            ui.data_mut(|data| data.insert_temp(id, state.clone()));
                        }
                    }

                    if (index + 1) % WEEK_DAYS == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    /// 上部バーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `id` - 日付の状態 ID
    /// * `state` - 日付の状態
    fn top_bar(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut DateState,
    ) {
        let prev_svg = egui::Image::new(svg::ARROW_LEFT).max_size(TOPBAR_ICON_SIZE);
        let next_svg = egui::Image::new(svg::ARROW_RIGHT).max_size(TOPBAR_ICON_SIZE);

        ui.horizontal(|ui| {
            let available_width = ui.available_width();
            let content_width = 130.0;
            ui.add_space(((available_width - content_width) / 2.0).max(0.0));

            let button = egui::Button::new(prev_svg);
            if ui.add(button).clicked() {
                if state.month == 1 {
                    state.year -= 1;
                    state.month = 12;
                    if state.day > last_day_of_month(state.year, state.month) {
                        state.day = last_day_of_month(state.year, state.month);
                    }
                } else {
                    state.month -= 1;
                    if state.day > last_day_of_month(state.year, state.month) {
                        state.day = last_day_of_month(state.year, state.month);
                    }
                }
                ui.data_mut(|data| data.insert_temp(id, state.clone()));
            }

            let label = format!("{}/{}/{}", state.year, state.month, state.day);
            ui.label(label);

            let button = egui::Button::new(next_svg);
            if ui.add(button).clicked() {
                if state.month == 12 {
                    state.year += 1;
                    state.month = 1;
                    if state.day > last_day_of_month(state.year, state.month) {
                        state.day = last_day_of_month(state.year, state.month);
                    }
                } else {
                    state.month += 1;
                    if state.day > last_day_of_month(state.year, state.month) {
                        state.day = last_day_of_month(state.year, state.month);
                    }
                }
                ui.data_mut(|data| data.insert_temp(id, state.clone()));
            }
        });
    }

    /// 下部バーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 日付の状態
    /// * `result_state` - 選択状態と閉じ状態
    fn bottom_bar(&mut self,
        ui: &mut egui::Ui,
        state: &mut DateState,
        result_state: &mut SelectedResultState,
    ) {
        ui.horizontal(|ui| {
            let available_width = ui.available_width();
            let content_width = 60.0;
            ui.add_space((available_width - content_width).max(0.0));

            // 選択ボタンがクリックされた場合、選択状態を更新する
            if ui.button("Selected").clicked() {
                // 日付を更新する
                *self.date = jiff::civil::Date::new(
                    state.year,
                    state.month,
                    state.day,
                ).expect("Failed to create date");

                result_state.selected = true;
                result_state.closed = true;
            }
        });
    }
}
