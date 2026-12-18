use crate::{error, model};

/// Solythm を管理する構造体
pub(crate) struct Solythm {
    db: model::Solythm,
    today: jiff::civil::Date,
}

impl Solythm {
    /// 新しい Solythm を作成
    /// * `return` - Solythm のインスタンス
    pub fn new() -> Self {
        let db = model::Solythm::new();
        let today = jiff::Zoned::now().date();
        Self { db, today }
    }

    /// リセット日と気持ちよさ指数を保存
    /// * `date` - リセット日
    /// * `score` - 気持ちよさ指数
    /// * `return` - 成功したかどうか
    pub fn save(&mut self,
        date: &String,
        score: u32,
    ) -> error::Result<bool> {
        self.db.save(date, score).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })
    }

    /// オナ禁日数を取得
    /// * `return` - オナ禁日数
    pub fn lythm(&self) -> error::Result<u32> {
        let record = self.db.get_lastdate().map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        });

        match record {
            Ok(record) => {
                let (lastdate, _score) = record.first().ok_or(
                    error::SolythmError::database_error("No record found".to_string())
                )?;
                let lastdate = lastdate.parse::<jiff::civil::Date>().map_err(|e| {
                    error::SolythmError::database_error(e.to_string())
                })?;
                let lythm = (self.today - lastdate).get_days().max(0) as u32;

                Ok(lythm)
            }
            Err(e) => Err(error::SolythmError::database_error(e.to_string())),
        }
    }
}
