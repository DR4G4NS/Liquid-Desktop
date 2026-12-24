## Workflows. Missing translations use the English catalog.

tools-workflows-op-rules = 設定済みのルール

tools-workflows-op-rule = ルールの詳細を表示

tools-workflows-op-preview-extract = 展開ルールを準備

tools-workflows-op-preview-command = ダウンロード後のコマンドを準備

tools-workflows-op-preview = 処理手順を編集してプレビュー

tools-workflows-op-save = 確認したルールを確定

tools-workflows-op-apply = 公開済みファイルに適用

tools-workflows-op-runs = 処理手順の実行履歴

tools-workflows-op-inspect = 実行の詳細を表示

tools-workflows-op-password = アーカイブのパスワードを入力

tools-workflows-op-decide = このステージの結果を確定

tools-workflows-field-rule = ルール ID（英字、数字、ハイフン）

tools-workflows-field-revision = 確認したリビジョン（新規作成は 0）

tools-workflows-field-enabled = 確定時にルールを有効化

tools-workflows-field-suffix = ファイル名の末尾または *

tools-workflows-field-origin = 完全一致するオリジン（例: https://example.org）

tools-workflows-field-directory = 完全一致する転送元ディレクトリ

tools-workflows-field-queue = キューの UUID（ディレクトリ、オリジン、キューのいずれかを指定）

tools-workflows-field-sample = テスト用の公開済みファイルの UUID（任意）

tools-workflows-field-extract-to = 展開先の既存の親フォルダー

tools-workflows-field-parts = 分割ファイル数（.001 から）

tools-workflows-field-max-files = 展開する項目数の上限

tools-workflows-field-max-bytes = 展開後のバイト数の上限

tools-workflows-field-program = 信頼する実行ファイル（絶対パス）

tools-workflows-field-arguments = 引数の JSON リスト。file、name、sha256、extracted は波括弧で囲みます

tools-workflows-field-timeout = コマンドのタイムアウト（秒）

tools-workflows-field-destination = アップロード先の UUID（任意）

tools-workflows-field-object-key = リモートオブジェクトのキー

tools-workflows-field-webhook = 最後に通知する Webhook の UUID（任意）

tools-workflows-field-review = プレビューのダイジェスト

tools-workflows-field-artifact = 公開済みファイルの UUID

tools-workflows-field-before = 前のページのカーソル（任意）

tools-workflows-field-run = 実行の UUID

tools-workflows-field-password = 今回だけ使うパスワード

tools-workflows-field-decision = 実行結果の扱い

tools-workflows-state-queued = 待機中

tools-workflows-state-running = 処理中

tools-workflows-state-parts = 各パートが公開されるのを待機中

tools-workflows-state-password = アーカイブのパスワードが必要です

tools-workflows-state-delivery = 転送先の確認待ち

tools-workflows-state-failed = ステージに失敗しました。ダウンロードしたファイルは保持されています。

tools-workflows-state-unknown = 結果が不明です。再試行する前に、実行済みの処理を確認してください。

tools-workflows-state-completed = すべてのステージが完了しました

tools-workflows-state-aborted = ユーザーがステージを停止しました

tools-workflows-phase-extract = 展開

tools-workflows-phase-command = コマンドを実行

tools-workflows-phase-upload = ファイルをアップロード

tools-workflows-phase-notify = 通知

tools-workflows-on = 有効なルール

tools-workflows-off = 無効なルール

tools-workflows-no-rules = ルールはまだありません。ルールを準備し、実行される処理を確認してください。

tools-workflows-no-runs = 実行履歴はありません

tools-workflows-match = サンプルのファイルはこのルールの対象です。

tools-workflows-miss = サンプルのファイルはこのルールの対象外です。

tools-workflows-edit = このルールを編集

tools-workflows-more = 以前の実行を表示

tools-workflows-refresh = 状態を更新

tools-workflows-retry = このステージを再試行

tools-workflows-accept = 実行結果を確認して受け入れる

tools-workflows-abort = 残りのステージを停止

tools-workflows-line-rule = ルール · { $value }

tools-workflows-line-revision = リビジョン · { $value }

tools-workflows-line-suffix = ファイル名の末尾 · { $value }

tools-workflows-line-origin = オリジン · { $value }

tools-workflows-line-dir = 転送元ディレクトリ · { $value }

tools-workflows-line-queue = キュー · { $value }

tools-workflows-line-target = 展開先フォルダー · { $value }

tools-workflows-line-parts = パート数 · { $value }

tools-workflows-line-files = 項目数の上限 · { $value }

tools-workflows-line-bytes = バイト数の上限 · { $value }

tools-workflows-line-program = 実行ファイル · { $value }

tools-workflows-line-args = 引数 · { $value }

tools-workflows-line-time = タイムアウト（秒）· { $value }

tools-workflows-line-pin = 実行ファイルの SHA-256 · { $value }

tools-workflows-line-destination = アップロード先 · { $value }

tools-workflows-line-key = リモートオブジェクト · { $value }

tools-workflows-line-hook = Webhook · { $value }

tools-workflows-line-stages = 実行順 · { $value }

tools-workflows-line-review = プレビューのダイジェスト · { $value }

tools-workflows-line-run = 実行 · { $value }

tools-workflows-line-artifact = ファイル · { $value }

tools-workflows-line-stage = ステージ · { $value }

tools-workflows-line-code = 理由 · { $value }

tools-workflows-op-prune = 終了済みの処理履歴を整理

tools-workflows-field-keep-days = 保持日数。これより古いキュー内の公開ファイルには自動化を適用しません

tools-workflows-line-pruned-runs = 整理した終了済みの実行 · { $value }

tools-workflows-line-pruned-artifacts = 削除したファイル参照 · { $value }

tools-workflows-line-cutoff = 自動化の対象となる最古の時刻（Unix ミリ秒）· { $value }

tools-workflows-op-artifacts = 公開済みファイル

tools-workflows-no-artifacts = 公開済みファイルはありません

tools-workflows-line-source = 公開済みファイル · { $value }

tools-workflows-line-sha = SHA-256 · { $value }

tools-workflows-preview-sample = これを使ってプレビュー · { $value }

tools-workflows-apply-sample = 適用先 · { $value }

tools-workflows-select-artifact = 公開済みファイルを選択
