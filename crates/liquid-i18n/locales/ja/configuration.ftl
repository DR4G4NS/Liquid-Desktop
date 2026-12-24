## Configuration. Missing translations use the English catalog.

configuration-common-conflict = 設定が変わりました。リビジョンを更新し、もう一度プレビューしてから適用してください。下書きは保持されています。コード: { $code }

configuration-common-preview-required = 適用する前に、同じ操作予定についてデーモンにプレビューを要求して内容を確認してください。コード: { $code }

configuration-common-profile-unavailable = プロファイルはもう使用できません。下書きを保持し、現在のプロファイルを確認してから別のものを選んでください。コード: { $code }

configuration-common-profile-in-use = このプロファイルを使用中のキューがあります。削除する前に、そのキューに別のレシピを選んでください。コード: { $code }

configuration-common-profile-capacity = プロファイル数または履歴件数の上限に達しました。新たな操作を登録する前に保持中の記録を確認してください。コード: { $code }

configuration-common-invalid-profile = 名前は制御文字のない 1～128 バイトとし、各項目に有効なオプションを指定してください。コード: { $code }

configuration-common-directory = ディレクトリは 512 バイト以内で、存在する絶対パスを指定してください。保存先を継承する場合は、選択した継承元のいずれかにディレクトリが必要です。コード: { $code }

configuration-common-no-parent = 全体の既定値には継承元がありません。明示的に値を指定してください。プロファイルとキューは継承できます。コード: { $code }

configuration-common-job-busy = オプションを変更する前にジョブを一時停止し、書き込みバリアの完了を待ってください。コード: { $code }

configuration-common-destination-started = この転送にはすでに保存先があります。そのままにするか、別のファイルに保存するための新しい操作を登録してください。コード: { $code }

configuration-cli-directory = ディレクトリ: { $value } ({ $origin })

configuration-cli-input = { $message } 引数を確認して再試行してください。コード: { $code }

configuration-cli-invalid-directory = 無効なディレクトリ

configuration-cli-invalid-destination = 無効な保存先

configuration-cli-profile-unavailable = 転送プロファイルを使用できません

configuration-cli-no-parent = 全体の既定値には継承元がありません

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = 別の下書きを保持し、名前と識別情報を表示しています。「プロファイル」を開く前に保存するか、明示的に破棄してください。

configuration-gui-apply-mismatch = 応答が適用対象のジョブとリビジョンに一致しません。適用を確認できていません。下書きを保持し、この UUID を確認してください。

configuration-gui-apply-this-preview = このプレビューを適用

configuration-gui-back = 戻る

configuration-gui-back-keep-edit = 編集を保持して戻る

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = カスタム項目とディレクトリの絶対パスを確認してください。「継承」と「個別上限またはディレクトリなし」の明示指定は異なります。

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = 設定を保存しました。ジョブとバッチに適用済みのオプションは保持されています。

configuration-gui-confirm-removal = 削除を確定

configuration-gui-continue-editing = 編集を続ける

configuration-gui-daemon-preview = デーモンのプレビュー

configuration-gui-discard-local-edit = ローカルの編集を破棄

configuration-gui-draft-changed-request-a-new-preview = 下書きが変わりました。新しいプレビューを要求してください。

configuration-gui-draft-defaults = 全体の転送既定値 r{ $revision }

configuration-gui-draft-profile = 転送プロファイル「{ $name }」 · { $identity }

configuration-gui-edit-profile = プロファイルを編集

configuration-gui-edit-transfer-profile = 転送プロファイルを編集

configuration-gui-effective-job-options = ジョブに実際に適用されるオプション

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = 別の設定を開く前に、現在のフォームを完了するか戻ってください。入力した値は保持されます。

configuration-gui-global-transfer-defaults = 全体の転送既定値

configuration-gui-invalid-options = ストリーム数は 1～64、速度は最大 1 TiB/秒までのバイト/秒で整数を入力してください。空欄または 0 で個別上限を明示的に解除します。「継承」は上位の設定値を使います。

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = ジョブが変わりました。下書きは保持されています。適用前にこの UUID のリビジョンを更新してください。

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = 保持

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = 「保持」は値と出所を維持し、「リセット」は現在の継承元から取得し、「カスタム」は例外を作ります。まずデーモンのプレビューを確認してから適用してください。

configuration-gui-new = 新規

configuration-gui-new-profile = 新しいプロファイル

configuration-gui-no-own-cap = 個別上限なし

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = リビジョンと出所を記録してオプションを適用しました。実行は再始動していません。

configuration-gui-preview-effective-options = 適用されるオプションをプレビュー

configuration-gui-preview-mismatch = プレビューが選択した UUID およびリビジョンと一致しません。入力内容を保持し、新しいプレビューを要求してください。

configuration-gui-preview-policy = { $mode } · 最大 { $streams } ストリーム · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = プロファイルはもう使用できません。入力内容は保持され、変更は適用されていません。

configuration-gui-profile-mode = { $mode } · 最大 { $streams } ストリーム

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = プロファイル

configuration-gui-proposed-destination = 提案された保存先: { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = この UUID のリビジョンを読み取っています。編集内容は保持されています。

configuration-gui-refresh-revision-and-base-keep-fields = 入力内容を保持してリビジョンと基本設定を更新

configuration-gui-remove-confirmation = プロファイル「{ $name }」r{ $revision } を削除します。キューが使用中の場合は拒否されます。ファイルとジョブは保持されます。

configuration-gui-remove-profile-2 = プロファイルを削除…

configuration-gui-reply-mismatch = 応答がこの設定操作に一致しません。下書きを保持し、再試行前にリビジョンを確認してください。

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = リビジョンと基本設定を更新しました。名前、「保持/継承/カスタム」の選択と各値は保持されています。保存または再プレビューの前に確認してください。

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = リビジョンを確認しました。「保持/継承/カスタム」の選択と入力値は保持されています。もう一度プレビューしてから適用してください。

configuration-gui-save-configuration = 設定を保存

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = 確定した応答を得られず読み取りが終了しました。この UUID を再取得してください。入力内容は保持され、変更は適用されていません。

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = 読み取り後にさらに新しい変更がありました。入力内容は保持されています。適用前にこの UUID を再取得してください。

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = デーモンプロファイル内の転送レシピです。プロセスやアカウントは作成しません。レシピや全体の既定値を変えても受理済みのジョブやバッチの設定は変わりません。

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = この UUID は退役済みです。下書きは保持されていますが、これらのオプションを適用できるジョブはありません。

configuration-gui-transfer-profile-name = 転送プロファイル名

configuration-gui-transfer-profiles = 転送プロファイル

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = 名前は制御文字のない 1～128 バイトとし、各項目に有効な値を入力してください。

configuration-gui-waiting-for-confirmation-the-form-is-kept = 確認待ちです。フォームの内容は保持されています。

configuration-tui-n-new-e-edit-v-sources-x = n 新規  e 編集  v 出所  x 削除
    Esc 設定  q 終了

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab 保存/更新/破棄  Enter 選択
    Esc 保持して設定に戻る

configuration-tui-x-confirm-removal-esc-keep = x 削除を確定  Esc 保持

configuration-tui-up-down-scroll-esc-back = ↑/↓ スクロール  Esc 戻る

configuration-tui-n-new-e-edit-v-sources-x-2 = n 新規  e 編集  v 出所  x 削除
    d 既定値  Esc キュー  q 終了

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab 入力欄/保存/リビジョン  Enter 適用
    inherit=継承、0=制限なし  Esc 戻る

configuration-tui-x-confirm-removal-esc-back = x 削除を確定  Esc 戻る

configuration-tui-transfer-profiles = 転送プロファイル

configuration-tui-transfer-defaults = 転送の既定値

configuration-tui-transfer-profile = 転送プロファイル

configuration-tui-save = [ 保存 ]

configuration-tui-refresh-revision-keep-fields = [ 入力内容を保持してリビジョンを更新 ]

configuration-tui-discard-edits-reload-observed = [ 編集を破棄して観測値を再読み込み ]

configuration-tui-discard-edit-return-to-list = [ 編集を破棄して一覧に戻る ]

configuration-tui-a-apply-preview-esc-edit-up-down = a プレビューを適用  Esc 編集
    ↑/↓ スクロール

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab 入力欄/プレビュー/リビジョン  Enter 選択
    keep=適用値  inherit=レシピ  Esc 戻る

configuration-tui-apply-selected-fields-only = 選択した項目だけを適用:

configuration-tui-input-invalid = 入力が長すぎるか、制御文字が含まれています。下書きを保持して該当項目を修正してください。

configuration-tui-fields-invalid = inherit またはモード/ストリーム 1..64/速度 0 以上を指定してください。ディレクトリは inherit、none、絶対パスのいずれかです。入力を修正してください。

configuration-tui-defaults-cannot-inherit = 全体の転送既定値は継承できません。モード、ストリーム数、速度、ディレクトリを明示的に指定してください。

configuration-tui-profile-invalid = 名前は 1～128 バイトとし、各項目に有効な値を入力してください。下書きは保持されています。

configuration-tui-preview-identity = プレビューの識別情報が予期したものと異なります。更新してから再度プレビューしてください。

configuration-tui-refresh-timeout = 記録の更新がタイムアウトしました。変更案を保持してこの UUID を再取得してください。

configuration-tui-retired = 記録は退役済みです。変更案を保持してライブラリで受領記録を確認してください。適用は無効です。

configuration-tui-refresh-identity = 取得した記録が取り込み時の UUID またはリビジョンと一致しません。変更案を保持して再取得してください。

configuration-tui-acceptance-unproven = 現在の状態を確認しました。元の受付結果は未確認です。再度プレビューしてから適用してください。

configuration-tui-patch-invalid = keep、inherit、または値を指定してください。ディレクトリは keep、inherit:name、絶対パスのいずれかです。入力を修正してください。

configuration-tui-inspection-technical = 記録を読み取れませんでした。下書きを保持し、この UUID を再取得してください。技術情報 (一部省略の場合あり): { $detail }

configuration-tui-caps-stay = 0 = ジョブ別上限なし。全体、ホスト、キューの上限は有効です。

configuration-tui-job-options-scope = ディレクトリ: 世代 0、成果物なし。上限は維持。

configuration-tui-default-mode = モード

configuration-tui-default-streams = ストリーム数

configuration-tui-default-rate = ジョブ別速度 (0=個別上限なし)

configuration-tui-default-directory = ディレクトリ none/path

configuration-tui-profile-name = 名前

configuration-tui-profile-mode = モード inherit/auto/sequential/manual

configuration-tui-profile-streams = ストリーム数 inherit/1..64

configuration-tui-profile-rate = 速度 inherit/0..

configuration-tui-profile-directory = ディレクトリ inherit/none/path

configuration-tui-patch-mode = モード keep/inherit/value

configuration-tui-patch-streams = ストリーム数 keep/inherit/1..64

configuration-tui-patch-rate = 速度 keep/inherit/0..

configuration-tui-patch-directory = ディレクトリ keep/inherit:name/path

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = ディレクトリ: { $directory }

configuration-tui-no-directory = なし

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    レシピのみ。このレシピを使うキューを先に再割り当てしてください。

configuration-tui-preview-fields = [ 選択した項目をプレビュー ]

configuration-tui-preview-destination = 保存先: { $destination }

configuration-tui-waiting = 確認待ち…

pc-term-status = { $phase } / r{ $revision } / エポック { $epoch }

pc-term-cohort = 対象群: { $total }、保留: { $pending }、一時停止: { $paused }

pc-term-settled = 続行: { $continued }、スキップ: { $skipped }

pc-term-intent = 操作予定: { $action } { $id }

pc-term-refreshed = 状態を更新しました。

pc-term-confirmed = 操作を確認しました。スキップされたジョブは個別に再開する前に確認してください。

pc-term-indeterminate = 結果は未確認です。F5 で該当する受領記録を読み取ります。同じ操作は再送しません。

pc-term-await-barrier = 一時停止中: 書き込みと公開のバリアを待っています。

pc-term-await-receipt = デーモンの受領記録を待っています。

pc-term-discarded = 追跡を破棄しました。デーモンの操作は再送もキャンセルもしていません。別の操作を行う前に状態を確認してください。

pc-term-refresh-first = プロファイルを変更する前に保留中の結果を確認し、状態を更新してください。

pc-term-wait-barrier = 続行する前にバリアの完了をお待ちください。

pc-term-wait-ack = デーモンの受領記録を待っています。バリアの完了はまだ確認できていません。

pc-term-title = Liquid | プロファイル制御

pc-term-unavailable = 状態を取得できません。更新してください。

pc-term-schedule-review = スケジュールの確認が必要です。新規受付は停止中です。Esc の後に F7 で確認または無効化できます。手動のプロファイル制御は開いたままの場合があります。

pc-term-stale = 最後に取得した状態です。操作前に更新してください。

pc-term-held = 保留と個別の一時停止はそのまま維持します。

pc-term-may-skip = 続行時に対応が必要なジョブはスキップされる場合があります。

pc-term-pause = プロファイルの転送を一時停止

pc-term-continue = 対象群の転送と受付を再開

pc-term-refresh = 更新して状態を照合

pc-term-discard = 未確認の操作予定を破棄

pc-term-footer = Tab/矢印 操作  Enter 適用  F5 更新
    Esc 戻る  PageUp/PageDown 情報

pc-term-help = プロファイル全体の転送を一時停止し、復旧可能な対象ジョブを続行します。

pc-term-help-show = 受付、バリア、直近のプロファイル操作結果を表示します。

pc-term-help-pause = 進行中の転送を一時停止し、新規開始を止めます。保留中のジョブはそのままです。

pc-term-help-continue = 受付を再開し、一時停止した対象群のうち復旧可能なジョブだけを再開します。

pc-term-help-request-id = この操作予定の UUID。応答が失われた場合は --revision も保持してください。

pc-term-help-revision = 観測済みのプロファイル制御リビジョン。省略時は 1 回だけ読み取ります。

pc-term-unexpected = プロファイル制御の応答が予期した内容と異なります。操作前に更新してください。

pc-term-reconcile = profile-control show を確認し、次の引数を保持してください:

pc-term-unconfirmed = プロファイル操作の結果が未確認です。

pc-term-keep-paused = 手動の一時停止を維持

pc-term-keep-paused-scope = この一時停止は手動扱いになります。次のスケジュール時間帯に入っても転送は一時停止のままです。

browser-settings-title = ブラウザー連携

browser-settings-description = ホストのインストール状況と連携先のプロファイル

browser-gui-keyboard = Tab で操作を切り替え · F5 で更新 · Esc で設定に戻る

browser-tui-help = F5 で更新 · ↑/↓ でスクロール · Esc で戻る

browser-cli-help-status = デーモンを起動せずに、ローカルのホストのインストール状況を確認します。

browser-status-loading = インストール状況を確認中…

browser-status-idle = 「更新」を選んで、ローカルのインストール状況を確認してください。

browser-status-refresh = 更新

browser-phase-unsupported = このプラットフォームではホストの診断を利用できません。

browser-phase-absent = このユーザーには Liquid のホストがインストールされていません。

browser-phase-partial = ホストのインストールが完了していません。

browser-phase-installed = ホストのインストールファイルを検証しました。

browser-phase-conflict = ホストのインストール先に競合するファイルがあります。

browser-phase-removing = ホストの削除は完了していません。

browser-role-executable = ホストの実行ファイル

browser-role-chromium = Chromium のマニフェスト

browser-role-firefox = Firefox のマニフェスト

browser-role-binding = プロファイルとの関連付け

browser-state-missing = 見つかりません

browser-state-owned = 検証済み

browser-state-foreign = このインストールの対象外

browser-state-modified = 変更されています

browser-artifact-line = { $role } · { $state }

browser-profile-matches = ホストは現在のプロファイルに関連付けられています。

browser-profile-differs = ホストは別のプロファイルに関連付けられています。

browser-environment-matches = ホストは現在のデータディレクトリを使用しています。

browser-environment-differs = ホストは別のデータディレクトリを使用しています。

browser-next-absent = liquid-native-install plan でパスとアクセス権を確認してください。

browser-next-partial = インストール ID を指定して修復する前に liquid-native-install doctor を実行してください。

browser-next-installed = 連携先のブラウザーで拡張機能を開き、接続をテストしてください。

browser-next-conflict = liquid-native-install doctor を実行して、競合するファイルを特定してください。

browser-next-removing = liquid-native-install doctor を実行し、元のインストール ID を使って削除を完了してください。

browser-error-busy = 操作を実行中です。完了してから更新してください。

browser-error-profile = 有効な Liquid プロファイルを選んでください。

browser-error-installation = インストール記録を検証できませんでした。liquid-native-install doctor で確認してください。

browser-error-permission = インストール先へのアクセスが拒否されました。ユーザーのアクセス権を確認してください。

browser-error-unavailable = ローカルの診断を利用できません。もう一度更新してください。

browser-status-last = 最後に確認できた日時

browser-settings-local-group = ローカル設定

browser-setup-plan = インストール内容を確認

browser-setup-apply = インストールを確定

browser-setup-review-removal = 削除内容を確認

browser-setup-remove = 削除を確定

browser-setup-intake = ブラウザーから受け取ったリンクの保存先ディレクトリ

browser-setup-cancel = 破棄

browser-setup-unsupported = Liquid から登録するには、このプラットフォームに対応したインストーラーが必要です。

browser-setup-invalid-profile = 登録を準備する前に有効なプロファイルを選んでください。

browser-setup-invalid-directory = 既存のディレクトリの絶対パスを指定してください。

browser-setup-host-missing = Liquid の実行ファイルと同じディレクトリに liquid-native-host をインストールし、インストール内容をもう一度確認してください。

browser-setup-busy = 登録操作を実行中です。完了を待ってから状態を更新してください。

browser-setup-changed = プロファイル、ファイル、ホストの診断結果を確認してください。確定する前に新しいプレビューを確認してください。

browser-setup-unavailable = ユーザー単位の登録にアクセスできませんでした。アクセス権を確認して状態を更新してください。

browser-setup-receive = プロファイル { $profile } が { $path } でリンクを受け取ります。

browser-setup-targets = Liquid がこのユーザー向けに登録するファイル

browser-setup-path = { $path }

browser-setup-review-apply = 確定すると、表示されたパスにホストと 2 つのマニフェストを登録します。

browser-setup-plan-id = 登録計画のダイジェスト: { $id }

browser-setup-review-remove = 確定すると、インストール { $id } が管理する 4 個のファイルを削除します。ジョブとダウンロードは保持されます。

browser-setup-installed = ホストを登録しました。ブラウザーで拡張機能を開き、接続を確認してください。

browser-setup-removed = このユーザーのホスト登録を解除しました。
