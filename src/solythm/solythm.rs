use std::path::PathBuf;
use crate::{error, model};

/// Solythm を管理する構造体
pub(crate) struct Solythm {
    db: model::Solythms,
    today: jiff::civil::Date,
    lythms: Vec<model::Solythm>,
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

    /// 指定した月のリセット日の数を取得
    /// * `month` - 月
    /// * `return` - 指定した月のリセット日の数
    pub fn month_len(&self, month: i8) -> usize {
        self.lythms.iter().filter(|lythm| lythm.reset_date.month() == month).count()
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
    /// * `return` - 成功したかどうか
    pub fn import(&mut self, path: PathBuf) -> error::Result<bool> {
        log::info!("Importing solythm from: {}", path.display());
        Ok(true)
    }
}
