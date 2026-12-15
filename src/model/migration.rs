use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};
use crate::error;

/// マイグレーション
pub(crate) struct Migration;
impl Migration {
    /// マイグレーションを実行
    /// * `conn`: データベース接続
    /// * `return`: 成功したかどうか
    pub fn migrate(conn: &mut Connection) -> error::Result<()> {
        let migrations = Migrations::new(vec![
            // v0.1.0 時に、Solythm のテーブルを作成
            // * id インデックス
            // * reset_date リセット日
            // * score 気持ちよさ指数（0が未設定、1~5が気持ちよさ指数の値）
            // * created_at 作成日時
            // * updated_at 更新日時
            M::up("CREATE TABLE IF NOT EXISTS `solythm` (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                `reset_date` TEXT NOT NULL,
                `score` INTEGER NOT NULL DEFAULT 0,
                `created_at` TEXT NOT NULL,
                `updated_at` TEXT NOT NULL
            )"),
        ]);

        migrations.to_latest(conn).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        Ok(())
    }
}
