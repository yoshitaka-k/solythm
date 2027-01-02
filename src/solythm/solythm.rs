use std::path::Path;
use crate::{state, config, error, model};

#[derive(Default)]
pub(crate) struct Import {
    dates: Vec<jiff::civil::Date>,
    length: usize,
}

/// エクスポート
#[derive(Default)]
pub(crate) struct Export {
    length: usize,
}

/// Solythm を管理する構造体
pub(crate) struct Solythm {
    db: model::Solythms,
    today: jiff::civil::Date,
    lythms: Vec<model::Solythm>,
    import: Import,
    export: Export,
}

impl Solythm {
    /// 新しい Solythm を作成
    /// * `return` - Solythm のインスタンス
    pub fn new() -> Self {
        let db = model::Solythms::new();
        let lythms = db.get_all().unwrap_or_default();
        Self {
            db,
            today: jiff::Zoned::now().date(),
            lythms,
            import: Import::default(),
            export: Export::default(),
        }
    }

    /// リセット日と気持ちよさ指数の一覧を取得
    /// * `return` - リセット日と気持ちよさ指数の一覧
    pub fn lythms(&self) -> &Vec<model::Solythm> {
        &self.lythms
    }

    /// リセット日の数を取得
    /// * `return` - リセット日の数
    pub fn len(&self) -> usize {
        self.lythms.len()
    }

    /// 指定した年月のリセット日の数を取得
    /// * `year` - 年
    /// * `month` - 月
    /// * `return` - 指定した年月のリセット日の数
    pub fn month_len(&self, year: i16, month: i8) -> usize {
        self.lythms.iter().filter(|lythm| {
            lythm.reset_date.year() == year
            && lythm.reset_date.month() == month
        }).count()
    }

    /// 指定した年のリセット日の数を取得
    /// * `year` - 年
    /// * `return` - 指定した年のリセット日の数
    pub fn year_len(&self, year: i16) -> usize {
        self.lythms.iter().filter(|lythm| {
            lythm.reset_date.year() == year
        }).count()
    }

    /// インポート対象の数を取得
    /// * `return` - インポート対象の数
    pub fn imports_len(&self) -> usize {
        self.import.length
    }

    /// エクスポート対象の数を取得
    /// * `return` - エクスポート対象の数
    pub fn exports_len(&self) -> usize {
        self.export.length
    }

    /// 指定した日付がリセット日かどうかを取得
    /// * `date` - 日付
    /// * `return` - リセット日かどうか
    pub fn is_lythm_date(&self, date: &jiff::civil::Date) -> bool {
        self.lythms.iter().any(|lythm| lythm.reset_date == *date)
    }

    /// リセット日と気持ちよさ指数を保存
    /// * `date` - リセット日
    /// * `score` - 気持ちよさ指数
    /// * `return` - 成功したかどうか
    pub fn save(&mut self,
        date: &String,
        score: u32,
    ) -> error::Result<bool> {
        let result = self.db.save(date, score).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;
        if result { self.reload()?; }
        Ok(result)
    }

    /// リセット日と気持ちよさ指数を削除
    /// * `id` - リセット日と気持ちよさ指数の ID
    /// * `return` - 成功したかどうか
    pub fn remove(&mut self, id: u32) -> error::Result<bool> {
        let result = self.db.delete_by_id(id).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;
        if result { self.reload()?; }
        Ok(result)
    }

    /// すべてのデータを削除
    /// * `return` - 成功したかどうか
    pub fn remove_all(&mut self) -> error::Result<bool> {
        let result = self.db.delete_all().map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;
        if result { self.reload()?; }
        Ok(result)
    }

    /// リセット日と気持ちよさ指数を再読み込み
    /// * `return` - 成功したかどうか
    pub fn reload(&mut self) -> error::Result<bool> {
        self.lythms = self.db.get_all().map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;
        Ok(true)
    }

    /// オナ禁日数を取得
    /// * `return` - オナ禁日数
    pub fn lythm_days(&self) -> error::Result<u32> {
        let solythm = self.lythms.first().ok_or(
            error::SolythmError::database_error("No record found".to_string())
        )?;

        // オナ禁日数を計算
        let lythm_days = (self.today - solythm.reset_date).get_days().max(0) as u32;

        Ok(lythm_days)
    }

    /// インポートを行う
    /// * `path` - インポートパス
    /// * `mode` - インポート方式
    /// * `return` - 成功したかどうか
    pub fn import_confirm(&mut self,
        config: &config::Config,
        path: &Path,
        mode: &state::ImportMode,
    ) -> error::Result<()> {
        self.import = Import::default();

        let mut icalendar = icalendar::ICalendar::from_path(path.to_path_buf());
        let events = icalendar.parse();
        for event in events {
            // 取り込み対象のタイトルと一致しない場合はスキップ
            if *config.summary() != event.summary() {
                continue;
            }

            // 日付をパース
            let date: jiff::civil::Date = match (
                event.start().value().len(),
                event.start().value().ends_with("Z"),
            ) {
                // 日付の形式が 8 桁（20261206）の場合は日付として取得
                (8, false) => parse_date(event.start().value())?,
                // 日付の形式が 15 桁（20261206T160000）の場合はローカル日時として取得
                (15, false) => parse_datetime(event.start().value(), event.start().timezone())?,
                // 日付の形式が 16 桁（20261206T160000Z）の場合はUTC日時として取得
                (16, true) => parse_datetime_utc(event.start().value())?,
                // 日付の形式が不正な場合はスキップ
                _ => continue,
            };

            // インポート方式が追加の場合は日付がすでに存在するかどうかをチェック
            if *mode == state::ImportMode::Append
                && self.lythms.iter().any(|lythm| lythm.reset_date == date)
            {
                continue;
            }

            // 取り込み対象を追加
            self.import.dates.push(date);
        }

        self.import.length = self.import.dates.len();

        Ok(())
    }

    /// インポートを実行する
    /// * `mode` - インポート方式
    /// * `return` - 成功したかどうか
    pub fn import_execute(&mut self,
        mode: &state::ImportMode,
    ) -> error::Result<bool> {
        // 取り込み対象がない場合は何もしない
        if self.import.dates.is_empty() {
            return Ok(false);
        }

        // インポート方式が置換の場合はすべてのデータを削除
        if *mode == state::ImportMode::Replace {
            self.remove_all()?;
        }

        // 取り込み対象がある場合は保存を行う
        let imports = std::mem::take(&mut self.import.dates);
        for date in imports {
            self.db.save(&date.to_string(), state::DEFAULT_SCORE).map_err(|e| {
                if let Err(e) = self.reload() {
                    log::error!("Failed to reload solythm: {}", e);
                }
                log::error!("Failed to save solythm: {}", e);
                error::SolythmError::database_error(e.to_string())
            })?;
        }

        // 再読み込み
        self.reload()?;

        Ok(true)
    }

    /// エクスポートを実行する
    /// * `config` - 設定
    /// * `path` - エクスポートパス
    /// * `return` - 成功したかどうか
    pub fn export_execute(&mut self,
        config: &config::Config,
        path: &Path,
    ) -> error::Result<bool> {
        self.export = Export::default();

        let author = env!("CARGO_PKG_AUTHORS");
        let app_name = env!("CARGO_PKG_NAME");

        let now = jiff::Timestamp::now();
        let dtstamp = now.strftime("%Y%m%dT%H%M%SZ").to_string();

        // イベントリストを作成
        let mut events = Vec::new();
        for lythm in self.lythms.iter() {
            let uid = format!("{}@{}", lythm.id, app_name);
            let start = &lythm.reset_date.strftime("%Y%m%d").to_string();
            let score = format!("score:[{}]", lythm.score);

            let mut event = icalendar::Event::default();
            event.set_uid(&uid);
            event.set_dtstamp(&dtstamp);
            event.set_start(&start, None);
            event.set_summary(config.summary());
            event.set_description(&score);

            events.push(event);
        }

        self.export.length = events.len();

        // メタデータを作成
        let metadata = icalendar::Metadata::new(&author, &app_name);

        // icsフォーマットのデータを作成
        let icalendar = icalendar::ICalendar::new();
        let value = icalendar.serialize(&events, &metadata);
        std::fs::write(path, value).map_err(|e| {
            error::SolythmError::export_error(e.to_string())
        })?;

        Ok(true)
    }
}

/// 日付をパースする
/// * `date` - 日付
/// * `return` - パースした日付
fn parse_date(date: &str) -> error::Result<jiff::civil::Date> {
    jiff::civil::Date::strptime("%Y%m%d", date).map_err(|e| {
        error::SolythmError::import_error(format!("{}: {}", e.to_string(), date))
    })
}

/// 日時をパースする
/// * `datetime` - 日時
/// * `tz` - タイムゾーン
/// * `return` - パースした日時
fn parse_datetime(dt: &str, tz: Option<&str>) -> error::Result<jiff::civil::Date> {
    let datetime: jiff::civil::DateTime = jiff::civil::DateTime::strptime("%Y%m%dT%H%M%S", dt).map_err(|e| {
        error::SolythmError::import_error(format!("{}: {}", e.to_string(), dt))
    })?;

    let date = if let Some(tz) = tz {
        datetime.in_tz(tz).map_err(|e| {
            error::SolythmError::import_error(format!("{}: {}", e.to_string(), datetime))
        })?.with_time_zone(jiff::tz::TimeZone::system()).date()

    } else {
        datetime.date()
    };

    Ok(date)
}

/// UTC日時をパースする
/// * `dt` - UTC日時
/// * `return` - パースしたUTC日時
fn parse_datetime_utc(dt: &str) -> error::Result<jiff::civil::Date> {
    // 日時をパース
    let datetime = jiff::civil::DateTime::strptime("%Y%m%dT%H%M%SZ", dt).map_err(|e| {
        error::SolythmError::import_error(format!("{}: {}", e.to_string(), dt))
    })?;

    // UTC日時へ変換して、日付を取得
    let date = datetime.to_zoned(jiff::tz::TimeZone::UTC).map_err(|e| {
        error::SolythmError::import_error(format!("{}: {}", e.to_string(), datetime))
    })?.with_time_zone(jiff::tz::TimeZone::system()).date();

    Ok(date)
}
