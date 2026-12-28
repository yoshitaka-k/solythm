use crate::{state, solythm, config, event};
use crate::ui::main::history;

/// 履歴画面を表示
/// * `ui` - UI
/// * `config` - 設定
/// * `pending_actions` - 処理予約されたアクション
/// * `solythm` - リズム
/// * `main_state` - メイン画面の状態
/// * `remove_token` - 削除モーダルの状態
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    pending_actions: &mut Vec<event::MainAction>,
    solythm: &mut solythm::Solythm,
    main_state: &mut state::MainState,
    remove_token: &mut state::RemoveToken,
) {
    ui.add_space(4.0);

    // 上部バーを表示
    history::calendar_topbar_view(ui, pending_actions, &mut main_state.date);

    ui.add_space(4.0);

    // カレンダーを表示
    history::calendar_view(ui, &config, &mut main_state.date, solythm.lythms());

    ui.separator();

    // 情報を表示
    history::detail_view(
        ui,
        config,
        solythm,
        &main_state.date,
        remove_token,
    );
}
