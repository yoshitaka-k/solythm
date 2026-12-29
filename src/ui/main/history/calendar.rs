use crate::BASE_COLOR;
use crate::{config, lang, solythm, ui};
use crate::ui::assets;

/// 日付ボタンのスタイル
#[derive(Clone, Copy)]
enum DayButtonStatus {
    /// 通常の日付ボタン
    Normal,
    /// 選択された日付ボタン
    SelectedNormal,
    /// リセット日の日付ボタン
    Lythm,
    /// 選択されたリセット日の日付ボタン
    SelectedLythm,
    /// 選択されている年月でない背景色を設定
    NoCurrentMonth,
    /// 選択されている年月でないリセット日の背景色を設定
    NoCurrentMonthLythm,
}

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    date: &mut jiff::civil::Date,
    solythm: &solythm::Solythm,
) {
    let days = solythm::make_calendar_days(date.year(), date.month());

    let grid = egui::Grid::new(ui::CALENDAR_GRID_ID)
        .num_columns(ui::WEEK_DAYS)
        .spacing(ui::GRID_SPACING)
        .striped(true);

    grid.show(ui, |ui| {
        for week in lang::week_names().iter() {
            ui.add_sized(
                ui::DAY_BUTTON_SIZE,
                egui::Label::new(*week)
            );
        }
        ui.end_row();

        for (index, day) in days.iter().enumerate() {
            let response = day_button_style(ui, &config, day, date, &solythm);

            // 日付ボタンがクリックされた場合、日付を更新する
            if response.clicked() {
                *date = day.date;
            }

            // 週の終わりに行を終了する
            if (index + 1) % ui::WEEK_DAYS == 0 {
                ui.end_row();
            }
        }
    });
}

/// 日付ボタンのスタイルを設定する
/// * `ui` - UI
/// * `state` - 選択している日付の状態
/// * `day` - 日付
/// * `date` - 選択している日付
/// * `solythm` - リセット日の一覧
/// * `return` - 日付ボタンのレスポンス
fn day_button_style(
    ui: &mut egui::Ui,
    config: &config::Config,
    day: &solythm::DayState,
    date: &mut jiff::civil::Date,
    solythm: &solythm::Solythm,
) -> egui::Response {
    let button_status = button_style_status(day, date, solythm);

    // 日付ボタンのラベルを設定する
    let label = day_button_label(ui, config, button_status, day.number);
    // 日付ボタンを作成する
    let button = day_button(config, button_status, label);

    // 日付ボタンを描画する
    let response = ui.add_sized(ui::DAY_BUTTON_SIZE, button);

    // 選択された日付ボタンのストロークを描画する
    let stroke_rect = response.rect.shrink(1.5);
    let stroke_color = assets::day_button_stroke_color(config)
        .lerp_to_gamma(assets::day_button_fill_color(config), 0.5);
    match button_status {
        DayButtonStatus::SelectedNormal => {
            ui.painter().rect_stroke(
                stroke_rect,
                egui::CornerRadius::same(1),
                egui::Stroke::new(1.0, stroke_color),
                egui::StrokeKind::Inside,
            );
        }
        DayButtonStatus::SelectedLythm => {
            ui.painter().rect_stroke(
                stroke_rect,
                egui::CornerRadius::same(1),
                egui::Stroke::new(1.0, stroke_color),
                egui::StrokeKind::Inside,
            );
        }
        _ => ()
    }

    response
}

/// 日付ボタンのラベルを設定する
/// * `config` - 設定
/// * `day` - 日付
/// * `style` - 日付ボタンのスタイル
/// * `return` - 日付ボタンのラベル
fn day_button_label(
    ui: &mut egui::Ui,
    config: &config::Config,
    button_status: DayButtonStatus,
    number: i8,
) -> egui::RichText {
    match button_status {
        DayButtonStatus::Normal => {
            egui::RichText::new(format!("{}", number))
                .color(ui.visuals().text_color())
        },
        DayButtonStatus::SelectedNormal => {
            egui::RichText::new(format!("{}", number))
                .color(assets::day_button_text_color(config))
        },
        DayButtonStatus::Lythm => {
            egui::RichText::new(format!("{}", number))
                .color(ui.visuals().text_color())
        },
        DayButtonStatus::SelectedLythm => {
            egui::RichText::new(format!("{}", number))
                .color(assets::day_button_text_color(config))
        },
        DayButtonStatus::NoCurrentMonth => {
            egui::RichText::new(format!("{}", number))
                .color(ui.visuals().weak_text_color())
        },
        DayButtonStatus::NoCurrentMonthLythm => {
            egui::RichText::new(format!("{}", number))
                .color(ui.visuals().weak_text_color())
        },
    }
}

/// 日付ボタンを作成する
/// * `config` - 設定
/// * `button_status` - 日付ボタンのスタイル
/// * `label` - 日付ボタンのラベル
/// * `return` - 日付ボタン
fn day_button(
    config: &config::Config,
    button_status: DayButtonStatus,
    label: egui::RichText,
) -> egui::Button<'_> {
    let fill_color = assets::day_button_fill_color(config);
    match button_status {
        // 通常の日付ボタン
        DayButtonStatus::Normal => {
            egui::Button::new(label)
                .fill(egui::Color32::TRANSPARENT)
        },
        // 選択された日付ボタン
        DayButtonStatus::SelectedNormal => {
            egui::Button::new(label)
                .fill(egui::Color32::TRANSPARENT)
                .stroke(egui::Stroke::new(1.0, BASE_COLOR))
        },
        // リセット日の日付ボタン
        DayButtonStatus::Lythm => {
            egui::Button::new(label)
                .fill(fill_color)
        },
        // 選択されたリセット日の日付ボタン
        DayButtonStatus::SelectedLythm => {
            egui::Button::new(label)
                .fill(fill_color)
                .stroke(egui::Stroke::new(1.0, BASE_COLOR))
        },
        // 選択されている年月でない背景色を設定
        DayButtonStatus::NoCurrentMonth => {
            egui::Button::new(label)
                .fill(egui::Color32::TRANSPARENT)
        },
        // 選択されている年月でないリセット日の背景色を設定
        DayButtonStatus::NoCurrentMonthLythm => {
            egui::Button::new(label)
                .fill(fill_color.lerp_to_gamma(assets::panel_color(config), 0.5))
        },
    }
}

/// 日付ボタンのスタイルを設定する
/// * `day` - 日付
/// * `date` - 選択している日付
/// * `solythm` - リセット日の一覧
/// * `return` - 日付ボタンのスタイル
fn button_style_status(
    day: &solythm::DayState,
    date: &jiff::civil::Date,
    solythm: &solythm::Solythm
) -> DayButtonStatus {
    // 選択されている年月でない場合
    if !day.current_month {
        if solythm.is_lythm_date(&day.date) {
            DayButtonStatus::NoCurrentMonthLythm
        } else {
            DayButtonStatus::NoCurrentMonth
        }
    }
    // 選択された年月の場合
    else if solythm.is_lythm_date(&day.date) {
        if day.date == *date {
            DayButtonStatus::SelectedLythm
        } else {
            DayButtonStatus::Lythm
        }
    } else {
        if day.date == *date {
            DayButtonStatus::SelectedNormal
        } else {
            DayButtonStatus::Normal
        }
    }
}
