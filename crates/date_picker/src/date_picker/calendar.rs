use crate::{
    DATE_DRAW_ID, CALENDAR_GRID_ID,
    TOPBAR_ICON_SIZE, DAY_BUTTON_SIZE, GRID_SPACING,
    NONE_DAY,
    WEEK_DAYS, WEEK_NAMES,
    YearRange, MonthDirection,
    svg,
};
use crate::date_picker::{
    PickerState, SelectedState, SelectedResultState,
    first_day_of_week, spacing_days, last_day_of_month,
};

/// カレンダーの状態
pub(crate) struct Calendar<'a> {
    pub date: &'a mut jiff::civil::Date,
    pub button_id: egui::Id,
}

/// カレンダーを描画する
impl Calendar<'_> {
    /// カレンダーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `return` - 保存状態と閉じ状態
    pub fn draw(&mut self,
        ui: &mut egui::Ui,
    ) -> bool {
        // 日付の状態を保存するIDを生成する
        let id = ui.make_persistent_id(DATE_DRAW_ID);

        // 日付の状態を取得する
        let mut state = ui.data_mut(|data| {
            data.get_temp::<SelectedState>(id)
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
                data.get_temp_mut_or_default::<PickerState>(self.button_id)
                    .visible = false;
            });
        }

        return selected && closed;
    }

    /// 日付ピッカーの内容を描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 選択している日付の状態
    /// * `return` - 保存状態と閉じ状態
    fn content_draw(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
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
    /// * `id` - 選択している日付の状態 ID
    /// * `state` - 選択している日付の状態
    fn calendar_draw(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
        days: Vec<i8>,
    ) {
        egui::Grid::new(CALENDAR_GRID_ID)
            .num_columns(WEEK_DAYS)
            .spacing(GRID_SPACING)
            .striped(true)
            .show(ui, |ui| {
                for week in WEEK_NAMES.iter() {
                    ui.add_sized(DAY_BUTTON_SIZE, egui::Label::new(*week));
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
    /// * `id` - 選択している日付の状態 ID
    /// * `state` - 選択している日付の状態
    fn top_bar(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
    ) {
        let prev_svg = egui::Image::new(svg::ARROW_LEFT).max_size(TOPBAR_ICON_SIZE);
        let next_svg = egui::Image::new(svg::ARROW_RIGHT).max_size(TOPBAR_ICON_SIZE);

        ui.horizontal(|ui| {
            let available_width = ui.available_width();
            let content_width = 130.0;
            ui.add_space(((available_width - content_width) / 2.0).max(0.0));

            let button = egui::Button::new(prev_svg);
            if ui.add(button).clicked() {
                self.move_month(ui, id, state, MonthDirection::Prev);
            }

            let label = format!("{}/{}/{}", state.year, state.month, state.day);
            ui.label(label);

            let button = egui::Button::new(next_svg);
            if ui.add(button).clicked() {
                self.move_month(ui, id, state, MonthDirection::Next);
            }
        });
    }

    /// 下部バーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 選択している日付の状態
    /// * `result_state` - 選択状態と閉じ状態
    fn bottom_bar(&mut self,
        ui: &mut egui::Ui,
        state: &mut SelectedState,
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

    /// 月を移動する
    /// * `state` - 選択している日付の状態
    /// * `month` - 月
    fn move_month(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
        direction: MonthDirection,
    ) {
        // 年が1未満か2050より大きい場合、何もしない
        if state.year < YearRange::Min as i16 || state.year > YearRange::Max as i16 {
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
}
