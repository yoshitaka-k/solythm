use crate::{error, model};

/// Solythm を管理する構造体
pub(crate) struct Solythm {
    db: model::Solythm,
}

impl Solythm {
    /// 新しい Solythm を作成
    /// * `return` - Solythm のインスタンス
    pub fn new() -> Self {
        let db = model::Solythm::new();
        Self { db }
    }

    /// リセット日と気持ちよさ指数を追加
    /// * `date` - リセット日
    /// * `score` - 気持ちよさ指数
    /// * `return` - 成功したかどうか
    pub fn add(&mut self,
        date: &String,
        score: u32,
    ) -> error::Result<bool> {
        self.db.save(date, score).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })
    }
}
