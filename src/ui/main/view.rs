use crate::{event, state};
use crate::ui::{modal, setting};
use crate::ui::main::{top, bottom, middle};

/// メイン画面を描画
/// * `ui` - UI
/// * `state` - アプリケーションの状態
/// * `pending_actions` - 待機中のアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    state: &mut state::State,
    pending_actions: &mut Vec<event::EventAction>,
) {
    // トップメニューバーを描画
    top::view(
        ui,
        &state.config,
        pending_actions,
    );

    // 下部メニューバーを描画
    bottom::view(
        ui,
    );

    // 中央パネルを描画
    middle::view(
        ui,
        pending_actions,
        &state.solythm,
        &mut state.date,
        &mut state.score,
    );

    // 設定ウィンドウを描画している場合は描画しない
    if state.setting_token.open {
        setting::view(
            ui,
            state,
            pending_actions,
        );
    }

    // エラーメッセージを描画
    if state.error_token.open {
        modal::error(ui.ctx(), &mut state.error_token);
    }
}

