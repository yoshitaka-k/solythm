mod date_picker;
mod calendar;
pub use date_picker::DatePicker;

use jiff::civil;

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

/// カレンダーの日付
struct Day {
    number: i8,
    current_month: bool,
    date: civil::Date,
}

/// 月の最後の日を取得する
/// * `year` - 年
/// * `month` - 月
/// * `return` - 月の最後の日
fn last_day_of_month(year: i16, month: i8) -> i8 {
    civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month()
}

fn make_calendar_days(year: i16, month: i8) -> Vec<Day> {
    let first_day = civil::Date::new(year, month, 1)
        .expect("Failed to create date");

    // カレンダーの最初の日を取得する
    // 当月の最初の日が日曜日でない場合は、前月の日を取得する
    let mut start_day = first_day;
    while start_day.weekday() != civil::Weekday::Sunday {
        start_day = start_day.yesterday().unwrap();
    }

    // カレンダーの日付を格納する場所
    let mut days = Vec::<Day>::new();

    // カレンダーの日付を進める
    while start_day < first_day
        || start_day.month() == first_day.month()
        || start_day.weekday() != civil::Weekday::Sunday
    {
        days.push(Day {
            number: start_day.day(),
            current_month: start_day.month() == first_day.month(),
            date: start_day,
        });

        // 次の日を取得する
        start_day = start_day.tomorrow().unwrap();
    }

    days
}
