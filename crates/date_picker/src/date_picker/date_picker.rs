use crate::{
    DRAW_WIDTH, DATE_FORMAT,
    DATE_PICKER_ID,
    PICKER_ICON_SIZE,
    svg,
};
use crate::date_picker::{
    PickerState,
    calendar::Calendar,
};

/// 日付ピッカー
pub struct DatePicker<'a> {
    id: &'a str,
    date: &'a mut jiff::civil::Date,
    selected_color: Option<egui::Color32>,
}

impl<'a> DatePicker<'a> {
    /// 日付ピッカーを初期化する
    /// * `return` - 日付ピッカー
    pub fn new(date: &'a mut jiff::civil::Date) -> Self {
        let id = DATE_PICKER_ID;
        Self {
            id,
            date,
            selected_color: None,
        }
    }

    /// 選択された日付の色を設定する
    /// * `color` - 選択された日付の色
    /// * `return` - 日付ピッカー
    #[inline]
    pub fn selected_color(mut self, color: egui::Color32) -> Self{
        self.selected_color = Some(color);
        self
    }
}

/// 日付ピッカーを描画する
impl egui::Widget for DatePicker<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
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

                        let selected_color = if let Some(selected_color) = self.selected_color {
                            selected_color
                        } else {
                            ui.visuals().selection.bg_fill
                        };

                        // 日付ピッカーを描画する
                        Calendar{
                            date: self.date,
                            button_id: id,
                            selected_color,
                        }.draw(ui)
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
