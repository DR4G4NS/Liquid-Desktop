forms-tui-mega-name = F3 MEGA から名前を取得
forms-gui-link-label = リンク
forms-gui-link-hint = ファイルのリンクを貼り付け
forms-gui-checking = ファイル名を取得中…
## Forms. Missing translations use the English catalog.

forms-common-rate = { $value } B/秒

forms-common-unlimited = 無制限

forms-common-priority-low = 低

forms-common-priority-normal = 標準

forms-common-priority-high = 高

forms-common-origin-custom = 個別設定

forms-common-origin-global = 全体設定から継承

forms-common-origin-mixed = 項目ごとの設定元

forms-common-origin-global-revision = 全体設定 r{ $revision }

forms-common-origin-profile = プロファイル { $id } r{ $revision }

forms-common-origin-batch = バッチ { $id } r{ $revision }

forms-common-origin-queue = 継承元キュー { $id } r{ $revision }

forms-common-mode-source = モード: { $origin }

forms-common-streams-source = ストリーム: { $origin }

forms-common-rate-source = 速度: { $origin }

forms-common-mode-value = モード: { $value }（{ $origin }）

forms-common-streams-value = ストリーム: { $value }（{ $origin }）

forms-common-rate-value = 速度: { $value }（{ $origin }）

forms-common-directory-value = ディレクトリ: { $value }（{ $origin }）

forms-common-no-directory = ディレクトリなし

forms-common-aggregate-caps = ジョブ固有の上限を外しても、全体、ホスト、キューの上限は適用されます。

forms-cli-destination = 保存先: { $value }

forms-cli-retired = 受付記録は削除済み: { $id } r{ $revision }。ファイルは保持されています。ダウンロードは作成も開始もされていません。

forms-cli-profile-removed = プロファイルを削除しました: { $id }

forms-gui-64-hexadecimal-characters = 16 進数 64 桁

forms-gui-absolute-directory = ディレクトリの絶対パス

forms-gui-add-and-start = 追加して開始

forms-gui-add-download = ダウンロードを追加

forms-gui-add-sha-256-reference-optional = SHA-256 の参照値を追加（任意）

forms-gui-alternative-origins = 代替の転送元

forms-gui-alternatives-to-save = 保存する代替の転送元

forms-gui-applied-value-and-origin-the-daemon-will-keep-them = 適用済みの値と設定元はデーモンが保持します

forms-gui-automatic-starts-with-one-stream-and-retains-increases-only-after = 自動は 1 ストリームで開始し、実測で改善した場合のみ増加分を維持します。逐次は 1 ストリームを使います。手動は指定上限まで要求しますが、リソースの同一性、範囲対応、利用可能な資源に従います。1 MiB/s = 1048576 バイト/秒。

forms-gui-back-keep-edit = 編集内容を保持して戻る

forms-gui-browse = 参照…

forms-gui-change-link = リンクを変更

forms-gui-choose-a-file-name-liquid-preserves-existing-files = ファイル名を選んでください。Liquid は既存のファイルを保持します。

forms-gui-choose-destination-file = 保存先ファイルを選択

forms-gui-clear-field = { $field } 欄をクリア

forms-gui-compared-when-the-download-finishes-before-publishing-the-file-leave = ダウンロード完了後、公開前に照合します。ローカルのフィンガープリントだけを計算するには空欄にしてください。

forms-gui-confirm-alternatives = 代替の転送元を確定

forms-gui-could-not-open-the-file-picker-enter-the-path-in = ファイル選択画面を開けませんでした。「名前を付けて保存」にパスを入力してください。

forms-gui-current-origin = 現在のオリジン

forms-gui-custom-destination = 保存先を個別指定

forms-gui-custom-form-policy = フォームの個別ポリシー

forms-gui-custom-rate-empty-or-0-has-no-own-cap = 個別の速度上限（空欄または 0 で上限なし）

forms-gui-custom-stream-ceiling = ストリーム数の上限を個別指定

forms-gui-customize = 個別に設定

forms-gui-daemon-preview-pending = デーモンのプレビュー待ち

forms-gui-destination = 保存先

forms-gui-discard-local-edit = ローカルの編集を破棄

forms-gui-download = ダウンロード

forms-gui-download-2 = ダウンロード

forms-gui-each-alternative-must-be-a-single-line-http-https-link = 各代替リンクは 1 行の HTTP/HTTPS URL で指定してください。上限は 16 KiB です。

forms-gui-edit-links = リンクを編集

forms-gui-edit-sha-256-reference = SHA-256 の参照値を編集

forms-gui-empty-or-0-explicitly-removes-the-own-cap-aggregate-ceilings = 空欄または 0 を指定すると個別上限を解除します。集約された上限は引き続き適用されます。

forms-gui-enter-a-url-and-the-full-destination-file-path = URL と保存先ファイルのフルパスを入力してください。

forms-gui-enter-an-http-https-link-on-one-line-up-to = 16 KiB 以下の HTTP/HTTPS リンクを 1 行で入力してください。

forms-gui-file-name-within-queue-directory = キューのディレクトリ内のファイル名

forms-gui-file-name-within-the-queue-directory = キューディレクトリ内のファイル名

forms-gui-file-name-without-directories = ディレクトリを含まないファイル名

forms-gui-finish-the-operation-or-close-its-editor-before-importing-files = ファイルを取り込む前に現在の操作を完了するか、編集画面を閉じてください。下書きは保持されます。

forms-gui-full-destination-file-path = 保存先ファイルのフルパス

forms-gui-hide-sha-256-reference = SHA-256 の参照値を隠す

forms-gui-keep-applied = 適用済みの値を保持

forms-gui-keep-destination-and-retain-other-edited-fields = 保存先と他の編集済み項目を保持

forms-gui-mode = モード

forms-gui-new-download = 新しいダウンロード

forms-gui-new-http-https-link = 新しい HTTP/HTTPS リンク

forms-gui-no-directory = ディレクトリなし

forms-gui-no-directory-do-not-inherit = ディレクトリなし（継承しない）

forms-gui-no-own-cap = 個別上限なし

forms-gui-optional-sha-256-comparison = SHA-256 の照合（任意）

forms-gui-optional-sha-256-reference-64-hexadecimal-characters = SHA-256 の参照値（任意、16 進数 64 桁）

forms-gui-own-rate-cap-in-bytes-s = 個別の速度上限（バイト/秒）

forms-gui-payload-cap-bytes-s-empty-or-0-for-no-limit = データ転送速度の上限（バイト/秒、空欄または 0 で無制限）

forms-gui-prepare-new-download = 新しいダウンロードを準備

forms-gui-queue-priority-and-inheritance = キュー、優先度、設定の継承…

forms-gui-queue-recipe-or-global-base-changed-review-a-new-preview = キュー、転送プロファイル、または全体の既定値が変更されました。新しいプレビューを確認してください。下書きと再試行キーは保持されています。

forms-gui-replace-the-entire-list-with-up-to-four-links-existing = 一覧全体を最大 4 件のリンクで置き換えます。既存の非公開リンクはここには読み込まれません。すべて空欄にすると代替の転送元を削除します。SHA-256 の参照値が必要です。

forms-gui-reset-inherit = リセットして継承

forms-gui-restart-starts-from-zero-and-keeps-the-old-partial-file = 先頭からやり直す場合、元の部分ファイルは保持します。検証して再開するには最終リソースと検証子が同一である必要があります。SHA-256 の参照値は保持します。

forms-gui-review-alternatives = 代替の転送元を確認

forms-gui-review-restart-with-link = リンクを使った再開始を確認

forms-gui-review-validation-and-resume = 検証と再開の内容を確認

forms-gui-save-as = 名前を付けて保存

forms-gui-save-changes = 変更を保存

forms-gui-save-in-queue = キューに保存

forms-gui-save-in-queue-keeps-the-job-without-downloading-use-start = 「キューに保存」ではダウンロードを開始しません。準備ができたら「開始」を選びます。入力欄で Enter を押すと、追加して開始します。

forms-gui-saving-does-not-start-a-download-if-the-network-fails = 保存だけではダウンロードは始まりません。ネットワーク障害で代替の転送元を使う場合、以前の一時ファイルを保持して先頭からやり直します。公開前にファイル全体を SHA-256 の参照値と照合します。異なる転送元の範囲は混在させません。

forms-gui-sha-256-reference-optional = SHA-256 の参照値（任意）

forms-gui-stream-ceiling-1-64 = ストリーム数の上限（1～64）

forms-gui-tab-moves-between-fields-ctrl-enter-reviews-or-saves-esc = Tab 項目移動 · Ctrl+Enter 確認または保存 · Esc 編集内容を保持して戻る

forms-gui-tab-moves-between-fields-esc-goes-back-keep-preserves-value = Tab で項目移動、Esc で戻ります。「保持」は値と設定元を維持し、「リセット」は設定を継承します。再適用にはデーモンのプレビューが必要です。

forms-gui-the-download-will-start-from-zero-with-the-new-link = 新しいリンクを使って先頭からダウンロードします。以前の部分ファイルと SHA-256 の参照値は保持します。

forms-gui-the-drop-was-not-loaded-check-the-message-in-links = ドロップした内容を読み込めませんでした。「リンク」のメッセージを確認してください。前回取り込んだ内容は保持されています。

forms-gui-the-engine-will-check-that-the-link-reaches-the-same = チェックポイントから再開する前に、リンクの最終リソース、ETag、サイズが同じかエンジンが検証します。SHA-256 の参照値は保持されます。

forms-gui-the-job-already-had-a-generation-its-destination-is-kept = ジョブには既に世代があるため、保存先を保持します。

forms-gui-the-job-changed-review-its-state-and-confirm-the-link = ジョブが変更されました。状態を確認し、リンクをもう一度確定してください。

forms-gui-the-job-must-be-paused-interrupted-failed-or-cancelled-review = ジョブが一時停止、中断、失敗、キャンセルのいずれかである必要があります。状態を確認してください。

forms-gui-the-pending-contextual-edit-was-resumed-save-or-explicitly-discard = 保留中だった編集を再開しました。別のダウンロードを編集する前に保存するか、明示的に破棄してください。

forms-gui-the-sha-256-reference-must-contain-exactly-64-hexadecimal-characters = SHA-256 の参照値にはファイル名を含めず、16 進数 64 桁だけを指定してください。修正するか空欄にしてください。

forms-gui-the-state-changed-your-draft-is-kept-reopen-these-options = 状態が変わりました。下書きは保持されています。設定を開き直して最新版を確認してください。

forms-gui-the-url-or-path-exceeds-the-allowed-length = URL またはパスが長すぎます。

forms-gui-this-intention-already-has-a-retired-record-use-prepare-new = この要求には削除済みの記録があります。別の要求を作るには「新しいダウンロードを準備」を使ってください。受領記録を開いてもダウンロードは始まりません。

forms-gui-transfer-options = 転送設定

forms-gui-use-whole-numbers-1-64-jobs-streams-or-writers-per = 整数で指定してください。ジョブ数、ストリーム数、ボリュームごとのライター数は 1～64、速度はバイト/秒で最大 1 TiB/s です。空欄または 0 で速度上限を解除します。

forms-gui-view-receipt-in-library = ライブラリで受領記録を表示

forms-gui-wait-for-the-current-operation-before-changing-profile-control = 現在の操作が終わってからプロファイル制御を変更してください。

forms-gui-wait-for-the-current-operation-before-changing-queues = 現在の操作が終わってからキューを変更してください。

forms-gui-wait-for-the-current-operation-before-choosing-the-batch-queue = 現在の操作が終わってからバッチのキューを選んでください。

forms-gui-wait-for-the-current-operation-edits-are-kept = 現在の操作が終わるまでお待ちください。編集内容は保持されています。

forms-gui-wait-for-the-current-operation-resource-edits-are-kept = 現在の操作が終わるまでお待ちください。リソースの編集内容は保持されています。

forms-gui-wait-for-the-current-operation-s-confirmation-before-changing-the = 現在の操作が確定してからバッチを変更してください。

forms-gui-wait-for-the-current-operation-the-library-query-or-confirmation = 現在の操作が終わるまでお待ちください。ライブラリの検索または確認操作は保持されています。

forms-gui-wait-for-the-current-operation-the-schedule-draft-is-kept = 現在の操作が終わるまでお待ちください。スケジュールの下書きは保持されています。

forms-gui-waiting-for-confirmation = 確認待ち…

forms-gui-waiting-for-daemon-acceptance-this-request-is-kept-to-avoid = デーモンの受付を待っています。重複を防ぐため、この要求は保持されています。

forms-gui-alternative-number = 代替リンク { $number }

forms-gui-back = 戻る

forms-gui-edit-link = リンクを編集

forms-gui-field-heading = { $label } · { $origin }

forms-gui-hide-transfer-options = 転送設定を隠す

forms-gui-inherited-directory-value = 継承したディレクトリ: { $path }

forms-gui-inherited-policy = { $origin } · { $mode } · 最大 { $streams } ストリーム · { $rate }

forms-gui-queue-summary = { $name } · { $priority } · { $directory } · { $policy }

forms-gui-rate-value = { $rate } B/s

forms-gui-restart-with-this-link = このリンクで先頭からやり直す

forms-gui-retired-add-message = { $receipt }。要求内容と入力項目は保持されています。受領記録を確認しても再ダウンロードは行いません。

forms-gui-source-change-description = { $name }。{ $consequence } 現在の永続化済みデータ: { $bytes } B。

forms-gui-transfer-options-more = 転送設定…

forms-gui-validate-and-resume = 検証して再開

forms-tui-shared-resources-saved = 共有リソース設定を保存しました。

forms-tui-defaults-saved-for-future-resolutions = 今後の設定決定に使う既定値を保存しました。

forms-tui-previous-capture-is-kept-review-links = 以前取り込んだ内容は保持されています。「リンク」を確認してください。

forms-tui-search-accepts-at-most256-bytes-without-controls = 検索は制御文字を除く最大 256 バイトまでです。下書きは保持されています。

forms-tui-paste-one-value-without-line-breaks-8 = 改行を含まない値を 1 個貼り付けてください（最大 8 KiB）。

forms-tui-revision-refreshed-all-six-fields-are-kept = リビジョンを更新しました。6 項目すべての入力は保持されています。

forms-tui-edits-discarded-observed-values-are-shown = 編集内容を破棄し、確認済みの値を表示しています。

forms-tui-use-capacities-1-64-and-whole-byte = 個数は 1～64、速度はバイト単位の正の整数で指定してください。0 でその速度上限を解除します。

forms-tui-use-valid-mode-capacities1-64-rate0-0 = 有効なモード、1～64 の個数、0 以上の速度（0 は無制限）を指定してください。継承は inherit、適用済みの値を保つには keep を使います。

forms-tui-the-job-changed-review-its-state-and = ジョブが変更されました。状態を確認し、リンクをもう一度確定してください。

forms-tui-waiting-for-daemon-confirmation = デーモンの確認待ちです。

forms-tui-enter-the-new-http-https-link = 新しい HTTP/HTTPS リンクを入力してください。

forms-tui-the-job-must-be-paused-interrupted-failed = ジョブが一時停止、中断、失敗、キャンセルのいずれかである必要があります。状態を確認してください。

forms-tui-sha-256-needs-64-hexadecimal-characters-correct = SHA-256 は 16 進数 64 桁で指定してください。参照値を修正するか、欄を空にしてください。

forms-tui-use-ctrl-g-to-preview-and-accept = 追加する前に Ctrl+G で転送設定をプレビューして承認してください。

forms-tui-provide-a-url-and-a-destination-file = URL と保存先ファイルを指定してください。

forms-tui-sending-to-the-daemon-waiting-for-confirmation = デーモンに送信中です。確認を待っています。

forms-tui-transfer-defaults = 転送の既定値

forms-tui-transfer-profiles = 転送プロファイル

forms-tui-sha-256-reference = SHA-256 の参照値

forms-tui-change-link = リンクを変更

forms-tui-arrows-choose-enter-apply-esc-back-q = 矢印 選択  Enter 適用  Esc 戻る  q 終了

forms-tui-tab-action-arrows-space-change-enter-apply = Tab 操作  矢印/Space 変更
    Enter 適用  Esc 戻る

forms-tui-up-down-page-scroll-f2-esc-back = ↑/↓/Page スクロール
    F2 / Esc 上限に戻る

forms-tui-tab-fields-actions-enter-choose-f2-usage = Tab 項目/操作  Enter 選択
    F2 使用量  F3 上限  Esc 保持

forms-tui-up-down-page-compare-values-f2-usage = ↑/↓/Page 値を比較
    F2 使用量  Esc 保持して戻る

forms-tui-tab-field-space-mode-enter-next-apply = Tab: 項目  Space: モード  Enter: 次へ/適用  Esc: 戻る

forms-tui-tab-field-button-enter-review-esc-back = Tab: 項目/ボタン  Enter: 確認  Esc: 戻る

forms-tui-r-validate-and-resume-esc-enter-edit = r: 検証して再開  Esc/Enter: 編集

forms-tui-r-restart-with-this-link-esc-enter = R: このリンクで先頭からやり直す  Esc/Enter: 編集

forms-tui-waiting-for-result-ctrl-c-disconnects-the = 結果を待っています。Ctrl+C でクライアントを切断します。

forms-tui-tab-field-button-enter-apply-esc-back = Tab: 項目/ボタン  Enter: 適用  Esc: 戻る  Ctrl+U: 消去

forms-tui-waiting-esc-list-ctrl-c-quit = 待機中。Esc: 一覧  Ctrl+C: 終了

forms-tui-tab-fields-enter-apply-esc-back-ctrl = Tab 項目  Enter 適用  Esc 戻る
    Ctrl+G キュー  F2 値と設定元

forms-tui-quotas-unavailable-connect-and-refresh-f3-limits = 割り当て上限を取得できません。接続して更新してください。F3 上限 | F2 使用量

forms-tui-local-batch-options-ctrl-g-reviews-before = バッチのローカル設定です。保留中の項目に適用する前に Ctrl+G で確認します。

forms-tui-new-download-auto-measures-a-ceiling-does = 新しいダウンロード: 自動モードは実測します。指定した上限までストリームが増えるとは限りません。

forms-tui-current-and-edited-limits = 現在の上限と編集中の上限

forms-tui-apply = [ 適用 ]

forms-tui-refresh-revision-keep-fields = [ リビジョンを更新、入力は保持 ]

forms-tui-discard-edits-reload-observed = [ 編集を破棄し確認済みの値を再読込 ]

forms-tui-compare-current-and-edited = [ 現在値と編集値を比較 ]

forms-tui-new-http-https-link = 新しい HTTP/HTTPS リンク

forms-tui-review-restart-with-link = [ リンクを使った再開始を確認 ]

forms-tui-review-validation-and-resume = [ 検証と再開の内容を確認 ]

forms-tui-resume-revalidates-restart-keeps-the-old-partial = 再開時は再検証します。先頭からやり直す場合は以前の部分ファイルを保持します。SHA-256 の参照値は保持します。

forms-tui-revalidate-final-resource-then-resume = 最終リソースを再検証してから再開します。

forms-tui-starts-from-zero-with-the-new-link = 新しいリンクで先頭から開始します。

forms-tui-the-sha-256-reference-is-kept = SHA-256 の参照値は保持します。

forms-tui-r-validate-and-resume = [ r 検証して再開 ]

forms-tui-r-restart-with-this-link = [ R このリンクで先頭からやり直す ]

forms-tui-waiting-for-confirmation = 確認待ち…

forms-tui-this-acceptance-was-retired = この受付記録は削除済みです

forms-tui-the-key-and-draft-are-kept = キーと下書きは保持されています。

forms-tui-no-new-job-was-created-or-started = 新しいジョブは作成も開始もされていません。

forms-tui-n-prepare-new-download = n 新しいダウンロードを準備

forms-tui-esc-keep-receipt-and-return = Esc 受領記録を保持して戻る

forms-tui-last-preview-draft-changed = 前回のプレビューです。下書きは変更されています

forms-tui-options-for-this-acceptance = この受付に使う設定

forms-tui-unconfirmed-draft-ctrl-g-previews = 未確定の下書きです。Ctrl+G でプレビュー

forms-tui-explicit-legacy-form-no-recipe = 転送プロファイルを使わない従来の明示指定フォーム

forms-tui-f2-esc-back-up-down-scroll = F2/Esc 戻る  ↑/↓ スクロール

forms-tui-inherited-directory-type-a-name = 継承したディレクトリ: ファイル名を入力

forms-tui-explicit-destination = 明示指定した保存先

forms-tui-direct-http-https-file-existing-destinations-are = HTTP/HTTPS の直接ダウンロードです。既存の保存先ファイルは保持します。

forms-tui-destination-file = 保存先ファイル

forms-tui-add-and-start = [ 追加して開始 ]

forms-tui-save-in-queue = [ キューに保存 ]

forms-tui-sha-256-reference-supplied = [ SHA-256: 参照値指定済み ]

forms-tui-optional-sha-256 = [ SHA-256（任意）… ]

forms-tui-sha-256-review-reference = [ SHA-256: 参照値を確認 ]

forms-tui-transfer-policy-ctrl-g-queue = [ 転送ポリシー… ] Ctrl+G キュー

forms-tui-save-in-queue-waits-for-start-it = 「キューに保存」ではサーバーに接続せず、「開始」を待ちます。Tab で次へ、Shift+Tab で前へ移動します。

forms-tui-reference-sha-256-optional = 照合用の SHA-256（任意）

forms-tui-apply-reference = [ 参照値を適用 ]

forms-tui-64-hexadecimal-characters-empty-local-fingerprint-only = 16 進数 64 桁。空欄の場合はローカルのフィンガープリントのみ計算します。一致は指定した参照値との一致を示し、真正性を保証するものではありません。

forms-tui-the-tui-needs-an-interactive-terminal-use = TUI には対話型の端末が必要です。スクリプトでは liquid list --json を使ってください。

forms-tui-could-not-restore-normal-terminal-input-mode = 端末の通常の入力モードを復元できませんでした。

forms-tui-client-closed-jobs-remain-in-the-daemon = クライアントを閉じました。ジョブはデーモンに保持されています。

forms-tui-editing-revision = 編集中 r{ $revision } · 確認済み r{ $observed }

forms-tui-mirror-context = { $name } | 先頭から再開始 + SHA-256

forms-tui-resources-observation = { $summary } | F2

forms-tui-source-origin = 現在のオリジン: { $origin }

forms-tui-source-checkpoint = { $bytes } B: 再検証するチェックポイント

forms-tui-source-old-partial = { $bytes } B: 以前の部分ファイルを保持

forms-tui-retired-revisions = r{ $previous } -> r{ $revision }

forms-tui-option-mode = モード: { $mode }

forms-tui-option-streams = ストリーム: { $streams }

forms-tui-option-rate = 速度: { $rate }

forms-tui-option-directory = ディレクトリ: { $directory }

forms-tui-no-directory = なし

forms-tui-global-stamp = 全体設定のリビジョン r{ $revision }

forms-tui-queue-stamp = キュー { $id } r{ $revision }

forms-tui-profile-stamp = プロファイル { $id } r{ $revision }

forms-tui-policy-summary = { $mode } / { $streams } / { $rate }

forms-tui-queue-context = キュー: { $name } r{ $revision } | { $destination }

forms-tui-unexpected-resources-acknowledgement = 予期しないリソース設定の応答です。確認済みリビジョンを更新して再試行してください

forms-tui-settings-home-help = F7 自動化 | { $help }
    Esc { $origin }  q クライアントを閉じる

forms-tui-resources-help = Tab 項目/操作  Enter 選択
    Esc { $origin }  F2 使用量  F3 割り当て上限

forms-tui-destination-error = 保存先を準備できません。書き込み可能な既存ディレクトリ内のファイルを選んでください。技術情報（短縮されている場合があります）: { $detail }

forms-gui-show-downloads = ダウンロードを表示

forms-gui-field-action = { $action } · { $field }

forms-gui-tools-confirm = 確認

forms-gui-tools-review = 確認

forms-gui-tools-wait = Liquid の応答待ち…

forms-gui-tools-review-tracks = 選択したトラックを確認

forms-gui-tools-review-links = 選択したリンクを確認

forms-gui-tools-lost-receipt = 操作を確定できませんでした。このプロファイルに再接続し、状態を確認してください。

forms-gui-tools-unexpected-receipt = 予期しない応答です。操作を更新してください。

forms-gui-tools-review-help = 各項目を確認し、確定して適用してください。

forms-tool-action-rollback = { $value } のロールバックを確認

forms-tool-action-account = { $value } を使ってリンクを解決

forms-tool-action-forget = { $value } の認証を解除

forms-tool-action-item = 項目 { $value } を確認

forms-tool-action-renew = 項目 { $value } を更新

forms-tool-action-install = { $plugin } v{ $version } のインストールを確認

forms-tool-action-format = 形式 { $id } · { $name } を使う

forms-tool-action-track = トラック { $id } · { $name } を選ぶ

forms-tool-action-inspect = { $value } の詳細を表示

forms-tool-action-review-retry-using-remembered-source = 保存済みの転送元での再試行を確認

forms-tool-action-authorize-account = アカウントを認証

forms-tool-action-review-again-after-waiting = 待ち時間が過ぎてから再確認

forms-tool-action-review-after-completing-the-provider-action = プロバイダー側の操作を終えてから確認

forms-tool-action-refresh-job = ジョブを更新

forms-tool-action-request-next-region = 次の範囲を要求

forms-tool-action-pause = 一時停止

forms-tool-action-resume = 再開

forms-tool-action-review-retirement-and-retain-files = ファイルを保持して記録を削除する操作を確認

forms-tool-action-review-available-region = 利用可能な範囲を確認

forms-tool-action-review-authorized = 認証済みのリクエストを確認

forms-tool-action-finish-live = 取得できたセグメントで録画を終了

forms-gui-tools-shortcuts = Tab で操作を移動 · Ctrl+Enter で確認または送信 · Esc で戻る

forms-gui-actions = コマンド

forms-gui-search-action = コマンドやセクションを検索

forms-gui-no-action = 一致するコマンドがありません。
