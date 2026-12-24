## Links. Missing translations use the English catalog.

links-common-conflict = バッチが変更されました。下書きを保持してリビジョンを更新し、もう一度確認してください。({ $code })

links-common-invalid-batch = 名前、フォルダー、一覧を確認してください。上限は64 KiB、空行を除いて128行です。({ $code })

links-common-invalid-url = 認証情報を含まない HTTP または HTTPS の直接リンクを指定してください。受け付ける前にその行を確認してください。({ $code })

links-common-invalid-edit = 編集を適用できませんでした。バッチを更新し、保留中の行を確認してください。({ $code })

links-common-unavailable = バッチは利用できなくなりました。一覧を更新してください。受付済みのジョブは保持されています。({ $code })

links-common-capacity = バッチまたは保持できるリクエストの上限に達しました。新規作成の前に保存済みのバッチを確認してください。({ $code })

links-common-entry-accepted = この行には受付済みのジョブがあります。操作するにはそのジョブを開いてください。取り込み内容は保持されます。({ $code })

links-common-empty-selection = バッチを受け付ける前に保留中の行を1つ以上選択してください。({ $code })

links-common-destination-conflict = 複数の項目が同じ保存先を使用しています。いずれかの名前を変更するか選択を解除してください。既存ファイルは上書きされません。({ $code })

links-common-reference = 受付済みの参照先を特定できません。代わりのジョブを作成せずにバッチを更新してください。({ $code })

links-common-queue-unavailable = このキューは利用できなくなりました。別のキューを選び、適用前に設定を確認してください。({ $code })

links-common-input-selection = UTF-8 のテキストファイルを1〜8個選んでください。

links-common-input-path = パスが短いファイルを選んでください（上限4096バイト）。

links-common-input-regular = 通常ファイルを選んでください。フォルダー、シンボリックリンク、デバイス、パイプは取り込めません。

links-common-input-size = 入力が64 KiBを超えています。ファイルまたは選択範囲を分割してください。

links-common-input-utf8 = 一覧を UTF-8 テキストで保存してください。先頭に BOM があっても読み込めます。

links-common-input-controls = 1行に1つのリンクを入力してください。使用できる制御文字は CR と LF のみです。

links-common-input-lines = 空行を除いて128行を超えています。一覧を分割してください。

links-common-input-empty = リンクの行がありません。別の一覧を選んでください。

links-common-input-read = 入力を変更されずに最後まで読み取ることができませんでした。アクセス権を確認して再試行してください。

links-common-input-cancelled = 取り込みをキャンセルしました。

links-common-input-busy = 前の取り込みが終了処理中です。完了してから次を開始してください。

links-common-input-file = ファイル { $index }: { $message }

links-common-status-accepted = キューに保存済み

links-common-status-started = 開始を受け付けました

links-common-status-already-accepted = 受付済み

links-common-status-rejected = 拒否

links-common-duplicate-url = 入力 URL の文字列が一致

links-common-duplicate-destination = 同じ保存先

links-common-duplicate-entry = 行 { $id }

links-common-duplicate-job = ジョブ { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    公開メッセージ: { $message }
    復旧操作: { $action }
    { $notice }

links-common-diagnostic-abbreviated = 公開用の診断は短縮されています。非公開の記録は保持されています。

links-cli-input = { $message } ({ $code })

links-cli-queue-required = バッチのオプションを変更するには --queue を指定してください。

links-cli-invalid-directory = フォルダーが無効です。

links-cli-directory-choice = --directory または --inherit-directory を指定してください。

links-cli-directory-required = --directory を指定してください。

links-cli-input-worker = 上限内で入力を読み取れません。アクセス権を確認して再試行してください。

links-cli-edit-required = --output または --url を指定してください。

links-cli-list-empty = バッチがありません。links create を使うか、TUI の「リンク」を開いてください。

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = バッチの状態: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = フォルダー: { $path }

links-cli-retired = 受付記録は削除済み: { $id } r{ $revision }。元の取り込み内容は保持されています。現在のジョブはありません。

links-cli-pending-options-only = 現在のバッチ設定の対象は保留中の項目のみです。ジョブに以前適用された設定は特定できません。

links-cli-pending-queue = 保留中の行に適用したキュー: { $queue } / { $priority }

links-cli-origins = ポリシー: { $policy }、フォルダー: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = サイズ不明

links-cli-size = 確認したサイズ（バイト）: { $bytes }

links-cli-job = 受付済みジョブ: { $id }

links-cli-current = 現在のジョブ: { $id } r{ $revision } / { $state }

links-cli-current-options = 現在の設定: { $mode } / { $streams } / { $rate }

links-cli-current-queue = 現在のキュー: { $queue } / { $priority }

links-cli-current-unavailable = 現在の設定を取得できません。元の取り込み内容からは特定できません。

links-cli-result = 行 { $id }: { $status }

links-cli-removed = バッチを削除しました。ジョブとファイルは保持されています: { $id }

links-cli-capture-path = 取り込み時の保存先: { $path }

links-cli-current-path = 現在の保存先: { $path }

links-cli-pending-path = 保留中の行の保存先: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = 1行に1つのリンクを入力してください。貼り付けだけでダウンロードが始まることはありません。

links-gui-package-name = バッチ名

links-gui-existing-destination-directory = 既存の保存先フォルダー

links-gui-utf-8-file-path = UTF-8 ファイルのパス

links-gui-leave-empty-to-keep-the-private-link = 非公開リンクを保持するには空欄にしてください

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = バッチには NUL 文字を含まないテキストを64 KiBまで入力できます。入力を短くしてください。

links-gui-batch-prepared-for-review-no-downloads-have-been-started = 確認用のバッチを準備しました。ダウンロードは開始されていません。

links-gui-review-changes-saved = 確認内容の変更を保存しました。

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = 保留中の項目の設定を保存しました。受付済みのジョブは元の設定を保持します。

links-gui-batch-restored-from-the-daemon = デーモンからバッチを復元しました。

links-gui-batch-removed-jobs-and-files-are-kept = バッチを削除しました。ジョブとファイルは保持されています。

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = デーモンから想定した確認内容が返りませんでした。バッチを再読み込みしてください。

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = 取り込む前に、現在の操作を待つか、編集を保存または破棄してください。取り込み内容は保持されています。

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = リンクを含む UTF-8 ファイルを8個まで選んでください。ファイルはまだ読み込まれていません。

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = バックグラウンドでファイルを読み込んでいます。取り込みで準備したテキストは、バッチの確認時に保存されます。

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = UTF-8 のリンク一覧または Metalink 4 ファイルのパスを入力してください。

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = 取り込む前にバッチのオプションを確定または取り消してください。取り込み内容は保持されています。

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = 取り込む前に項目の編集を保存または破棄してください。取り込み内容は保持されています。

links-gui-import-utf-8-link-files = UTF-8 のリンクファイルを取り込む

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = ファイル選択画面を開けませんでした。「パスを入力」から読み込んでください。

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = 取り込みをキャンセルしました。取り込み内容は編集できます。システムが読み取りを終了するまで次の取り込みをお待ちください。

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = 読み取り中に取り込み内容が変更されました。編集内容を保持しました。確認するには再度取り込んでください。

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = 別のバッチを貼り付ける前にリクエストを完了するか、現在の編集を保存または破棄してください。前の取り込み内容は保持されています。

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = 既存の取り込み内容はキュー、継承設定、またはポリシーが異なるため保持しました。新しいテキストは保存されていません。内容を確認するかテキストを消去し、追加オプションを指定してリンクをコピーし直して貼り付けてください。

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = 貼り付けた内容を確認できます。個別のダウンロードフォームは保持されています。

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = 合わせた取り込み内容が64 KiBを超えます。前の入力は保持しました。「リンク」でテキストを短くするか置き換えてください。

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = 項目に未保存の変更があります。移動する前に保存または破棄してください。

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = リンク、バッチ名、既存のフォルダーを入力してください。テキストは64 KiBまで入力できます。

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = 保留中の項目がないか、バッチの識別情報が変わりました。編集した選択を保持しました。変更は適用されていません。

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = ローカルの選択を保持しました。確認するとデーモンに値が確定します。ダウンロードはまだ始まっていません。

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = 選択中にバッチが変更されました。もう一度開いて確認してください。設定は適用されていません。

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = 再設定するキューとして「一般」または別のキューを選んでください。前の確認内容は保持されています。

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = 確認内容が現在のバッチと一致しないか、保留中の項目がありません。もう一度確認してください。

links-gui-save-or-discard-the-edit-before-changing-entries = 別の項目に移る前に編集を保存または破棄してください。

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = 区切り文字を含まないファイル名と既存のフォルダーを指定してください。デーモンが保存先を確認します。

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = バッチを受け付ける前に項目の編集を保存または破棄してください。

links-gui-save-or-discard-the-edit-before-removing-the-batch = バッチを削除する前に編集を保存または破棄してください。

links-gui-custom-policy-for-pending-entries = 保留中の項目に適用するカスタムポリシー

links-gui-stream-ceiling-1-64 = ストリーム数の上限（1〜64）

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = 転送速度（バイト/秒、空欄または0で個別上限なし）

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = カスタムポリシーが未完成または無効です。確定する前に入力欄を修正してください。

links-gui-custom-policy = カスタムポリシー

links-gui-confirm-pending-entry-options = 保留中の項目のオプションを確定

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = 別のクライアントがこのバッチを変更しました。前の設定を保持し、確認内容を読み込み直して再度選んでください。今回の確定は適用されません。

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = 個別に設定したものを含め、すべての保留中の項目のフォルダーを置き換えます。ファイル名は保持されます。受付済みの項目とそのファイルは変わりません。

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = すべての行の保存先とその設定元を保持します。変更するのは保留中の項目のキュー、優先度、ポリシーのみです。

links-gui-no-directory-choose-again = フォルダーがありません。選び直してください

links-gui-keep-previous-options = 前の設定を保持

links-gui-refresh-revision-preview-keep-fields = 入力を保持してリビジョンとプレビューを更新

links-gui-import-files = ファイルを取り込む…

links-gui-enter-path = パスを入力

links-gui-append-to-capture = 取り込み内容に追加

links-gui-replace-capture = 取り込み内容を置き換え

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = UTF-8 のリンク一覧または1つの Metalink 4 文書を取り込みます。上限は64 KiB、128項目です。

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = 読み込みに成功すると取り込みテキストが置き換わります。キャンセルやエラーの際は前のテキストを保持します。

links-gui-link-file = リンクファイル

links-gui-load-file = ファイルを読み込む

links-gui-no-directory = フォルダーなし

links-gui-destination-directory = 保存先フォルダー

links-gui-prepare-a-batch = バッチを準備

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = 1行に1つのリンクを貼り付けてください。上限は128項目、64 KiBです。確認するとダウンロードを始めずに下書きを保存します。サイズはまだ不明です。

links-gui-package = バッチ

links-gui-batch-links-one-per-line = バッチのリンク（1行に1つ）

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = 貼り付ける内容が64 KiBを超えているか、NUL を含みます。何も挿入していません。テキストを短くしてください。

links-gui-review-batch = バッチを確認

links-gui-batch-queue-and-inheritance = バッチのキューと継承設定…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = キュー、転送設定、または全体設定が変更されました。プレビューを更新してください。テキスト、名前、フォルダー、再試行キーは保持されています。

links-gui-saved-batches = 保存済みバッチ

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = 準備したバッチがここに表示されます。このプロファイルのどのクライアントからも開き直せます。

links-gui-reopen = 再度開く

links-gui-record-not-observed-reload = 記録を確認できません。再読み込みしてください

links-gui-unknown-size = サイズ不明

links-gui-edit = 編集

links-gui-batch-entries = バッチの項目

links-gui-edit-selected-entry = 選択した項目を編集

links-gui-back-to-entries = 項目一覧に戻る

links-gui-invalid-origin-correct-this-entry-s-link = 取得元が無効です。この項目のリンクを修正してください。

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = 一致したのは文字列です。内容が同じとは限りません。保存先を分けて両方の項目を保持できます。項目を自動で除外することはありません。

links-gui-replace-link-optional = リンクを置き換え（任意）

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = 非公開リンクを保持するには空欄にしてください。新しいリンクはデーモンが検証します。ここには現在の取得元のみ表示します。

links-gui-save-entry-changes = 項目の変更を保存

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = 未保存の変更があります。バッチの受け付けには保存済みの確認内容のみを使用します。

links-gui-discard-local-edit = ローカルの編集を破棄

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = ジョブの記録は削除されています。各欄にはバッチに保存された元の取り込み内容を表示します。ファイルは保持されています。この受付票からジョブを開始または復旧することはありません。

links-gui-view-receipt-in-library = ライブラリで受付票を表示

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = この項目にはすでにジョブがあります。バッチの確認内容を変更してもファイルは変更も複製もされません。

links-gui-open-job-in-downloads = 「ダウンロード」でジョブを開く

links-gui-job-record = ジョブの記録

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = UUID でジョブを調べるかバッチを再読み込みして現在の記録を取得してください。取り込み内容は保持され、新たなダウンロードは開始しません。

links-gui-batches-new = バッチ一覧 / 新規

links-gui-save-or-discard-the-edit-before-returning-to-batches = バッチ一覧に戻る前に編集を保存または破棄してください。

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = これらの設定は保存済みです。キューを編集してもバッチは変わりません。「再設定」は保留中の項目のみに新しいリビジョンを適用します。

links-gui-select-all = すべて選択

links-gui-deselect-all = すべて選択解除

links-gui-remove-batch = バッチを削除…

links-gui-reconfigure-pending-queue-and-options = 保留中の項目のキューとオプションを再設定…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = 別のクライアントがバッチを変更しました。ローカルの編集は保持されています。再読み込みすると、該当の欄が最新の確認内容に置き換わります。

links-gui-confirm-remove-this-batch = このバッチの削除を確定

links-gui-keep-batch = バッチを保持

links-gui-save-selected-in-queue = 選択項目をキューに保存

links-gui-add-and-start-selected = 選択項目を追加して開始

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = 「保存」は新しい項目を開始せずに保持します。「追加して開始」は、対応する受付済みジョブが開始待ちの場合も開始します。それ以外の受付済みジョブは再起動しません。

links-gui-links-and-batches = リンクとバッチ

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = デーモンからの確定を待っています。リクエストは保持されています。別の操作を送信せずにお待ちください。

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = ローカルで読み取り中です。「ダウンロード」に移動してジョブを操作できます。完了まで取り込み内容は保持されます。

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = 取り消した読み取りをシステムが終了しています。取り込み内容は編集できます。終了後に次の取り込みが可能です。

links-gui-cancel-read = 読み取りを取り消す

links-gui-retry-the-same-request = 同じリクエストを再試行

links-gui-pending-entry-options = 保留中の項目のオプション

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = 一般 · 保留中の項目に指定した保存済みの設定。受付済みジョブに以前適用された値は確認できません

links-gui-review-updated = 確認内容を更新しました。

links-gui-included = 対象

links-gui-excluded = 対象外

links-gui-included-2 = 対象

links-gui-include = 含める

links-gui-captured-file-name = 取り込み時のファイル名

links-gui-file-name = ファイル名

links-gui-captured-directory = 取り込み時のフォルダー

links-gui-this-entry-s-directory = この項目のフォルダー

links-gui-discard-edit-and-reload = 編集を破棄して再読み込み

links-gui-reload-review = 確認内容を再読み込み

links-gui-import-complete = { $files ->
       *[other] { $files } 個のファイルを取り込みました。テキストを確認し、「バッチを確認」を選んでください。ダウンロードは開始されていません。
    }

links-gui-submission-summary = 新規受付: { $accepted } · 開始: { $started } · 受付済み: { $existing } · 修正が必要: { $rejected }

links-gui-no-own-cap-aggregate = 個別の上限なし。合計の上限は適用されます

links-gui-policy-summary = { $mode } · 最大 { $streams } ストリーム · { $rate }

links-gui-retired-receipt = 削除済みの記録 · { $id } · r{ $previous } → r{ $revision } · 受付票 { $sequence }

links-gui-job-details = ジョブ記録 r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = 保留中の項目の設定 · { $queue } · 保留中項目のリビジョン r{ $revision } · { $priority } · { $origin } · { $policy } · フォルダー: { $directory }

links-gui-retired-provenance = { $receipt } · 取り込み時のリンクと保存先は保持されています。以前適用したキューとポリシーは確認できません。

links-gui-unobserved-provenance = UUID { $id } · 取り込み時のリンクと保存先は保持されています。現在の記録がないため適用済みのキューとポリシーを検証できません。UUID を調べるか再読み込みしてください。

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · ポリシー: { $policy } · 保存先: { $directory }

links-gui-reconfigure-title = バッチ「{ $name }」r{ $revision } を再設定

links-gui-configure-scope = 選択の有無に関係なく、保留中の { $pending } 項目に適用します。受付済みの { $accepted } 項目のジョブと設定は保持されます。

links-gui-new-directory-value = 新しいフォルダー: { $directory }

links-gui-apply-pending = 保留中の { $pending } 件に適用

links-gui-inherited-directory-value = キューから継承したディレクトリ: { $directory }

links-gui-batch-counts = { $entries } 件中 { $accepted } 件を受理済み

links-gui-reopen-name = バッチ「{ $name }」を再度開く

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = 行 { $id } を対象に含めるか切り替える

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = 項目 { $id }

links-gui-captured-origin-value = 取り込み時のオリジン: { $origin }

links-gui-origin-value = オリジン: { $origin }

links-gui-selected-count = { $total } 件中 { $selected } 件を選択 · 必要容量の合計は不明

links-gui-remove-title = バッチ「{ $name }」を削除

links-gui-remove-consequence = 受理済みのジョブ { $accepted } 件は保持されます。削除されるのはバッチの記録だけです。ジョブとファイルは残ります。

links-gui-observation-unavailable = リンクの現在の状態を取得できません。取り込み内容は保持されています。変更の確認や適用は、デーモンから有効な応答が届くまでお待ちください。

links-gui-observation-last-known = 最後に取得したバッチとキューを表示しています。取り込み内容と編集は保持されています。変更を適用する前に、デーモンから最新の状態が届くまでお待ちください。

links-tui-the-capture-changed-loaded-text-was-not = 取り込み内容が変わったため、読み込んだテキストを適用しませんでした。もう一度インポートしてください。

links-tui-tab-action-arrows-space-change-enter-apply = Tab 操作 | 矢印/Space 変更
    Enter 適用 | Esc 戻る

links-tui-reading-esc-cancel-d-downloads-ctrl-c = 読み込み中。Esc 中止 | d ダウンロード
    Ctrl+C 終了

links-tui-waiting-esc-downloads-ctrl-c-quit = 待機中。Esc ダウンロード | Ctrl+C 終了

links-tui-f2-esc-back-up-down-scroll = F2/Esc 戻る · ↑↓ スクロール

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑↓/PageUp/PageDown スクロール
    j ジョブ | Esc/Enter 戻る

links-tui-g-confirm-pending-options-esc-enter-back = g 保留中の設定を確定
    Esc/Enter 適用せず戻る

links-tui-n-new-f-import-enter-open-d = n 新規 | f インポート | Enter 開く
    d ダウンロード

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter 項目 | Ctrl+G キュー
    Ctrl+O ポリシー  F2 継承元  Esc バッチ

links-tui-tab-action-enter-line-button-esc-back = Tab 操作 | Enter 行/ボタン
    Esc 戻る | Ctrl+U パスを消去

links-tui-space-mark-all-none-e-edit-v = Space マーク  */- 全選択/解除  e 編集  v 設定
    Ctrl+G キュー  Ctrl+O ポリシー  f インポート
    h 保存  i 開始  j ジョブ  x 削除  H ライブラリ

links-tui-tab-field-enter-apply-blank-url-keeps = Tab 項目 | Enter 適用 | URL が空欄なら保持 | Esc 戻る

links-tui-h-confirm-save-esc-back = h 保存を確定 | Esc 戻る

links-tui-i-confirm-start-esc-back = i 開始を確定 | Esc 戻る

links-tui-x-confirm-remove-batch-only-esc-back = x バッチだけの削除を確定 | Esc 戻る

links-tui-capture-values-and-sources = 取り込んだ値とその取得元

links-tui-last-preview-draft-changed = 前回のプレビューです。下書きは変更されています。

links-tui-no-daemon-values-ctrl-g-previews = デーモンから取得した値がありません。Ctrl+G でプレビューします。

links-tui-0-no-job-cap-global-host-caps = 0 でジョブ固有の上限を解除します。全体、ホスト、キューの上限は引き続き適用されます。

links-tui-all-pending-including-edited-paths-names-kept = 編集済みのパスを含むすべての保留項目が対象です。
    ファイル名と受理済みの項目は保持されます。
    保留項目のディレクトリはキューのものに置き換わります。

links-tui-options-of-all-pending-entries-only-each = すべての保留項目の設定だけを変更します。
    各保存先とその継承元は保持されます。
    受理済みの項目とジョブも保持されます。

links-tui-applied-queue = 適用したキュー

links-tui-priority = 優先度

links-tui-policy = ポリシー

links-tui-directory = ディレクトリ

links-tui-captured-destination = 取り込み時の保存先

links-tui-captured-origin = 取り込み時のオリジン

links-tui-previous-applied-options-are-not-verifiable-from = この取り込み記録から、以前適用した設定は確認できません。現在のバッチ設定は保留項目だけに適用されます。

links-tui-retired-acceptance = 削除済みの受理記録

links-tui-original-capture-data-not-current-job-options = 取り込み時の記録です。現在のジョブ設定は含まれません。この項目は受理済みのままで、新しいダウンロードは作成されません。

links-tui-accepted-actual-job-options-j-opens-effective = 受理済みです。実際のジョブ設定を表示しています。j で有効なポリシーを開きます。

links-tui-refresh-batch-or-press-j-to-inspect = バッチを更新するか、j で同じ UUID を確認してください。この項目は受理済みのままです。

links-tui-links-one-per-line-64kib = リンクは 1 行に 1 件、上限 64 KiB

links-tui-inherited-directory-field-unused = 継承したディレクトリ（入力欄は使用しません）

links-tui-package-batch = バッチ

links-tui-create-review-no-transfer = [ 確認用に作成・転送なし ]

links-tui-import-files = [ ファイルをインポート… ]

links-tui-utf-8-files-up-to8-one-per = リンク一覧、Metalink 4

links-tui-reading-files-capture-is-kept = ファイルを読み込み中。取り込み内容は保持されます。

links-tui-esc-cancel-read = [ Esc 読み込みを中止 ]

links-tui-d-downloads-read-in-background = d ダウンロードへ。読み込みはバックグラウンドで続行します。

links-tui-no-batches-n-new-or-paste-links = バッチはありません。n で新規作成するか、リンクを貼り付けてください。
    開始前に内容を確認してください。

links-tui-batch = バッチ

links-tui-selected = 選択済み

links-tui-full-destination-name = 保存先のフルパスとファイル名

links-tui-new-url-blank-keeps = 新しい URL（空欄で保持）

links-tui-stored-url-stays-private-change-destination-to = 保存した URL は非公開です。
    両方を残すには保存先を変更してください。

links-tui-apply-revision = [ リビジョンを適用 ]

links-tui-remove-batch-only = バッチだけを削除

links-tui-save-selected = 選択項目を保存

links-tui-start-selected = 選択項目を開始

links-tui-jobs-and-files-are-preserved = ジョブとファイルは保持されます。

links-tui-duplicates-are-literal-evidence-not-identity-go = 重複の表示は文字列の一致を示し、内容の同一性は保証しません。両方を残すには戻って別々の保存先を指定してください。拒否は行ごとに表示されます。サイズは不明です。

links-tui-size-unknown = サイズ不明

links-tui-retired = 削除済み

links-tui-error = エラー

links-tui-reload = 再読み込み

links-tui-warning = 警告

links-tui-ready = 準備完了

links-tui-retired-acceptance-original-capture = 削除済みの受理記録・取り込み時の内容

links-tui-policy-prepared = ポリシーをローカルで準備しました。Ctrl+G でキューと適用範囲を確認できます。

links-tui-pending-capture = リンク操作の確認をお待ちください。取り込み内容は保持されます。

links-tui-invalid-paste = 貼り付けた内容が無効か、64 KiB を超えています。取り込み内容は保持されます。一覧を分割するか制御文字を取り除いてください。

links-tui-invalid-input = 入力が無効か、上限を超えています。項目を修正してください。下書きは保持されます。

links-tui-no-pending-config = 設定できる保留項目がありません。受理済みのジョブの設定は保持されます。

links-tui-no-pending-options = 保留項目はありません。j で各ジョブの設定を開きます。

links-tui-recipe-preview = Ctrl+G で設定をプレビューし、受け入れてからバッチを作成してください。

links-tui-incomplete-response = バッチの応答が不完全です。下書きを保持し、再試行する前に同じ操作要求を確認してください。

links-tui-batch-removed = バッチを削除しました。ジョブとファイルは保持されています。

links-tui-retry-notice = 必要な場合は同じ操作を繰り返してください。キーとリビジョンは保持されています。

links-tui-read-cancelled = 読み込みを中止しました。取り込み内容は保持されています。

links-tui-technical-error = 保存先を準備できませんでした。パスを確認してください。下書きは保持されています。技術情報（一部省略の場合あり）: { $detail }

links-tui-imported-count = { $files ->
        [one] { $files } 個のファイルを読み込みました。作成前に確認してください。ダウンロードは開始していません。
       *[other] { $files } 個のファイルを読み込みました。作成前に確認してください。ダウンロードは開始していません。
    }

links-tui-submission-counts = 受理: { $accepted } · 開始: { $started } · 拒否: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = 全体の基準リビジョン r{ $revision }

links-tui-queue-stamp = キュー { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | 保留 { $pending } 件

links-tui-entry-identity = バッチ { $id } r{ $revision } / 項目 { $entry }

links-tui-job-id = ジョブ: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = キューのスナップショット r{ $revision }: { $policy }

links-tui-queue-creation = 作成時のキュー: { $name } r{ $revision }

links-tui-append-capture = [ 取り込み内容に追加 ]

links-tui-replace-capture = [ 取り込み内容を置換 ]

links-tui-back-without-reading = [ 読み込まずに戻る ]

links-tui-jobs = ジョブ

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } 行を選択
    警告 { $warnings } 件
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = 公開診断メッセージ:

links-tui-public-diagnostic-action = 公開診断の対処方法:

links-tui-public-diagnostic-abbreviated = 公開診断はすでに短縮されています。非公開の記録は保持されています。

links-package-title = パッケージ

links-package-none = パッケージなし

links-package-legacy = 受理時のパッケージ記録なし

links-package-create = パッケージを作成

links-package-rename = パッケージ名を変更

links-package-assign = 行を割り当てる

links-package-remove = 空のパッケージを削除

links-package-unconfirmed = 編集の適用を確認できませんでした。次の操作を決める前にバッチとパッケージを確認してください。この編集は再送されません。

links-package-scope = { $action } · バッチ { $batch }、リビジョン { $revision } · 行: { $rows }

links-package-label = { $name }（ID { $id }）

links-package-row-accepted = 行 { $row } · 受理済み: { $label }

links-package-row-pending = 行 { $row } · 保留中: { $label }

links-package-heading = バッチ { $batch } のパッケージ · リビジョン { $revision }

links-package-no-origin = ジョブ { $id }: 元のバッチの記録はありません。

links-package-origin = ジョブ { $id } · バッチ { $batch } の行 { $row } から受理 · { $label }

links-package-invalid-name = [{ $code }] 名前を UTF-8 で 1～128 バイトの範囲で入力してください。制御文字と前後の空白は使用できません。

links-package-capacity = [{ $code }] このバッチにはすでに 16 個のパッケージがあります。追加する前に未使用のパッケージを削除してください。

links-package-not-found = [{ $code }] このバッチに該当するパッケージはありません。現在のパッケージ ID を確認してください。

links-package-invalid-rows = [{ $code }] このバッチから、重複しない保留行の ID を 1～128 件指定してください。

links-package-entry-accepted = [{ $code }] 受理済みの行は元のパッケージを保持します。編集対象からこの行を外してください。

links-package-not-empty = [{ $code }] 削除する前に、パッケージから保留中の行を移してください。

links-package-group = { $label } · 選択 { $selected } 件 · 保留 { $pending } 件 · 受理済み { $accepted } 件

links-package-space = { $unknown ->
        [0] 選択した保留行 · 合計 { $bytes } バイト · サイズ不明の行は 0 件です。
       *[other] 選択した保留行 · サイズ判明分の小計 { $bytes } バイト · サイズ不明 { $unknown } 件 · 合計は不明です。
    }

links-package-all-selected = 全パッケージで { $count } 件を選択しています。グループ分けしても送信順は変わりません。

links-package-tui-open = P パッケージ

links-package-tui-keys = ←→ グループ · ↑↓ 行 · Space マーク · N 作成 · R 名前変更 · A 割り当て · D 削除 · F5 更新 · Esc 戻る

links-package-tui-name-keys = Enter 確認 · Esc 戻る

links-package-tui-confirm-keys = Y 適用 · PgUp/PgDn スクロール · Esc 戻る。競合または未確認の編集がある場合は F5 で更新し、Enter で新しいリビジョンを確認します。

links-package-tui-origin = F8 取得元

links-package-tui-origin-keys = F5 更新 · ↑↓ スクロール · Esc 戻る

links-package-cli-help = バッチ内のパッケージを確認または編集します。編集には取得済みのバッチのリビジョンが必要です。

links-package-cli-list = 指定したバッチのリビジョンと一致するパッケージと行を一覧表示します。

links-package-cli-origin = ジョブに記録された元のバッチを確認します。

links-package-cli-name = パッケージ名は UTF-8 で 1～128 バイトです。前後に空白は使用できません。

links-package-cli-rows = 保留中の行 ID をカンマまたは空白区切りで指定します。

links-package-cli-revision = 取得済みのバッチのリビジョンを使用します。競合した場合は内容を確認してください。

links-package-cli-none = 指定した行だけのパッケージ割り当てを解除します。

links-package-cli-package = バッチ内のパッケージを示す正の ID です。

links-package-cli-reread = パッケージとバッチの読み取り結果でリビジョンが一致しません。バッチをもう一度確認してください。

links-package-refresh = パッケージを更新

links-package-back = 戻る

links-package-confirm = 編集を確定

links-package-name = パッケージ名

links-package-mark-row = 行のマークを切り替える

links-package-inspect-origin = 元のバッチを確認

links-package-pending = 確認を待っています…

links-package-review = パッケージの編集内容を確認

links-package-detail-stale = バッチが変更されました。適用する前にパッケージを更新し、下書きを確認してください。

links-package-marks = マークした行: { $rows }

links-package-prev = 前のグループ

links-package-next = 次のグループ

links-gui-drop-occupied = 現在の編集または保留中の操作を完了するか閉じてから、もう一度リンクをドロップしてください。表示位置と取り込み内容は保持されています。

links-gui-drop-line = ドロップした { $line } 行目は認証情報を含まない有効な HTTP(S) URL ではないか、8192 バイトを超えています。何も追加していません。

links-gui-drop-invalid = 認証情報を含まない HTTP(S) リンクを 1 件以上ドロップしてください。何も追加していません。

links-gui-drop-read-failed = ドロップしたデータを読み取れませんでした。下書きは保持されています。もう一度ドロップするか、リンク画面にコピーして貼り付けてください。

links-gui-drop-limit = 取り込み内容が 128 件または 64 KiB を超えます。一覧を短くして再度ドロップしてください。何も追加していません。

links-gui-drop-controls = 現在の取り込み内容には制御文字が含まれています。リンクをドロップする前に編集してください。何も追加していません。

links-gui-drop-prepared = ドロップしたリンクを取り込み内容に追加しました。バッチを保存する前に一覧を確認してください。

links-gui-drop-dismiss = 閉じる

clipboard-title = クリップボード

clipboard-watch = コピーしたリンクを監視する（F9）

clipboard-suspend = クリップボード監視中 · 停止（F9）

clipboard-https = HTTPS のみ

clipboard-review = コピーしたリンクを下書きに追加

clipboard-added = コピーしたリンクを下書きに追加しました。保存前に確認してください。

clipboard-unavailable = このセッションでは監視できません。リンクを下書きに貼り付けてください。

clipboard-starting = クリップボードに接続中…

clipboard-finish-editor = 現在の編集または操作を完了してから、コピーしたリンクを下書きに追加してください。

clipboard-tui-paste = F8 貼り付け
clipboard-tui-append = F8 追記
clipboard-tui-appended = 追記しました。保存前に確認してください。
clipboard-tui-ssh = SSH ではクリップボードを使えません。
clipboard-tui-reading = クリップボードの読み取り中…
clipboard-tui-paste-failed = 貼り付け失敗。内容を確認してください。
clipboard-tui-start = F9 コピーしたリンクを監視

clipboard-tui-unavailable = 手動で貼り付け · F9 監視を再試行

clipboard-tui-starting = クリップボードに接続中 · F9 停止

clipboard-tui-active = クリップボード監視中 · F9 停止

clipboard-tui-https = HTTPS、? と # を除く · Ctrl+T フィルター

clipboard-tui-http = HTTP/HTTPS、? と # を除く · Ctrl+T フィルター

clipboard-tui-review = Ctrl+Y コピーしたリンクを下書きに追加

clipboard-rule = 認証情報、クエリ、フラグメントを含まない HTTP(S) リンク。

clipboard-stopping = クリップボードの監視を停止中…

clipboard-failed = クリップボードを監視できません。このセッションのクリップボード権限を確認して再試行するか、手動で貼り付けてください。

clipboard-tui-failed = クリップボードエラー · F9 再試行、または貼り付け

clipboard-tui-permission = 権限を確認するか貼り付け · F9 再試行

clipboard-permission = システム設定で Liquid にクリップボードの読み取りを許可するか、リンクを手動で貼り付けてください。

links-metalink-invalid = Metalink 4 文書では各ファイルに、パスを含まないファイル名、ファイル全体の SHA-256、1～5 件の HTTP(S) URL が必要です。({ $code })

links-metalink-separate = 各 XML 文書は、空の取り込み欄に個別にインポートしてください。

links-metalink-reference = Metalink の SHA-256 { $hash } · 代替 URL { $count } 件

links-xml-invalid = DTD を含まない単一の UTF-8 Metalink 4 文書を使用してください。上限は 64 KiB、XML ノード数は 4096 です。({ $code })
