use crate::{error, event, state};
use crate::event::button;

/// イベントを処理
/// * `ctx` - コンテキスト
/// * `state` - 状態
/// * `jobs` - ジョブ
/// * `action` - イベントアクション
pub(crate) fn handle(
    state: &mut state::State,
    jobs: &mut state::Jobs,
    action: event::EventAction,
) -> error::Result<()> {
    match action {
        // 設定ウィンドウを表示
        event::EventAction::SettingOpen(pos) => {
            button::setting_open(&mut state.setting_token, pos);
            Ok(())
        },
        // 設定ウィンドウを閉じる
        event::EventAction::SettingClose => {
            state.setting_token.open = false;
            Ok(())
        },
        // アップデート確認ボタンが押されたらアップデート確認を行う
        event::EventAction::CheckForUpdate => {
            jobs.update_job.run();
            Ok(())
        }
        // 現在の気持ちよさ指数を取得
        event::EventAction::Now { date, score } => {
            log::info!("Now: {}", date);
            log::info!("Score: {}", score);
            if let Err(e) = state.solythm.add(&date, score) {
                log::error!("Failed to add solythm: {}", e);
                return Err(e);
            }
            Ok(())
        }
    }
}
