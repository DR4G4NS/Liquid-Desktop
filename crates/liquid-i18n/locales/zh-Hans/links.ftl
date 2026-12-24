## Links. Missing translations use the English catalog.

links-common-conflict = 批次已更改。请刷新修订版本，保留草稿并重新确认。（{ $code }）

links-common-invalid-batch = 请检查名称、目录和列表，最多 64 KiB、128 个非空行。（{ $code }）

links-common-invalid-url = 请使用 URL 中不含凭据的 HTTP 或 HTTPS 直链，并在接纳前检查该条目。（{ $code }）

links-common-invalid-edit = 无法应用修改。请刷新批次并检查其中的待处理条目。（{ $code }）

links-common-unavailable = 此批次已不可用，请刷新列表。已接纳的任务会保留。（{ $code }）

links-common-capacity = 已达到批次或已保留请求的数量上限。请先检查已保存的批次，再创建新批次。（{ $code }）

links-common-entry-accepted = 此条目已有已接纳的任务。请打开该任务进行控制，原始收集数据会保留。（{ $code }）

links-common-empty-selection = 请至少选择一行待处理条目后再接纳批次。（{ $code }）

links-common-destination-conflict = 多个条目使用了同一个目标。请重命名其中一项或取消选择，文件不会被覆盖。（{ $code }）

links-common-reference = 无法确认已接纳任务的引用。请刷新批次，避免创建替代任务。（{ $code }）

links-common-queue-unavailable = 队列已不可用。请另选队列并检查选项后再应用。（{ $code }）

links-common-input-selection = 请选择 1 至 8 个 UTF-8 文本文件。

links-common-input-path = 请选择路径较短的文件（最多 4096 字节）。

links-common-input-regular = 请选择普通文件。目录、符号链接、设备和管道均不可导入。

links-common-input-size = 输入超过 64 KiB，请拆分文件或选中的内容。

links-common-input-utf8 = 请将列表保存为 UTF-8 文本，可带前置 BOM。

links-common-input-controls = 每行一个链接。除了 CR 和 LF，不得含有其他控制字符。

links-common-input-lines = 输入超过 128 个非空行，请拆分列表。

links-common-input-empty = 输入内容中没有链接行，请选择其他列表。

links-common-input-read = 无法读取完整且稳定的输入。请检查访问权限后重试。

links-common-input-cancelled = 导入已取消。

links-common-input-busy = 上次导入尚未结束，请稍后再导入。

links-common-input-file = 文件 { $index }：{ $message }

links-common-status-accepted = 已保存到队列

links-common-status-started = 开始请求已受理

links-common-status-already-accepted = 已受理

links-common-status-rejected = 已拒绝

links-common-duplicate-url = 输入的 URL 文本完全相同

links-common-duplicate-destination = 相同目标

links-common-duplicate-entry = 行 { $id }

links-common-duplicate-job = 任务 { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    公开消息：{ $message }
    恢复操作：{ $action }
    { $notice }

links-common-diagnostic-abbreviated = 公开诊断信息已缩短，私有记录已保留。

links-cli-input = { $message } ({ $code })

links-cli-queue-required = 请使用 --queue 自定义批次选项。

links-cli-invalid-directory = 目录无效。

links-cli-directory-choice = 请指定 --directory 或 --inherit-directory。

links-cli-directory-required = 请提供 --directory。

links-cli-input-worker = 无法在限制范围内读取输入。请检查访问权限后重试。

links-cli-edit-required = 请提供 --output 或 --url。

links-cli-list-empty = 没有批次。可运行 links create 或在终端界面打开“链接”。

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = 批次快照：{ $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = 文件夹：{ $path }

links-cli-retired = 接纳记录 { $id } r{ $revision } 已移除。原始收集数据已保留，目前没有对应的任务。

links-cli-pending-options-only = 批次当前的配置仅描述待处理的条目，无法据此确定任务以往的选项。

links-cli-pending-queue = 待处理条目已应用的队列和优先级：{ $queue } / { $priority }

links-cli-origins = 策略：{ $policy }，目录：{ $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = 大小：未知

links-cli-size = 读取到的大小：{ $bytes } 字节

links-cli-job = 已接纳的任务：{ $id }

links-cli-current = 当前任务：{ $id } r{ $revision } / { $state }

links-cli-current-options = 当前选项：{ $mode } / { $streams } / { $rate }

links-cli-current-queue = 当前队列：{ $queue } / { $priority }

links-cli-current-unavailable = 当前选项不可用，不能据原始收集记录推断当前选项。

links-cli-result = 行 { $id }：{ $status }

links-cli-removed = 已移除批次 { $id }，任务和文件均已保留

links-cli-capture-path = 最初收集时的目标：{ $path }

links-cli-current-path = 当前目标：{ $path }

links-cli-pending-path = 待处理条目的目标：{ $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = 每行一个链接。粘贴不会启动下载。

links-gui-package-name = 批次名称

links-gui-existing-destination-directory = 已有的目标目录

links-gui-utf-8-file-path = UTF-8 文件路径

links-gui-leave-empty-to-keep-the-private-link = 留空以保留私有链接

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = 每批次最多接受 64 KiB 文本且不能含 NUL 字符，请缩短输入。

links-gui-batch-prepared-for-review-no-downloads-have-been-started = 批次已准备好供检查，尚未启动任何下载。

links-gui-review-changes-saved = 审核更改已保存。

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = 已保存待处理条目的选项。已接纳的任务保留其配置。

links-gui-batch-restored-from-the-daemon = 已从守护进程恢复批次。

links-gui-batch-removed-jobs-and-files-are-kept = 批次已移除，任务和文件均已保留。

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = 守护进程未返回预期的检查结果，请重新载入批次。

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = 请等待当前操作完成，或保存或放弃修改后再导入。已收集的内容会保留。

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = 最多选择 8 个 UTF-8 链接文件。此次未载入任何文件。

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = 正在后台读取文件。导入仅准备文本，选择“检查”后才会保存批次。

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = 请输入 UTF-8 链接列表或 Metalink 4 文件的路径。

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = 导入前请先确认或取消批次选项，已收集的内容会保留。

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = 导入前请先保存或放弃条目修改，已收集的内容会保留。

links-gui-import-utf-8-link-files = 导入 UTF-8 链接文件

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = 无法打开文件选择器。请使用“输入路径”来载入文件。

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = 导入已取消，可以编辑已收集的内容。若系统仍在结束读取，请稍后再导入。

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = 读取期间收集内容已更改。修改已保留，请重新导入并检查。

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = 请先完成请求，或保存或放弃当前修改，再粘贴其他批次。原先收集的内容已保留。

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = 已有收集内容使用不同的队列、继承方式或策略，因此保留原内容，本次文本未保存。请检查或清空已有文本，然后使用“添加”选项重新复制并粘贴链接。

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = 已粘贴的内容可供检查，单项下载表单已保留。

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = 合并后的内容超过 64 KiB。原输入已保留，请在“链接”中缩短或替换文本。

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = 条目有未保存的修改，请先保存或放弃修改再离开。

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = 请输入链接、批次名称和现有文件夹。文本最多 64 KiB。

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = 已没有待处理的条目，或批次标识已更改。修改后的选择已保留，未应用任何更改。

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = 本地选择已保留。执行检查后，守护进程将固定这些值，目前尚未下载任何内容。

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = 选择期间批次已更改。请重新打开并检查，未应用任何选项。

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = 请选择“常规”或其他队列以重新配置，之前的检查结果已保留。

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = 确认内容已与批次不符，或已没有待处理的条目。请重新检查。

links-gui-save-or-discard-the-edit-before-changing-entries = 请先保存或放弃修改，再切换条目。

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = 请输入不含路径分隔符的文件名以及现有目录。守护进程会检查目标。

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = 请先保存或放弃条目修改，再接纳批次。

links-gui-save-or-discard-the-edit-before-removing-the-batch = 请先保存或放弃修改，再移除批次。

links-gui-custom-policy-for-pending-entries = 待处理条目的自定义策略

links-gui-stream-ceiling-1-64 = 并发流上限（1–64）

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = 速率（字节/秒，留空或填 0 表示无单独上限）

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = 自定义策略不完整或无效，确认前请更正字段。

links-gui-custom-policy = 自定义策略

links-gui-confirm-pending-entry-options = 确认待处理条目的选项

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = 其他客户端更改了批次。请保留原选项，重新载入并检查后再选择。此次确认不会生效。

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = 所有待处理条目的目录都会被替换，包括自定义目录。文件名全部保留，已接纳的条目及其文件保持不变。

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = 每一行的目标路径及其来源都会保留。仅更改待处理条目的队列、优先级和策略。

links-gui-no-directory-choose-again = 没有目录，请重新选择

links-gui-keep-previous-options = 保留之前的选项

links-gui-refresh-revision-preview-keep-fields = 刷新修订版本和预览，保留字段

links-gui-import-files = 导入文件…

links-gui-enter-path = 输入路径

links-gui-append-to-capture = 追加到捕获内容

links-gui-replace-capture = 替换捕获内容

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = 导入 UTF-8 链接列表或一份 Metalink 4 文档。最多 64 KiB、128 个条目。

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = 载入成功会替换当前收集的文本。若取消或发生错误，则保留原文。

links-gui-link-file = 链接文件

links-gui-load-file = 加载文件

links-gui-no-directory = 无目录

links-gui-destination-directory = 目标目录

links-gui-prepare-a-batch = 准备批次

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = 每行粘贴一个链接，最多 128 个条目、64 KiB。选择“检查”会保存草稿，暂不开始下载。文件大小仍未知。

links-gui-package = 批次

links-gui-batch-links-one-per-line = 批次链接，每行一个

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = 粘贴内容超过 64 KiB 或含 NUL，未插入任何文本。请缩短文本或移除 NUL。

links-gui-review-batch = 审核批次

links-gui-batch-queue-and-inheritance = 批次队列与继承设置…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = 队列、方案或全局基准已更改。请重新请求预览。文本、名称、目录和重试标识均已保留。

links-gui-saved-batches = 已保存的批次

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = 已准备好的批次将显示在此处。使用同一配置文件的任何客户端均可重新打开。

links-gui-reopen = 重新打开

links-gui-record-not-observed-reload = 尚未读取记录，请重新加载

links-gui-unknown-size = 大小未知

links-gui-edit = 编辑

links-gui-batch-entries = 批次条目

links-gui-edit-selected-entry = 编辑选定条目

links-gui-back-to-entries = 返回条目列表

links-gui-invalid-origin-correct-this-entry-s-link = 来源无效，请修正此条目的链接。

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = 这些条目的文本相同，文件内容可能不同。可设置不同目标以保留两者，系统不会静默跳过条目。

links-gui-replace-link-optional = 替换链接（可选）

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = 留空可保留私有链接。守护进程将验证替换链接，此处仅显示当前来源。

links-gui-save-entry-changes = 保存条目更改

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = 有未保存的修改。接纳批次时仅使用已保存的检查结果。

links-gui-discard-local-edit = 放弃本地编辑

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = 任务记录已移除，以下字段显示批次最初保存的数据。文件已保留，查看此回执不会启动或恢复任务。

links-gui-view-receipt-in-library = 在资料库中查看回执

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = 此条目已有对应任务。更改批次的检查结果不会修改其文件或创建副本。

links-gui-open-job-in-downloads = 在下载中打开任务

links-gui-job-record = 任务记录

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = 请按 UUID 查看任务或重新载入批次以获取当前记录。已收集的内容会保留，不会启动另一项下载。

links-gui-batches-new = 批次 / 新建

links-gui-save-or-discard-the-edit-before-returning-to-batches = 请先保存或放弃修改，再返回批次列表。

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = 这些选项已保存。编辑队列不会修改批次，选择“重新配置”时，仅待处理的条目会采用新修订版本。

links-gui-select-all = 全选

links-gui-deselect-all = 取消全选

links-gui-remove-batch = 移除批次…

links-gui-reconfigure-pending-queue-and-options = 重新设置待处理条目的队列及选项…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = 其他客户端更改了批次。本地修改已保留，重新载入时将以当前检查结果替换这些字段。

links-gui-confirm-remove-this-batch = 确认移除此批次

links-gui-keep-batch = 保留批次

links-gui-save-selected-in-queue = 将所选条目保存到队列

links-gui-add-and-start-selected = 添加并启动所选条目

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = “保存”会保留新条目，暂不启动。“添加并开始”还会启动这些条目已接纳的暂缓任务，其他已接纳的任务不会重新启动。

links-gui-links-and-batches = 链接与批次

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = 正在等待守护进程确认。此请求已保留，请勿再发送其他操作。

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = 正在本地读取。您可以前往“下载”控制任务，读取结束前会保留已收集的内容。

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = 系统正在完成读取取消操作。可以修改已收集的内容，新的导入须等上次读取结束。

links-gui-cancel-read = 取消读取

links-gui-retry-the-same-request = 重试同一请求

links-gui-pending-entry-options = 待处理条目的选项

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = 常规 · 这里显示待处理条目保存的显式选项，无法据此推断已接纳任务当时的选项

links-gui-review-updated = 审核内容已更新。

links-gui-included = 已纳入

links-gui-excluded = 已排除

links-gui-included-2 = 已纳入

links-gui-include = 纳入

links-gui-captured-file-name = 捕获的文件名

links-gui-file-name = 文件名

links-gui-captured-directory = 捕获的目录

links-gui-this-entry-s-directory = 此条目的目录

links-gui-discard-edit-and-reload = 放弃编辑并重新加载

links-gui-reload-review = 重新加载审核内容

links-gui-import-complete = { $files ->
        [one] 已导入一个文件。请检查文本并选择“检查批次”。尚未启动下载。
       *[other] 已导入 { $files } 个文件。请检查文本并选择“检查批次”。尚未启动下载。
    }

links-gui-submission-summary = 新接纳：{ $accepted } · 已启动：{ $started } · 先前已接纳：{ $existing } · 需要更正：{ $rejected }

links-gui-no-own-cap-aggregate = 无单独上限，仍受汇总上限约束

links-gui-policy-summary = { $mode } · 最多 { $streams } 个数据流 · { $rate }

links-gui-retired-receipt = 记录已移除 · { $id } · r{ $previous } → r{ $revision } · 回执 { $sequence }

links-gui-job-details = 任务记录 r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = 待处理条目选项 · { $queue } · 待处理条目修订版本 r{ $revision } · { $priority } · { $origin } · { $policy } · 目录：{ $directory }

links-gui-retired-provenance = { $receipt } · 已保留收集的链接和目标路径，无法核实先前生效的队列与策略。

links-gui-unobserved-provenance = UUID { $id } · 已保留收集时的链接和目标路径。没有当前记录，无法验证已生效的队列与策略。请查看此 UUID 或重新载入。

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · 策略：{ $policy } · 目标：{ $directory }

links-gui-reconfigure-title = 重新配置批次“{ $name }” r{ $revision }

links-gui-configure-scope = 将应用到全部 { $pending } 个待处理条目，无论是否选中。已接纳的 { $accepted } 个条目保留其任务和选项。

links-gui-new-directory-value = 新文件夹：{ $directory }

links-gui-apply-pending = 应用到 { $pending } 个待处理条目

links-gui-inherited-directory-value = 从队列继承的目录：{ $directory }

links-gui-batch-counts = 共 { $entries } 个条目 · 已接纳 { $accepted } 个

links-gui-reopen-name = 重新打开批次 { $name }

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = 切换第 { $id } 行的纳入状态

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = 条目 { $id }

links-gui-captured-origin-value = 收集时的来源：{ $origin }

links-gui-origin-value = 来源：{ $origin }

links-gui-selected-count = 已选择 { $selected } / { $total } · 总空间未知

links-gui-remove-title = 移除批次“{ $name }”

links-gui-remove-consequence = 已接纳的 { $accepted } 个任务将保留。仅移除批次记录，任务和文件均会保留。

links-gui-observation-unavailable = 尚未读取到当前链接状态。本地收集的内容已保留，请等待守护进程返回有效状态后再检查或应用。

links-gui-observation-last-known = 正在显示最近一次获取的批次和队列。收集的内容和修改已保留，请等待守护进程返回当前状态后再应用。

links-tui-the-capture-changed-loaded-text-was-not = 收集的内容已变更，读取的文本未应用。请重新导入。

links-tui-tab-action-arrows-space-change-enter-apply = Tab 选择操作　方向键/空格 更改
    Enter 应用　Esc 返回

links-tui-reading-esc-cancel-d-downloads-ctrl-c = 正在读取　Esc 取消　d 下载
    Ctrl+C 退出

links-tui-waiting-esc-downloads-ctrl-c-quit = 等待中 · Esc 返回下载 · Ctrl+C 退出

links-tui-f2-esc-back-up-down-scroll = F2/Esc 返回 · ↑/↓ 滚动

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑/↓/PageUp/PageDown 滚动
    j 任务　Esc/Enter 返回

links-tui-g-confirm-pending-options-esc-enter-back = g 确认待处理条目选项
    Esc/Enter 返回而不应用

links-tui-n-new-f-import-enter-open-d = n 新建　f 导入　Enter 打开
    d 下载

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter 字段　Ctrl+G 队列
    Ctrl+O 策略　F2 来源　Esc 批次

links-tui-tab-action-enter-line-button-esc-back = Tab 选择操作　Enter 输入行/按钮
    Esc 返回　Ctrl+U 清空路径

links-tui-space-mark-all-none-e-edit-v = 空格 标记　*/- 全选/全不选　e 编辑　v 选项
    Ctrl+G 队列　Ctrl+O 策略　f 导入
    h 保存　i 开始　j 任务　x 移除　H 文件库

links-tui-tab-field-enter-apply-blank-url-keeps = Tab 切换字段　Enter 应用　URL 留空则保留　Esc 返回

links-tui-h-confirm-save-esc-back = h 确认保存 · Esc 返回

links-tui-i-confirm-start-esc-back = i 确认启动 · Esc 返回

links-tui-x-confirm-remove-batch-only-esc-back = x 确认仅移除批次 · Esc 返回

links-tui-capture-values-and-sources = 捕获的值及其来源

links-tui-last-preview-draft-changed = 草稿已更改，当前显示上次预览

links-tui-no-daemon-values-ctrl-g-previews = 尚无守护进程返回的值，按 Ctrl+G 预览。

links-tui-0-no-job-cap-global-host-caps = 0 表示取消单项任务限速，全局、主机和队列限制仍有效。

links-tui-all-pending-including-edited-paths-names-kept = 适用于所有待处理条目，包括手动修改的路径。
    文件名和已接纳的条目会保留。
    待处理条目的目录将替换为队列目录。

links-tui-options-of-all-pending-entries-only-each = 仅修改所有待处理条目的选项。
    各自的目标及其来源均会保留。
    已接纳的条目和任务也会保留。

links-tui-applied-queue = 已应用的队列

links-tui-priority = 优先级

links-tui-policy = 策略

links-tui-directory = 目录

links-tui-captured-destination = 捕获的目标

links-tui-captured-origin = 捕获的来源

links-tui-previous-applied-options-are-not-verifiable-from = 无法根据此次收集的数据验证先前生效的选项。批次当前的配置仅描述待处理条目。

links-tui-retired-acceptance = 已移除的受理记录

links-tui-original-capture-data-not-current-job-options = 这是最初收集的数据，并非任务当前的选项。此条目仍为已接纳状态，不会新建下载。

links-tui-accepted-actual-job-options-j-opens-effective = 已接纳，现显示任务实际使用的选项。按 j 查看任务生效的策略。

links-tui-refresh-batch-or-press-j-to-inspect = 请刷新批次或按 j 查看同一 UUID。此条目仍为已接纳状态。

links-tui-links-one-per-line-64kib = 链接：每行一条，最多 64 KiB

links-tui-inherited-directory-field-unused = 使用继承的目录，此字段不参与设置

links-tui-package-batch = 批次

links-tui-create-review-no-transfer = [ 创建审核草稿，暂不传输 ]

links-tui-import-files = [ 导入文件… ]

links-tui-utf-8-files-up-to8-one-per = 链接列表、Metalink 4

links-tui-reading-files-capture-is-kept = 正在读取文件，捕获内容已保留

links-tui-esc-cancel-read = [ Esc 取消读取 ]

links-tui-d-downloads-read-in-background = d 返回下载，后台继续读取

links-tui-no-batches-n-new-or-paste-links = 没有批次。按 n 新建或粘贴链接。
    启动前请先检查。

links-tui-batch = 批次

links-tui-selected = 已标记

links-tui-full-destination-name = 完整目标路径及文件名

links-tui-new-url-blank-keeps = 新 URL（留空则保留）

links-tui-stored-url-stays-private-change-destination-to = 已保存的 URL 保持私密。
    可更改目标以保留两项。

links-tui-apply-revision = [ 应用此修订版本 ]

links-tui-remove-batch-only = 仅移除批次

links-tui-save-selected = 保存已选条目

links-tui-start-selected = 启动所选条目

links-tui-jobs-and-files-are-preserved = 任务和文件均会保留。

links-tui-duplicates-are-literal-evidence-not-identity-go = 文本重复不能证明内容相同。可返回为两个条目设置不同目标并保留两者。每个条目分别报告拒绝原因，大小未知。

links-tui-size-unknown = 大小未知

links-tui-retired = 已移除

links-tui-error = 错误

links-tui-reload = 重新加载

links-tui-warning = 警告

links-tui-ready = 就绪

links-tui-retired-acceptance-original-capture = 已移除的受理记录，显示原始捕获内容

links-tui-policy-prepared = 策略已在本地准备好，按 Ctrl+G 检查队列和适用范围。

links-tui-pending-capture = 请等待链接操作确认，已收集的内容会保留。

links-tui-invalid-paste = 粘贴内容无效或超过 64 KiB，已有内容已保留。请拆分列表或移除控制字符。

links-tui-invalid-input = 输入无效或过长，请更正字段。草稿已保留。

links-tui-no-pending-config = 没有可配置的待处理条目，已接纳的任务保留原有选项。

links-tui-no-pending-options = 没有待处理条目，按 j 打开各项任务的选项。

links-tui-recipe-preview = Ctrl+G 在创建批次前预览并接受方案。

links-tui-incomplete-response = 批次响应不完整。请保留草稿，并在重试前核对此次请求。

links-tui-batch-removed = 批次已移除，任务和文件均已保留。

links-tui-retry-notice = 如需重试，请执行相同操作。请求标识和修订版本会保留。

links-tui-read-cancelled = 读取已取消，捕获内容已保留。

links-tui-technical-error = 无法准备目标。请检查路径，草稿已保留。技术详情（可能已缩短）：{ $detail }

links-tui-imported-count = { $files ->
        [one] 已载入 { $files } 个文件。创建批次前请先检查，尚未启动下载。
       *[other] 已载入 { $files } 个文件。创建批次前请先检查，尚未启动下载。
    }

links-tui-submission-counts = 已接纳：{ $accepted }，已启动：{ $started }，已拒绝：{ $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = 全局修订标记 r{ $revision }

links-tui-queue-stamp = 队列 { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | { $pending } 个待处理

links-tui-entry-identity = 批次 { $id } r{ $revision } / 条目 { $entry }

links-tui-job-id = 任务：{ $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = 队列快照 r{ $revision }：{ $policy }

links-tui-queue-creation = 创建时的队列：{ $name } r{ $revision }

links-tui-append-capture = [ 追加到捕获内容 ]

links-tui-replace-capture = [ 替换捕获内容 ]

links-tui-back-without-reading = [ 返回，不读取 ]

links-tui-jobs = 任务

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | 已选择 { $rows } 项
    { $warnings } 条警告
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = 公开诊断信息：

links-tui-public-diagnostic-action = 公开诊断建议：

links-tui-public-diagnostic-abbreviated = 公开诊断信息已缩短，私有记录仍保留。

links-package-title = 资源包

links-package-none = 无资源包

links-package-legacy = 受理时未记录资源包

links-package-create = 创建资源包

links-package-rename = 重命名资源包

links-package-assign = 分配所选行

links-package-remove = 移除空资源包

links-package-unconfirmed = 此次修改尚未确认。请先检查批次及其中的包，再决定下一步。修改不会重新发送。

links-package-scope = { $action } · 批次 { $batch }，修订版本 { $revision } · 行：{ $rows }

links-package-label = { $name }（ID { $id }）

links-package-row-accepted = 行 { $row } · 已接纳：{ $label }

links-package-row-pending = 行 { $row } · 待处理：{ $label }

links-package-heading = 批次 { $batch } 的包 · 修订版本 { $revision }

links-package-no-origin = 任务 { $id }：未记录来源批次。

links-package-origin = 任务 { $id } · 接纳自批次 { $batch } 的第 { $row } 行 · { $label }

links-package-invalid-name = [{ $code }] 名称须为 1 至 128 个 UTF-8 字节，不能含控制字符，首尾不能有空格。

links-package-capacity = [{ $code }] 此批次已有 16 个包。请先移除一个未使用的包，再创建新包。

links-package-not-found = [{ $code }] 此批次中没有该包，请查看当前包 ID。

links-package-invalid-rows = [{ $code }] 请指定此批次中 1 至 128 个不同的待处理条目 ID。

links-package-entry-accepted = [{ $code }] 已接纳的条目将保留原属的包。请将其排除在此次编辑之外。

links-package-not-empty = [{ $code }] 请将此包中的待处理条目重新分配或取消分配，再移除此包。

links-package-group = { $label } · 已选：{ $selected } · 待处理：{ $pending } · 已接纳：{ $accepted }

links-package-space = { $unknown ->
        [0] 所选待处理条目 · 总计 { $bytes } 字节 · 大小未知的条目：0。
       *[other] 所选待处理条目 · 已知大小合计 { $bytes } 字节 · 大小未知的条目：{ $unknown } · 总大小未知。
    }

links-package-all-selected = 所有包中共选中 { $count } 项。分组不会改变提交顺序。

links-package-tui-open = P 资源包

links-package-tui-keys = ←/→ 组　↑/↓ 行　空格 标记　N 创建　R 重命名　A 分配　D 移除　F5 刷新　Esc 返回

links-package-tui-name-keys = Enter 审核 · Esc 返回

links-package-tui-confirm-keys = Y 应用　PgUp/PgDn 滚动　Esc 返回。若发生冲突或修改未确认，按 F5 刷新，按 Enter 检查新修订版本。

links-package-tui-origin = F8 来源

links-package-tui-origin-keys = F5 刷新 · ↑/↓ 滚动 · Esc 返回

links-package-cli-help = 查看或编辑某个批次中的包，提交修改需要该批次已读取的修订版本。

links-package-cli-list = 按指定的批次修订版本列出包和条目。

links-package-cli-origin = 查看某项任务记录的来源批次。

links-package-cli-name = 包名称须为 1 至 128 个 UTF-8 字节，首尾不得有空白字符。

links-package-cli-rows = 明确指定待处理条目的 ID，以逗号或空格分隔。

links-package-cli-revision = 请使用已读取的批次修订版本。若发生冲突，请重新检查批次。

links-package-cli-none = 仅清除所列条目的分包归属。

links-package-cli-package = 此批次中资源包的 ID，必须为正整数。

links-package-cli-reread = 包和批次的读取结果已不属于同一修订版本。请重新查看批次。

links-package-refresh = 刷新资源包

links-package-back = 返回

links-package-confirm = 确认编辑

links-package-name = 资源包名称

links-package-mark-row = 标记或取消标记此行

links-package-inspect-origin = 查看批次来源

links-package-pending = 正在等待确认…

links-package-review = 审核资源包的修改

links-package-detail-stale = 批次已更改。请刷新其中的包并检查草稿后再应用。

links-package-marks = 已标记的行：{ $rows }

links-package-prev = 上一组

links-package-next = 下一组

links-gui-drop-occupied = 请先完成或关闭当前编辑器或待处理操作，再重新拖入链接。当前位置和已收集的内容均已保留。

links-gui-drop-line = 拖入的第 { $line } 个链接不是有效的无凭据 HTTP(S) URL，或超过了 8192 字节。此次未添加链接。

links-gui-drop-invalid = 请拖入一个或多个不含凭据的 HTTP(S) 链接。此次未添加链接。

links-gui-drop-read-failed = Liquid 无法读取拖入的数据，草稿已保留。请再次拖入链接，或将链接复制并粘贴到“链接”中。

links-gui-drop-limit = 收集内容将超过 128 个链接或 64 KiB。请缩短列表后重新拖入，此次未添加链接。

links-gui-drop-controls = 当前收集的内容含控制字符。请先编辑再拖入链接，此次未添加链接。

links-gui-drop-prepared = 拖入的链接已追加到收集列表，保存批次前请检查。

links-gui-drop-dismiss = 关闭提示

clipboard-title = 剪贴板

clipboard-watch = 监视已复制的链接（F9）

clipboard-suspend = 剪贴板监视已启用 · 停止（F9）

clipboard-https = 仅 HTTPS

clipboard-review = 将已复制的链接添加到草稿

clipboard-added = 已将复制的链接添加到草稿，请检查后再保存。

clipboard-unavailable = 此会话不支持监听，请将链接粘贴到草稿中。

clipboard-starting = 正在连接剪贴板…

clipboard-finish-editor = 请先完成当前编辑或操作，再将复制的链接添加到草稿。

clipboard-tui-paste = F8 粘贴
clipboard-tui-append = F8 追加
clipboard-tui-appended = 文本已追加到草稿。请在保存前检查。
clipboard-tui-ssh = SSH 连接中已停用剪贴板。
clipboard-tui-reading = 正在读取剪贴板…
clipboard-tui-paste-failed = 粘贴失败。请检查复制的文本。
clipboard-tui-start = F9 监视已复制的链接

clipboard-tui-unavailable = 请手动粘贴 · F9 重试监视

clipboard-tui-starting = 正在连接剪贴板 · F9 停止

clipboard-tui-active = 剪贴板监视已启用 · F9 停止

clipboard-tui-https = HTTPS，不含 ? 或 # · Ctrl+T 筛选

clipboard-tui-http = HTTP/HTTPS，不含 ? 或 # · Ctrl+T 筛选

clipboard-tui-review = Ctrl+Y 将已复制的链接加入草稿

clipboard-rule = 不含凭据、查询字符串或片段标识符的 HTTP(S) 链接。

clipboard-stopping = 正在停止剪贴板监视…

clipboard-failed = 无法监听剪贴板。请检查当前会话的剪贴板权限并重试，或手动粘贴链接。

clipboard-tui-failed = 剪贴板出错 · F9 重试，或手动粘贴

clipboard-tui-permission = 请检查权限或手动粘贴 · F9 重试

clipboard-permission = 请在系统设置中允许 Liquid 读取剪贴板，或手动粘贴链接。

links-metalink-invalid = Metalink 4 文档中的每个文件都须有简单文件名、完整文件的 SHA-256 和 1 至 5 个 HTTP(S) URL。（{ $code }）

links-metalink-separate = 导入每份 XML 文档时，请分别使用空的链接收集列表。

links-metalink-reference = Metalink SHA-256 { $hash } · 备用 URL：{ $count } 个

links-xml-invalid = 请使用单份 UTF-8 编码的 Metalink 4 文档，不得包含 DTD。最多 64 KiB、4096 个 XML 节点。（{ $code }）
