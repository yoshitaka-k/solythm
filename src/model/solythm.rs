use rusqlite::{Connection, types::ToSql};
use crate::{error, model};

/// Solythm のモデル
#[derive(Debug, Clone)]
pub(crate) struct Solythm {
    pub id: u32,
    pub reset_date: jiff::civil::Date,
    pub score: u32,
}

/// Solythm のモデル
///
/// Solythm テーブルの構造
/// * id: 主キー
/// * reset_date: リセット日
/// * score: 気持ちよさ指数（0が未設定、1~5が気持ちよさ指数の値）
/// * created_at: 作成日時
/// * updated_at: 更新日時
pub(crate) struct Solythms {
    conn: Connection,
}

/// public methods
impl Solythms {
    /// 新しい Solythm のモデルを作成
    pub fn new() -> Self {
        Self {
            conn: model::Model::connection(),
        }
    }

    /// レコード一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    pub fn get_all(&self) -> error::Result<Vec<model::Solythm>> {
        let query = "SELECT `id`, `reset_date`, `score`
                FROM `solythm`
                ORDER BY `reset_date` DESC, `id` DESC";

        self.query(query)
    }

    /// リセット日と気持ちよさ指数を追加
    /// * `date` - リセット日
    /// * `score` - 気持ちよさ指数
    /// * `return` - 成功したかどうか
    pub fn save(&mut self,
        date: &String,
        score: u32,
    ) -> error::Result<bool> {
        // パラメータを準備
        let date = date.to_string();
        if date.is_empty() { return Ok(false); }

        self.insert(&date, &score.to_string())
    }

    /// リセット日と気持ちよさ指数を削除
    /// * `id` - リセット日と気持ちよさ指数の ID
    /// * `return` - 成功したかどうか
    pub fn delete_by_id(&mut self, id: u32) -> error::Result<bool> {
        let query = "DELETE FROM `solythm` WHERE `id` = ?";

        self.execute_query(&query, &[&id])
    }

    /// すべてのデータを削除
    /// * `return` - 成功したかどうか
    pub fn delete_all(&mut self) -> error::Result<bool> {
        // データを削除
        let query = "DELETE FROM `solythm`";
        match self.execute_query(&query, &[]) {
            Ok(_) => {
                // Auto Increment をリセット
                let query = "DELETE FROM sqlite_sequence WHERE name = 'solythm'";
                self.execute_query(&query, &[])
            },
            Err(e) => {
                log::error!("delete_all error: {}", e);
                Err(e)
            }
        }
    }
}

/// private methods
impl Solythms {
    /// クエリを実行
    /// * `query` - クエリ
    /// * `return` - 成功したかどうか
    fn query(&self, query: &str) -> error::Result<Vec<model::Solythm>> {
        let mut stmt = self.conn.prepare(query).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        let rows = stmt.query_map([], |row| {
            let id: u32 = row.get(0)?;
            let date: String = row.get(1)?;
            let score: u32 = row.get(2)?;
            Ok((id, date, score))
        }).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, date, score) = row.map_err(|e| {
                error::SolythmError::database_error(e.to_string())
            })?;
            results.push(model::Solythm {
                id,
                reset_date: date.parse::<jiff::civil::Date>().map_err(|e| {
                    error::SolythmError::database_error(e.to_string())
                })?,
                score,
            });
        }

        // log::info!("query: {}", stmt.expanded_sql().unwrap_or_default());

        Ok(results)
    }

    /// クエリを実行
    /// * `query` - 実行するクエリ
    /// * `params` - 実行するパラメータ
    /// * `return` - 成功したかどうか
    fn execute_query(&mut self, query: &str, params: &[&dyn ToSql]) -> error::Result<bool> {
        let mut stmt = self.conn.prepare(query).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        stmt.execute(params).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // log::info!("{}", stmt.expanded_sql().unwrap_or_default());

        Ok(true)
    }

    /// Solythm を保存
    /// * `reset_date`: Solythm のリセット日
    /// * `score`: Solythm の気持ちよさ指数
    /// * `return`: 成功したかどうか
    fn insert(&mut self,
        reset_date: &String,
        score: &String,
    ) -> error::Result<bool> {
        // パラメータを準備
        let created_at = jiff::Zoned::now().to_string();
        let updated_at = jiff::Zoned::now().to_string();

        // ステートメントを準備
        let mut stmt = self.conn.prepare(
        "INSERT INTO `solythm` (
            `reset_date`,
            `score`,
            `created_at`,
            `updated_at`
        ) VALUES (?, ?, ?, ?)").map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // ステートメントを実行
        stmt.execute([
            &reset_date,
            &score,
            &created_at,
            &updated_at
        ]).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // log::info!("{}", stmt.expanded_sql().unwrap_or_default());

        Ok(true)
    }
}
