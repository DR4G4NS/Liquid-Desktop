## Queues. Missing translations use the English catalog.

queues-common-conflict = 選択後にデータが変わりました。下書きを保持してリビジョンまたはプレビューを更新し、もう一度確定してください。({ $code })

queues-common-unavailable = このキューは使用できません。一覧を更新し、別のキューを選んでください。ジョブとファイルは保持されます。({ $code })

queues-common-protected = General は削除できません。編集するか別のキューを作成してください。({ $code })

queues-common-in-use = ジョブまたは保留中の行がこのキューを参照しています。削除する前にジョブを移すか保留中のバッチのキューを変更してください。ファイルは保持されます。({ $code })

queues-common-capacity = 使用中のキューが上限の 32 個に達しました。使っていないキューを削除してください。General は保持されます。({ $code })

queues-common-history-capacity = 保持するキュー操作の登録が上限の 4096 件に達しました。別のプロファイルを使用してください。以前のキーは保持されます。({ $code })

queues-common-invalid = 名前が 1～128 バイトか、ジョブ上限が 1～64 か、ディレクトリが絶対パスか確認してください。({ $code })

queues-common-directory = 受理する前に保存先ディレクトリまたはその継承設定を確認してください。({ $code })

queues-common-intention-conflict = このキーは別のパラメーターに対応しています。以前の操作予定を確認するか、明示的に新しい操作を準備してください。({ $code })

queues-common-ambiguous = 一括設定と項目ごとのカスタム設定が両方指定されています。いずれか一方の形式で指定してください。({ $code })

queues-common-public-diagnostic = { $guidance }
    公開メッセージ: { $message }
    復旧操作: { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · 実行中 { $active }/{ $limit } · 待機 { $waiting } · 保留 { $held } · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = 受付優先度: { $priority }、同時実行ジョブ数の上限: { $limit }

queues-common-directory-intent = 新規受付用の設定ディレクトリ: { $directory }

queues-common-profile = 転送の基本設定: { $profile }

queues-common-global-base = 全体

queues-common-inherit = 継承。プレビューで適用値を確認してください

queues-common-policy-intent = ジョブ別レシピ: { $mode } / { $streams } ストリーム / { $rate }

queues-common-consequences = 優先度と同時実行数は受付を制御します。レシピの速度はジョブ単位です。キューの速度上限は、実行中を含むこのキューの HTTP ダウンロード間で共有します。この上限を変えても各ジョブのレシピは変わりません。

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = 引数を確認して再試行してください。

queues-cli-invalid-directory = ディレクトリが無効です。

queues-cli-unavailable = キューを使用できません。

queues-cli-effective = 新規受付時に適用するポリシー: { $mode } / { $streams } ストリーム / { $rate }

queues-cli-removed = キューを削除しました。ジョブとファイルは保持されています: { $id }

queues-cli-help-about = このプロファイルのキューです。すべてのクライアントが同じデーモンを使います。

queues-cli-help-list = キューと観測時の件数を一覧表示します。

queues-cli-help-inspect = 設定値と実際の適用値を変更せずに確認します。

queues-cli-help-create = 再送可能な操作予定でキューを作成します。ジョブは開始しません。

queues-cli-help-edit = リビジョンを明示して設定を編集します。

queues-cli-help-remove = ジョブや保留中の行がないキューを削除します。ファイルは保持されます。

queues-cli-help-assign = 停止中のジョブのキューまたは優先度を変更します。保存先は保持されます。

queues-cli-help-id = 指定したジョブまたはキューの正規形式の UUID。

queues-cli-help-name = キュー名。UTF-8 で 1～128 バイト。

queues-cli-help-revision = 観測したキューまたはジョブのリビジョン。競合時は下書きを保持します。

queues-cli-help-queue-revision = 観測した移動先キューのリビジョン。

queues-cli-help-priority = 受付優先度は low、normal、high のいずれかです。帯域は割り当てません。

queues-cli-help-active = 同時実行ジョブ数の上限は 1～64 です。すでに実行権を持つジョブは中断しません。

queues-cli-help-directory = 新規受付用のディレクトリ。受理済みのファイルは移動しません。

queues-cli-help-profile = 基本設定に使う転送プロファイルの UUID。

queues-cli-help-key = この作成操作の UUID。再送時はパラメーターを保持してください。

queues-cli-help-no-directory = ディレクトリを継承せず、明示的に未指定とします。

queues-cli-help-inherit-directory = 基本設定のディレクトリを再び継承します。

queues-cli-help-global = プロファイルとの関連付けを解除し、全体の基本設定を使います。

queues-cli-help-inherit-policy = ポリシーの各項目を継承します。割り当て時はポリシーを再適用し、保存先を維持します。

queues-cli-help-mode = 正規のモード値は auto、sequential、manual です。送信する値は変わりません。

queues-cli-help-streams = ジョブ別ストリーム上限は 1～64 です。auto では効果がある並列数を測定します。

queues-cli-help-rate = ジョブ別のバイト/秒。0 で個別の制限を解除します。上位の制限は引き続き適用されます。

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = ジョブにキューと優先度を適用しました。保存先は保持されています。

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = 現在の状態を確認しましたが、元のリクエストの結果は未確認です。再適用する前にキューと優先度を確認してください。

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = 再接続しました。選択は保持されています。元のリクエストの結果は未確認です。再適用する前に現在のジョブ状態を確認してください。

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = 再接続しました。下書きは保持されています。キューを確認し、もう一度保存して状態を照合してください。

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = UUID のリビジョンを確認しました。選択したキューと優先度は保持されています。適用前に確認してください。

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = 読み取り後にジョブが変わったか、まだ実行中です。選択は保持されています。状態が安定したら、この UUID を再取得してから適用してください。

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = この UUID は退役済みです。選択は保持されていますが、適用を受けられる実行可能なジョブはありません。

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = 確定した応答を得られず読み取りが終了しました。UUID を再取得してください。キューと優先度は保持され、変更は適用されていません。

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = プレビューにディレクトリがありません。カスタムの保存先を選ぶか、継承可能なディレクトリを設定してください。

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = プレビューがこの選択と一致しません。もう一度取得してください。下書きは保持されています。

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = キューを保存しました。既存のジョブの保存先と適用済みポリシーは保持されます。

queues-gui-queue-removed-no-files-were-deleted = キューを削除しました。ファイルは保持されています。

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = 名前は 1～128 バイト、ディレクトリは 4096 バイト以内の絶対パス、同時実行数は 1～64 としてください。カスタムポリシーには 1～64 のストリーム数と毎秒の整数バイト数を指定します。

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = キューはもう使用できません。入力内容は保持され、変更は適用されていません。

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = リビジョンと基本設定を更新しました。編集した名前、優先度、上限、レシピ、個別設定は保持されています。保存すると現在のリビジョンに適用します。

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = この UUID のリビジョンを読み取り中です。キューと優先度は保持されています。

queues-gui-edit-queue-and-inheritance = キューと継承設定を編集

queues-gui-name = 名前

queues-gui-active-job-ceiling-1-64 = 同時実行ジョブ数の上限 (1～64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = 優先度と同時実行数は今後の受付に反映されます。実行中のジョブを中断しません。ディレクトリとポリシーの指定は、新規受付時か明示的に再適用したときだけ反映されます。

queues-gui-reusable-transfer-profile = 再利用可能な転送プロファイル

queues-gui-no-recipe-global-base = レシピなし: 全体の基本設定

queues-gui-save-queue = キューを保存

queues-gui-back = 戻る

queues-gui-refresh-revision-and-base-keep-fields = 入力内容を保持してリビジョンと基本設定を更新

queues-gui-admission-priority = 受付優先度

queues-gui-queues = キュー

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = このデーモンプロファイル内のグループです。全体の上限も適用されます。取り込み済みの項目は適用済みの設定を保持し、後でキューを編集しても再解釈しません。

queues-gui-waiting-for-daemon-confirmation-draft-kept = デーモンの確認を待っています。下書きは保持されています。

queues-gui-remove-queue = キューを削除

queues-gui-confirm-removal = 削除を確定

queues-gui-queue-changed-review-it-again-before-removal = キューが変わりました。削除前にもう一度確認してください。

queues-gui-new-queue = 新しいキュー

queues-gui-back-to-links = リンクに戻る

queues-gui-back-to-downloads = ダウンロードに戻る

queues-gui-transfer-profiles = 転送プロファイル…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = 個別上限なし。共有上限は適用されます

queues-gui-no-default-directory = 既定のディレクトリなし

queues-gui-edit-queue = キューを編集

queues-gui-apply-to-job = ジョブに適用

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = ジョブのリビジョンが変わったか、まだ確認できていません。適用前にこの UUID を再取得してください。選択は保持されています。

queues-gui-refresh-job-revision-keep-selection = 選択を保持してジョブのリビジョンを更新

queues-gui-replace-directories-of-all-pending-entries = 保留中の全項目のディレクトリを置換

queues-gui-keep-every-pending-destination = 保留中の全項目の保存先を保持

queues-gui-destination-inherit-queue-directory = 保存先: キューのディレクトリを継承

queues-gui-destination-custom-path = 保存先: カスタムパス

queues-gui-review-selection-in-links = 「リンク」で選択内容を確認

queues-gui-use-when-adding = 追加時に使用

queues-gui-general-with-explicit-options = General でオプションを明示

queues-gui-row = { $name } · 実行中 { $active } · 待機 { $waiting } · 保留 { $held }

queues-gui-details = { $name } r{ $revision } · 同時実行上限: { $active } · キュー優先度: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · 最大 { $streams } ストリーム

queues-gui-rate = ジョブ別レシピの実効速度: { $rate }

queues-gui-directory-value = ディレクトリ: { $directory }

queues-gui-remove-confirmation = キュー「{ $name }」r{ $revision } を削除します。参照するジョブがない場合に限ります。ファイルは保持されます。

queues-gui-assignment-scope = ジョブ「{ $name }」に適用します。次の転送から新しいキューの共有上限が適用されます。ポリシー、各設定の出所、保存先は変わりません。

queues-gui-observation-unavailable = キューの現在値を読み取れていません。ローカルの編集は保持されています。有効なデーモンの観測値を待ってから変更を適用してください。

queues-gui-observation-last-known = 最後に確認したキューとレシピを表示しています。ローカルの編集は保持されています。デーモンから現在値を取得してから変更を適用してください。

queues-tui-input-too-long-or-contains-controls = 入力が長すぎるか、制御文字が含まれています

queues-tui-revision-refreshed-visible-fields-are-kept-save = リビジョンを更新しました。編集内容は保持されています。確認して保存すると適用されます。

queues-tui-check-name-low-normal-high-priority-jobs1 = 名前、優先度 low/normal/high、同時実行数 1～64、ディレクトリ、レシピ inherit/custom を確認してください。カスタムの場合は有効なモード、ストリーム数、速度が必要です。

queues-tui-n-new-e-edit-v-sources-p = n 新規  e 編集  v 出所  p プロファイル
    x 削除  Ctrl+D 既定値  d ダウンロード

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab 入力欄/保存/リビジョン  Enter 適用
    Esc 戻る  Ctrl+U クリア

queues-tui-x-confirm-removal-esc-enter-back = x 削除を確定  Esc/Enter 戻る

queues-tui-up-down-scroll-esc-back = ↑/↓ スクロール  Esc 戻る

queues-tui-daemon-supplied-no-field-sources-refresh = デーモンから各項目の出所が返されませんでした。更新してください。

queues-tui-admission-priority-not-bandwidth = 受付の優先度です。帯域の割り当てには影響しません。

queues-tui-waiting = 待機

queues-tui-waiting-for-daemon-queues = デーモンのキューを待っています…

queues-tui-remove-configuration-only-reassign-jobs-first-if = 設定だけを削除します。ジョブが残っている場合は先に移してください。General は保持されます。

queues-tui-profile-unavailable = プロファイルを使用できません

queues-tui-selected-profile = 選択中のプロファイル

queues-tui-arrows-cycle-none-uses-global-defaults = 矢印キーで切り替えます。未選択なら全体の既定値を使います。

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = 優先度/上限: 今後の受付。
    ディレクトリ/ポリシー: 新規受理時。
    実行中のジョブは続行。inherit はレシピを継承。

queues-tui-waiting-for-confirmation = 確認待ち…

queues-tui-queue = キュー

queues-tui-unavailable = 使用不可

queues-tui-priority = 優先度

queues-tui-policy = ポリシー

queues-tui-inherit-queue-values = キューの値を継承

queues-tui-use-form-policy = フォームのポリシーを使用

queues-tui-keep-applied-policy = 適用済みのポリシーを保持

queues-tui-directories = ディレクトリ

queues-tui-replace-all-pending-directories = 保留中のすべてのディレクトリを置換

queues-tui-keep-every-pending-destination = 保留中の全項目の保存先を保持

queues-tui-destination = 保存先

queues-tui-field-name-in-inherited-directory = 入力欄 = 継承したディレクトリ内の名前

queues-tui-explicit-form-path = フォームで明示したパス

queues-tui-destination-and-file-are-preserved = 保存先とファイルは保持されます

queues-tui-accept-preview = [ プレビューを受理 ]

queues-tui-apply = [ 適用 ]

queues-tui-preview = [ プレビュー ]

queues-tui-refresh-revisions-keep-options = [ オプションを保持してリビジョンを更新 ]

queues-tui-explicit-general-no-inheritance = [ General を明示、継承なし ]

queues-tui-pending-options-confirm-afterward = 保留中のオプションです。後で確定してください。

queues-tui-local-capture-choosing-queue-does-not-create = ローカルの取り込みです。キューを選んでも作成しません。

queues-tui-new-download-choosing-queue-does-not-add = 新規ダウンロードです。キューを選んでも追加されません。

queues-tui-preview-to-see-resolved-values-and-sources = プレビューで解決後の値と出所を確認できます。

queues-tui-custom = カスタム

queues-tui-every-pending-destination-is-kept = 保留中の全項目の保存先を保持します

queues-tui-no-inheritable-directory = 継承可能なディレクトリなし

queues-tui-enter-accept-v-sources-per-field = Enter 受理  v 項目別の出所

queues-tui-esc-then-o-preview-apply-reset = Esc の後に O: 適用/リセットのプレビュー

queues-tui-arrows-space-changes-tab-selects-action = 矢印/Space 変更  Tab 操作を選択

queues-tui-confirmed = 受領記録を確認しました。

queues-tui-observation-required = 有効な現在の観測値がありません。下書きを保持し、デーモンの一覧を取得してからリビジョンを更新してください。

queues-tui-catalog-current = デーモンの現在の一覧です。

queues-tui-catalog-last-known = 最後に確認した一覧です。リビジョンは更新されていません。

queues-tui-catalog-unavailable = 一覧を取得できません。デーモンの応答をお待ちください。

queues-tui-list-row = { $name }  { $active }/{ $limit }  待機 { $waiting }

queues-tui-global = 全体

queues-tui-field-name = 名前

queues-tui-field-priority = 優先度 low/normal/high

queues-tui-field-active = 実行中のジョブ数 1..64

queues-tui-field-directory = ディレクトリ inherit/none/path

queues-tui-field-policy = ポリシー inherit/custom

queues-tui-field-mode = モード inherit/auto/sequential/manual

queues-tui-field-streams = ストリーム数 inherit/1..64

queues-tui-field-rate = ジョブ別速度 inherit/0=個別上限なし

queues-tui-field-profile = プロファイル none/UUID (矢印キー)

queues-tui-save = [ 保存 ]

queues-tui-refresh-revision = [ 入力内容を保持してリビジョンを更新 ]

queues-tui-refresh-timeout = 記録の更新がタイムアウトしました。選択を保持して、この UUID を再取得してください。

queues-tui-record-retired = 記録は退役済みです。編集した選択を保持し、ライブラリで受領記録を確認してください。割り当ては無効です。

queues-tui-refresh-mismatch = 取得した記録が取り込み時の UUID またはリビジョンと一致しません。選択を保持して再取得してください。

queues-tui-original-unproven = 現在の状態を確認しました。元のリクエストが受理されたかは未確認です。再適用前に確認してください。

queues-tui-preview-mismatch = プレビューの識別情報が予期したものと異なります。更新してから再度プレビューしてください。

queues-tui-technical-error = 操作を完了できませんでした。編集内容を保持し、状態を確認してから再試行してください。技術情報 (一部省略の場合あり): { $detail }

queues-tui-diagnostic-title = 操作の診断。下書きは保持されています

queues-tui-diagnostic-help = ↑/↓ スクロール  v/Esc/Enter 適用せず戻る

queues-tui-diagnostic-open = v 編集内容を保持して診断の全文を表示

queues-common-aggregate = キューの共有速度: { $rate }

queues-common-no-queue-cap = キューの上限なし

queues-common-rate-entry-error = キューの上限は 0～1099511627776 B/秒の整数で入力してください。0 で共有上限を解除します。

queues-common-invalid-rate = キューの共有速度が無効です。1～1099511627776 B/秒で入力するか、制限を解除してください。({ $code })

queues-common-rate-field = キュー上限 (B/秒、0 = なし)

queues-common-rate-scope = このキューで実行中の全 HTTP ダウンロードがこの上限を共有します。他の上限も適用されます。

queues-cli-help-aggregate-rate = このキューの HTTP ペイロードの共有上限 (バイト/秒)。0 で解除します。実行中と今後の転送に適用されます。
