/// 埋め込み画像を egui の ImageSource にする
/// * `uri` - 画像の URI
/// * `bytes` - 画像のバイト列
/// * `return` - egui::ImageSource<'static>
const fn bytes_source(uri: &'static str, bytes: &'static [u8]) -> egui::ImageSource<'static> {
    egui::ImageSource::Bytes {
        uri: std::borrow::Cow::Borrowed(uri),
        bytes: egui::load::Bytes::Static(bytes),
    }
}

/// 今日の日付のアイコン
pub const CALENDAR_TODAY: egui::ImageSource<'static> = bytes_source(
    "bytes://assets/svg/calendar_today.svg",
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/svg/calendar_today_24dp_E3E3E3_FILL0_wght400_GRAD0_opsz24.svg")),
);

pub const ARROW_LEFT: egui::ImageSource<'static> = bytes_source(
    "bytes://assets/svg/arrow_left.svg",
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/svg/keyboard_arrow_left_24dp_E3E3E3_FILL0_wght400_GRAD0_opsz24.svg")),
);

pub const ARROW_RIGHT: egui::ImageSource<'static> = bytes_source(
    "bytes://assets/svg/arrow_right.svg",
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/svg/keyboard_arrow_right_24dp_E3E3E3_FILL0_wght400_GRAD0_opsz24.svg")),
);
