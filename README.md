<p align="center">
  <img src="assets/icon.png" alt="Solythm" width="96">
</p>

<h1 align="center">Solythm</h1>

<p align="center">
  Lightweight lythm tracker
</p>

<p align="center">
  <img alt="GitHub release (latest by date)" src="https://img.shields.io/github/v/release/yoshitaka-k/solythm">
  <a href="https://github.com/yoshitaka-k/solythm/blob/main/LICENSE"><img alt="License" src="https://img.shields.io/github/license/yoshitaka-k/solythm"></a>
  <img alt="GitHub top language" src="https://img.shields.io/github/languages/top/yoshitaka-k/solythm">
  <img alt="Lines of code" src="https://www.aschey.tech/tokei/github/yoshitaka-k/solythm">
  <img alt="GitHub code size in bytes" src="https://img.shields.io/github/languages/code-size/yoshitaka-k/solythm">
</p>

自分用に オナ禁記録日数（Solony Lythm Tracker）ってことで、Solythm（Solony Lythm）でも作ってみようと思って作成なぅ。

リセットした日（Lythm）とスコアを記録すると、直近のリセット日から今日までの経過日数を大きく表示します。記録はカレンダーで見返せて、データはローカルの SQLite に保存されます。

<p align="center">
  <img src="assets/readme/preview.png" alt="Solythm screenshot" width="640">
</p>

## Usage

左側で記録を追加し、右側のカレンダーで履歴を確認します。

- 日付ピッカーでリセット日を選ぶ（既定は今日）
- スライダーでスコアを選ぶ
- **Add Lythm** で記録を追加する

同じ日付に複数の記録を追加できます。記録がまだ無いときは、日数が `--` になります。

## Lythm

左上に出る日数は、一番新しいリセット日から今日までの経過日数です。リセット日が未来の場合は 0 になります。

下部バーには次の件数が出ます。

| Label | Meaning |
| --- | --- |
| Total days | 記録の総数 |
| Month days | カレンダーで選択中の月の記録数 |

## Score

スコアは気持ちよさの指標で、スライダーで 0–5 から選びます。

| Score | Meaning |
| --- | --- |
| 0 | No score（未設定。既定） |
| 1–5 | 気持ちよさ指数（大きいほど高い） |

## History

カレンダーには、記録がある日が色付きで表示されます。日付をクリックすると選択でき、その日の記録が下に一覧で出ます。

| Control | Behavior |
| --- | --- |
| Today | 今日の日付を選択 |
| ‹ / › | 前月 / 次月へ移動 |
| 日付 | その日を選択（日付ピッカーにも反映） |
| 削除アイコン | その記録を削除（確認モーダルあり） |

一覧の各行は、通し番号（`No.01`）、リセット日、スコア（アイコンの数）です。

## Keyboard

macOS は <kbd>⌘</kbd>、その他は <kbd>Ctrl</kbd> です。

| Input | Behavior |
| --- | --- |
| <kbd>⌘,</kbd> / <kbd>Ctrl+,</kbd> | 設定を開く |
| <kbd>⌘W</kbd> / <kbd>Ctrl+W</kbd> | 設定ウィンドウを閉じる |

## Settings

右上の歯車アイコン、または <kbd>⌘,</kbd> / <kbd>Ctrl+,</kbd> から設定ウィンドウを開きます。閉じるのは <kbd>⌘W</kbd> / <kbd>Ctrl+W</kbd> です。タブは General / Data / About です。値は次回起動時に復元されます。

### General

| Setting | Behavior |
| --- | --- |
| Language | 表示言語。English / 日本語。選ぶとすぐ切り替わる（既定 English） |
| Theme | 画面の配色。Dark / Light。選ぶとすぐ切り替わる（既定 Dark） |

### Data

| Setting | Behavior |
| --- | --- |
| Remove All Records | 登録済みの記録をすべて削除（確認モーダルあり。元に戻せない） |

### About

バージョン・ライセンス・リポジトリと、GitHub Releases へのアップデート確認があります。

## License

[Apache-2.0](https://github.com/yoshitaka-k/solythm/blob/main/LICENSE)
