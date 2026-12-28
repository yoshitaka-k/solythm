mod generated {
    include!(concat!(env!("OUT_DIR"), "/lang_generated.rs"));
}

pub(crate) use generated::*;

/// 週の日数
const WEEK_DAYS: usize = 7;

use std::sync::RwLock;

/// 現在の言語
static CURRENT: RwLock<&'static Labels> = RwLock::new(&EN);

/// 現在の言語を返す
/// * `return` - 現在の言語
pub fn current() -> &'static Labels {
    *CURRENT.read().expect("lang lock poisoned")
}

/// 言語を設定する
/// * `code` - 設定する言語
pub fn set(code: &str) {
    let labels = LIST.iter().copied()
        .find(|label| label.code == code)
        .unwrap_or(&EN);
    *CURRENT.write().expect("Failed to write language") = labels;
}

/// 曜日の名前リストを返す
/// * `return` - 曜日の名前リスト
pub fn week_names() -> [&'static str; WEEK_DAYS] {
    let weeks = &current().week;
    [weeks.sun, weeks.mon, weeks.tue, weeks.wed, weeks.thu, weeks.fri, weeks.sat]
}

/// 月を返す
/// * `month` - 月
/// * `return` - 月
pub fn month(month: i8) -> &'static str {
    let months = &current().month;
    match month {
        1 => months.jan,
        2 => months.feb,
        3 => months.mar,
        4 => months.apr,
        5 => months.may,
        6 => months.jun,
        7 => months.jul,
        8 => months.aug,
        9 => months.sep,
        10 => months.oct,
        11 => months.nov,
        12 => months.dec,
        _ => panic!("Invalid month number: {}", month),
    }
}
