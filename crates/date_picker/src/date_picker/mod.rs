mod date_picker;
mod calendar;
pub use date_picker::DatePicker;

/// 日付ピッカーの状態
#[derive(Clone, Default)]
struct PickerState {
    visible: bool,
}

/// 選択している日付の状態
#[derive(Clone, Default)]
struct SelectedState {
    year: i16,
    month: i8,
    day: i8,
    setup: bool,
}

/// 選択している日付を閉じる時の状態
#[derive(Clone)]
struct SelectedResultState {
    selected: bool,
    closed: bool,
}

/// 月の最後の日を取得する
/// * `year` - 年
/// * `month` - 月
/// * `return` - 月の最後の日
fn last_day_of_month(year: i16, month: i8) -> i8 {
    jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month()
}

/// 指定された年月の1日の曜日を返す
///
/// 日曜始まりの曜日に対応する数値を返す
/// 0: 日曜日, 1: 月曜日, 2: 火曜日, 3: 水曜日, 4: 木曜日, 5: 金曜日, 6: 土曜日
///
/// * `year` - 年
/// * `month` - 月
/// * `return` - 曜日に対応する数値
fn first_day_of_week(year: i16, month: i8) -> i8 {
    let date = jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date");

    match_weekday(date.weekday())
}

/// 指定された年月の最後の日を返す
/// * `year` - 年
/// * `month` - 月
/// * `return` - 最後の日
fn last_day_of_week(year: i16, month: i8) -> i8 {
    let last_day = jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month();
    let date = jiff::civil::Date::new(year, month, last_day)
        .expect("Failed to create date");

    match_weekday(date.weekday())
}

/// 指定された年月の空白の日数を返す
/// * `year` - 年
/// * `month` - 月
/// * `return` - 空白の日数
fn spacing_days(year: i16, month: i8) -> i8 {
    let first_day_of_week = first_day_of_week(year, month);
    let last_day_of_week = last_day_of_week(year, month);

    // 空白の日数 = 1日の曜日 + 最後の日の曜日 - 6 (週の日数 - 1)
    (first_day_of_week + last_day_of_week - 6).max(0)
}

/// 指定された曜日に対応する数値を返す
/// * `weekday` - 曜日
/// * `return` - 曜日に対応する数値
fn match_weekday(weekday: jiff::civil::Weekday) -> i8 {
    match weekday {
        jiff::civil::Weekday::Sunday => 0,
        jiff::civil::Weekday::Monday => 1,
        jiff::civil::Weekday::Tuesday => 2,
        jiff::civil::Weekday::Wednesday => 3,
        jiff::civil::Weekday::Thursday => 4,
        jiff::civil::Weekday::Friday => 5,
        jiff::civil::Weekday::Saturday => 6,
    }
}
