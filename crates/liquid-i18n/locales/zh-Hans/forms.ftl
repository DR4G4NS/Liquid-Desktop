forms-tui-mega-name = F3 从 MEGA 获取文件名
forms-gui-link-label = 链接
forms-gui-link-hint = 粘贴文件链接
forms-gui-checking = 正在获取文件名…
## Forms. Missing translations use the English catalog.

forms-common-rate = { $value } B/秒

forms-common-unlimited = 无限制

forms-common-priority-low = 低

forms-common-priority-normal = 普通

forms-common-priority-high = 高

forms-common-origin-custom = 自定义

forms-common-origin-global = 继承全局值

forms-common-origin-mixed = 各字段的值来源

forms-common-origin-global-revision = 全局 r{ $revision }

forms-common-origin-profile = 配置文件 { $id } r{ $revision }

forms-common-origin-batch = 批次 { $id } r{ $revision }

forms-common-origin-queue = 继承自队列 { $id } r{ $revision }

forms-common-mode-source = 模式：{ $origin }

forms-common-streams-source = 数据流：{ $origin }

forms-common-rate-source = 限速：{ $origin }

forms-common-mode-value = 模式：{ $value }（{ $origin }）

forms-common-streams-value = 数据流数：{ $value }（{ $origin }）

forms-common-rate-value = 限速：{ $value }（{ $origin }）

forms-common-directory-value = 目录：{ $value }（{ $origin }）

forms-common-no-directory = 无目录

forms-common-aggregate-caps = 取消任务自身的限速后，全局、主机及队列限制仍然有效。

forms-cli-destination = 目标：{ $value }

forms-cli-retired = 接纳记录 { $id } r{ $revision } 已移除。文件已保留，未创建或启动下载

forms-cli-profile-removed = 已移除配置文件 { $id }

forms-gui-64-hexadecimal-characters = 64 个十六进制字符

forms-gui-absolute-directory = 目录的绝对路径

forms-gui-add-and-start = 添加并开始

forms-gui-add-download = 添加下载

forms-gui-add-sha-256-reference-optional = 添加 SHA-256 参考值（可选）

forms-gui-alternative-origins = 备选来源

forms-gui-alternatives-to-save = 要保存的备选来源

forms-gui-applied-value-and-origin-the-daemon-will-keep-them = 守护进程将保留已生效的值及其来源

forms-gui-automatic-starts-with-one-stream-and-retains-increases-only-after = 自动模式从一个数据流开始，仅在实测有收益时保留新增的数据流。顺序模式使用一个数据流。手动模式请求指定上限，实际数量取决于资源身份、范围支持及可用资源。1 MiB/s = 1048576 字节/秒。

forms-gui-back-keep-edit = 返回并保留编辑

forms-gui-browse = 浏览…

forms-gui-change-link = 更改链接

forms-gui-choose-a-file-name-liquid-preserves-existing-files = 请选择文件名。Liquid 将保留现有文件。

forms-gui-choose-destination-file = 选择目标文件

forms-gui-clear-field = 清空 { $field } 输入框

forms-gui-compared-when-the-download-finishes-before-publishing-the-file-leave = 下载完成后、发布文件前会进行比对。若只需计算本地指纹，请留空。

forms-gui-confirm-alternatives = 确认备选来源

forms-gui-could-not-open-the-file-picker-enter-the-path-in = 无法打开文件选择器，请在“另存为”中输入路径。

forms-gui-current-origin = 当前来源

forms-gui-custom-destination = 自定义目标

forms-gui-custom-form-policy = 表单自定义策略

forms-gui-custom-rate-empty-or-0-has-no-own-cap = 自定义速率，留空或填 0 表示无单独上限

forms-gui-custom-stream-ceiling = 自定义并发流上限

forms-gui-customize = 自定义

forms-gui-daemon-preview-pending = 正在等待守护进程预览

forms-gui-destination = 保存位置

forms-gui-discard-local-edit = 放弃本地编辑

forms-gui-download = 下载

forms-gui-download-2 = 下载

forms-gui-each-alternative-must-be-a-single-line-http-https-link = 每个备用链接都须为单行 HTTP/HTTPS 链接，最多 16 KiB。

forms-gui-edit-links = 编辑链接

forms-gui-edit-sha-256-reference = 编辑 SHA-256 参考值

forms-gui-empty-or-0-explicitly-removes-the-own-cap-aggregate-ceilings = 留空或填 0 表示明确取消自身限速，总量限制仍然有效。

forms-gui-enter-a-url-and-the-full-destination-file-path = 请输入 URL 和含文件名的完整目标路径。

forms-gui-enter-an-http-https-link-on-one-line-up-to = 请输入单行 HTTP/HTTPS 链接，最多 16 KiB。

forms-gui-file-name-within-queue-directory = 队列目录内的文件名

forms-gui-file-name-within-the-queue-directory = 队列目录中的文件名

forms-gui-file-name-without-directories = 文件名不能包含目录

forms-gui-finish-the-operation-or-close-its-editor-before-importing-files = 请先完成操作或关闭编辑器，再导入文件。草稿会保留。

forms-gui-full-destination-file-path = 目标文件的完整路径

forms-gui-hide-sha-256-reference = 隐藏 SHA-256 参考值

forms-gui-keep-applied = 保留已应用的设置

forms-gui-keep-destination-and-retain-other-edited-fields = 保留目标路径及其他字段的修改

forms-gui-mode = 模式

forms-gui-new-download = 新建下载

forms-gui-new-http-https-link = 新的 HTTP/HTTPS 链接

forms-gui-no-directory = 无目录

forms-gui-no-directory-do-not-inherit = 无目录（不继承）

forms-gui-no-own-cap = 未设单独上限

forms-gui-optional-sha-256-comparison = 可选 SHA-256 比对

forms-gui-optional-sha-256-reference-64-hexadecimal-characters = 可选的 SHA-256 参考值（64 个十六进制字符）

forms-gui-own-rate-cap-in-bytes-s = 单独速率上限（字节/秒）

forms-gui-payload-cap-bytes-s-empty-or-0-for-no-limit = 有效载荷限速（字节/秒，留空或填 0 表示不限速）

forms-gui-prepare-new-download = 准备新下载

forms-gui-queue-priority-and-inheritance = 队列、优先级与继承设置…

forms-gui-queue-recipe-or-global-base-changed-review-a-new-preview = 队列、方案或全局基准已更改。请重新预览，草稿和重试标识已保留。

forms-gui-replace-the-entire-list-with-up-to-four-links-existing = 使用最多四个链接替换整个列表。现有私有链接不会载入此处。全部留空可移除备用链接，使用备用链接须提供 SHA-256 参考值。

forms-gui-reset-inherit = 重置为继承

forms-gui-restart-starts-from-zero-and-keeps-the-old-partial-file = “重新开始”会从零开始并保留旧的部分下载文件。“验证并恢复”要求最终资源及其验证标识一致。SHA-256 参考值将保留。

forms-gui-review-alternatives = 审核备选来源

forms-gui-review-restart-with-link = 审核使用新链接从头下载的操作

forms-gui-review-validation-and-resume = 审核验证和继续下载的操作

forms-gui-save-as = 另存为

forms-gui-save-changes = 保存更改

forms-gui-save-in-queue = 保存到队列

forms-gui-save-in-queue-keeps-the-job-without-downloading-use-start = 保存到队列只保存任务。准备就绪后选择“开始”。在输入框中按 Enter 将添加并开始下载。

forms-gui-saving-does-not-start-a-download-if-the-network-fails = 保存不会启动下载。若网络故障后使用备用来源，将从零开始并保留旧的临时文件。发布前会将完整文件与 SHA-256 参考值进行比对，不会混用不同来源的数据段。

forms-gui-sha-256-reference-optional = SHA-256 参考值（可选）

forms-gui-stream-ceiling-1-64 = 并发流上限（1–64）

forms-gui-tab-moves-between-fields-ctrl-enter-reviews-or-saves-esc = Tab 切换字段　Ctrl+Enter 检查或保存　Esc 返回并保留修改。

forms-gui-tab-moves-between-fields-esc-goes-back-keep-preserves-value = Tab 切换字段，Esc 返回。“保留”维持原值及其来源，“重置”改用继承值。重新应用前须先向守护进程请求预览。

forms-gui-the-download-will-start-from-zero-with-the-new-link = 下载将使用新链接从零开始。旧的部分下载文件和 SHA-256 参考值均会保留。

forms-gui-the-drop-was-not-loaded-check-the-message-in-links = 拖入的内容未载入。请在“链接”中查看提示，此前收集的内容已保留。

forms-gui-the-engine-will-check-that-the-link-reaches-the-same = 从检查点恢复前，引擎会确认链接指向相同的最终资源，且 ETag 和大小一致。SHA-256 参考值将保留。

forms-gui-the-job-already-had-a-generation-its-destination-is-kept = 此任务已有过一代传输，其目标路径将保留。

forms-gui-the-job-changed-review-its-state-and-confirm-the-link = 任务已发生变化。请查看状态并重新确认链接。

forms-gui-the-job-must-be-paused-interrupted-failed-or-cancelled-review = 任务须处于已暂停、已中断、失败或已取消状态。请检查其状态。

forms-gui-the-pending-contextual-edit-was-resumed-save-or-explicitly-discard = 已恢复上次未完成的编辑。编辑其他下载前，请先保存或明确放弃修改。

forms-gui-the-sha-256-reference-must-contain-exactly-64-hexadecimal-characters = SHA-256 参考值须恰好为 64 个十六进制字符，不能带文件名。请更正参考值或留空。

forms-gui-the-state-changed-your-draft-is-kept-reopen-these-options = 状态已更改，草稿已保留。请重新打开这些选项查看当前版本。

forms-gui-the-url-or-path-exceeds-the-allowed-length = URL 或路径超过长度限制。

forms-gui-this-intention-already-has-a-retired-record-use-prepare-new = 此请求对应的记录已移除。若要发起另一项请求，请选择“准备新下载”。查看回执不会启动下载。

forms-gui-transfer-options = 传输选项

forms-gui-use-whole-numbers-1-64-jobs-streams-or-writers-per = 请输入整数。任务数、数据流数或每卷写入器数为 1 至 64。速率单位为字节/秒，最高 1 TiB/s。留空或填 0 可清除限速。

forms-gui-view-receipt-in-library = 在资料库中查看回执

forms-gui-wait-for-the-current-operation-before-changing-profile-control = 请等待当前操作完成，再更改配置文件的运行状态。

forms-gui-wait-for-the-current-operation-before-changing-queues = 请等待当前操作完成后再修改队列。

forms-gui-wait-for-the-current-operation-before-choosing-the-batch-queue = 请等待当前操作完成，再选择批次的队列。

forms-gui-wait-for-the-current-operation-edits-are-kept = 请等待当前操作完成，修改已保留。

forms-gui-wait-for-the-current-operation-resource-edits-are-kept = 请等待当前操作完成，资源设置的修改已保留。

forms-gui-wait-for-the-current-operation-s-confirmation-before-changing-the = 请等待当前操作确认后再更改批次。

forms-gui-wait-for-the-current-operation-the-library-query-or-confirmation = 请等待当前操作完成，文件库查询或待确认内容将保留。

forms-gui-wait-for-the-current-operation-the-schedule-draft-is-kept = 请等待当前操作完成，计划草稿已保留。

forms-gui-waiting-for-confirmation = 正在等待确认…

forms-gui-waiting-for-daemon-acceptance-this-request-is-kept-to-avoid = 正在等待守护进程接纳，已保留此请求以避免重复。

forms-gui-alternative-number = 备用链接 { $number }

forms-gui-back = 返回

forms-gui-edit-link = 编辑链接

forms-gui-field-heading = { $label } · { $origin }

forms-gui-hide-transfer-options = 隐藏传输选项

forms-gui-inherited-directory-value = 继承的目录：{ $path }

forms-gui-inherited-policy = { $origin } · { $mode } · 最多 { $streams } 个数据流 · { $rate }

forms-gui-queue-summary = { $name } · { $priority } · { $directory } · { $policy }

forms-gui-rate-value = { $rate } B/s

forms-gui-restart-with-this-link = 使用此链接从头下载

forms-gui-retired-add-message = { $receipt }。请求及其字段已保留，查看回执不会再次下载。

forms-gui-source-change-description = { $name }。{ $consequence } 当前已持久写入 { $bytes } 字节。

forms-gui-transfer-options-more = 传输选项…

forms-gui-validate-and-resume = 验证并继续

forms-tui-shared-resources-saved = 共享资源设置已保存。

forms-tui-defaults-saved-for-future-resolutions = 默认值已保存，以后解析新设置时生效。

forms-tui-previous-capture-is-kept-review-links = 已保留先前的捕获内容，请到“链接”中审核。

forms-tui-search-accepts-at-most256-bytes-without-controls = 搜索内容最多 256 字节，不能含控制字符。草稿已保留。

forms-tui-paste-one-value-without-line-breaks-8 = 请粘贴一个不含换行的值（最多 8 KiB）。

forms-tui-revision-refreshed-all-six-fields-are-kept = 修订版本已刷新，六个字段的内容均已保留。

forms-tui-edits-discarded-observed-values-are-shown = 已放弃修改，现显示实际值。

forms-tui-use-capacities-1-64-and-whole-byte = 容量范围为 1 至 64。速率为每秒的整数字节数，填正数设置限制，填 0 清除限制。

forms-tui-use-valid-mode-capacities1-64-rate0-0 = 请使用有效模式，容量范围为 1 至 64，速率为非负数（0 表示不限速）。inherit 表示继承，keep 保留已生效的字段。

forms-tui-the-job-changed-review-its-state-and = 任务已发生变化。请查看状态并重新确认链接。

forms-tui-waiting-for-daemon-confirmation = 正在等待守护进程确认。

forms-tui-enter-the-new-http-https-link = 请输入新的 HTTP/HTTPS 链接。

forms-tui-the-job-must-be-paused-interrupted-failed = 任务须处于已暂停、已中断、失败或已取消状态。请检查其状态。

forms-tui-sha-256-needs-64-hexadecimal-characters-correct = SHA-256 参考值须为 64 个十六进制字符，请更正或清空此字段。

forms-tui-use-ctrl-g-to-preview-and-accept = 添加前可按 Ctrl+G 预览并接受方案。

forms-tui-provide-a-url-and-a-destination-file = 请提供 URL 和目标文件。

forms-tui-sending-to-the-daemon-waiting-for-confirmation = 正在发送至守护进程，等待确认。

forms-tui-transfer-defaults = 默认传输设置

forms-tui-transfer-profiles = 传输配置

forms-tui-sha-256-reference = SHA-256 参考值

forms-tui-change-link = 更改链接

forms-tui-arrows-choose-enter-apply-esc-back-q = 方向键选择 · Enter 应用 · Esc 返回 · q 退出

forms-tui-tab-action-arrows-space-change-enter-apply = Tab 选择操作　方向键/空格 更改
    Enter 应用　Esc 返回

forms-tui-up-down-page-scroll-f2-esc-back = ↑/↓/翻页键 滚动
    F2/Esc 返回限制

forms-tui-tab-fields-actions-enter-choose-f2-usage = Tab 字段/操作　Enter 选择
    F2 用量　F3 限制　Esc 保留

forms-tui-up-down-page-compare-values-f2-usage = ↑/↓/翻页键 比对值
    F2 用量　Esc 保留并返回

forms-tui-tab-field-space-mode-enter-next-apply = Tab 切换字段　空格切换模式　Enter 下一步或应用　Esc 返回

forms-tui-tab-field-button-enter-review-esc-back = Tab 切换字段或按钮　Enter 检查　Esc 返回

forms-tui-r-validate-and-resume-esc-enter-edit = r 验证并继续 · Esc/Enter 编辑

forms-tui-r-restart-with-this-link-esc-enter = R 使用此链接重新开始　Esc/Enter 编辑

forms-tui-waiting-for-result-ctrl-c-disconnects-the = 正在等待结果，按 Ctrl+C 断开客户端连接。

forms-tui-tab-field-button-enter-apply-esc-back = Tab 切换字段或按钮　Enter 应用　Esc 返回　Ctrl+U 清空

forms-tui-waiting-esc-list-ctrl-c-quit = 等待中 · Esc 返回列表 · Ctrl+C 退出

forms-tui-tab-fields-enter-apply-esc-back-ctrl = Tab 字段　Enter 应用　Esc 返回
    Ctrl+G 队列　F2 值及来源

forms-tui-quotas-unavailable-connect-and-refresh-f3-limits = 暂时无法读取配额，请连接并刷新。F3 限制　F2 用量

forms-tui-local-batch-options-ctrl-g-reviews-before = 批次选项已在本地准备好，按 Ctrl+G 检查后再应用到待处理条目。

forms-tui-new-download-auto-measures-a-ceiling-does = 新建下载时，自动模式会实测并发收益。设置上限不保证使用该数量的数据流。

forms-tui-current-and-edited-limits = 当前上限与修改后的上限

forms-tui-apply = [ 应用 ]

forms-tui-refresh-revision-keep-fields = [ 刷新修订版本并保留字段 ]

forms-tui-discard-edits-reload-observed = [ 放弃编辑并重新加载观测值 ]

forms-tui-compare-current-and-edited = [ 比较当前值与编辑值 ]

forms-tui-new-http-https-link = 新的 HTTP/HTTPS 链接

forms-tui-review-restart-with-link = [ 审核使用此链接从头下载的操作 ]

forms-tui-review-validation-and-resume = [ 审核验证和继续下载的操作 ]

forms-tui-resume-revalidates-restart-keeps-the-old-partial = 恢复时会重新验证。从零重启会保留旧的部分下载文件，SHA-256 参考值也会保留。

forms-tui-revalidate-final-resource-then-resume = 重新验证最终资源，然后继续下载。

forms-tui-starts-from-zero-with-the-new-link = 将使用新链接从头下载。

forms-tui-the-sha-256-reference-is-kept = SHA-256 参考值将保留。

forms-tui-r-validate-and-resume = [ r 验证并继续 ]

forms-tui-r-restart-with-this-link = [ R 使用此链接从头下载 ]

forms-tui-waiting-for-confirmation = 正在等待确认…

forms-tui-this-acceptance-was-retired = 这条受理记录已移除

forms-tui-the-key-and-draft-are-kept = 已保留请求的幂等键和草稿。

forms-tui-no-new-job-was-created-or-started = 未创建或启动新任务。

forms-tui-n-prepare-new-download = n 准备新下载

forms-tui-esc-keep-receipt-and-return = Esc 保留回执并返回

forms-tui-last-preview-draft-changed = 草稿已更改，当前显示上次预览

forms-tui-options-for-this-acceptance = 本次受理所用的选项

forms-tui-unconfirmed-draft-ctrl-g-previews = 草稿尚未确认，按 Ctrl+G 预览。

forms-tui-explicit-legacy-form-no-recipe = 旧版表单明确指定各值，未使用方案。

forms-tui-f2-esc-back-up-down-scroll = F2/Esc 返回 · ↑/↓ 滚动

forms-tui-inherited-directory-type-a-name = 继承目录：请输入文件名

forms-tui-explicit-destination = 明确指定的目标

forms-tui-direct-http-https-file-existing-destinations-are = 通过 HTTP/HTTPS 直接下载文件。已有目标文件会保留。

forms-tui-destination-file = 目标文件

forms-tui-add-and-start = [ 添加并开始 ]

forms-tui-save-in-queue = [ 保存到队列 ]

forms-tui-sha-256-reference-supplied = [ SHA-256：已提供参考值 ]

forms-tui-optional-sha-256 = [ 可选 SHA-256… ]

forms-tui-sha-256-review-reference = [ SHA-256：审核参考值 ]

forms-tui-transfer-policy-ctrl-g-queue = [ 传输策略… ] Ctrl+G 队列

forms-tui-save-in-queue-waits-for-start-it = 保存到队列后会等待开始，不会连接服务器。Tab 前进，Shift+Tab 后退。

forms-tui-reference-sha-256-optional = SHA-256 参考值（可选）

forms-tui-apply-reference = [ 应用参考值 ]

forms-tui-64-hexadecimal-characters-empty-local-fingerprint-only = 请输入 64 个十六进制字符。留空则仅计算本地指纹。匹配仅表示与给定的参考值一致，无法证明真实性。

forms-tui-the-tui-needs-an-interactive-terminal-use = 终端界面需要交互式终端，脚本中请使用 liquid list --json。

forms-tui-could-not-restore-normal-terminal-input-mode = 无法恢复终端的正常输入模式。

forms-tui-client-closed-jobs-remain-in-the-daemon = 客户端已关闭，任务仍在守护进程中。

forms-tui-editing-revision = 正在编辑 r{ $revision }，已读取 r{ $observed }

forms-tui-mirror-context = { $name } | 从零重启并校验 SHA-256

forms-tui-resources-observation = { $summary } | F2

forms-tui-source-origin = 当前来源：{ $origin }

forms-tui-source-checkpoint = 待重新验证的检查点：{ $bytes } 字节

forms-tui-source-old-partial = 已保留旧的部分下载文件（{ $bytes } 字节）

forms-tui-retired-revisions = r{ $previous } -> r{ $revision }

forms-tui-option-mode = 模式：{ $mode }

forms-tui-option-streams = 数据流：{ $streams }

forms-tui-option-rate = 速率：{ $rate }

forms-tui-option-directory = 目录：{ $directory }

forms-tui-no-directory = 无

forms-tui-global-stamp = 全局修订标记 r{ $revision }

forms-tui-queue-stamp = 队列 { $id } r{ $revision }

forms-tui-profile-stamp = 配置文件 { $id } r{ $revision }

forms-tui-policy-summary = { $mode } / { $streams } / { $rate }

forms-tui-queue-context = 队列：{ $name } r{ $revision } | { $destination }

forms-tui-unexpected-resources-acknowledgement = 资源设置的确认响应异常，请刷新修订版本后重试

forms-tui-settings-home-help = F7 自动化 | { $help }
    Esc { $origin }　q 关闭客户端

forms-tui-resources-help = Tab 字段/操作　Enter 选择
    Esc { $origin }　F2 用量　F3 配额

forms-tui-destination-error = 无法准备目标。请选择位于现有可写目录中的文件。技术详情（可能已缩短）：{ $detail }

forms-gui-show-downloads = 查看下载

forms-gui-field-action = { $action } · { $field }

forms-gui-tools-confirm = 确认

forms-gui-tools-review = 审核

forms-gui-tools-wait = 正在等待 Liquid…

forms-gui-tools-review-tracks = 审核选定轨道

forms-gui-tools-review-links = 审核选定链接

forms-gui-tools-lost-receipt = 无法确认操作。请重新连接此配置文件并查看其状态。

forms-gui-tools-unexpected-receipt = 收到意外响应，请重新查询操作状态。

forms-gui-tools-review-help = 请审核各字段并确认应用。

forms-tool-action-rollback = 检查 { $value } 的回退操作

forms-tool-action-account = 使用 { $value } 解析

forms-tool-action-forget = 忘记 { $value }

forms-tool-action-item = 检查资源 { $value }

forms-tool-action-renew = 续期资源 { $value }

forms-tool-action-install = 检查 { $plugin } v{ $version } 的安装

forms-tool-action-format = 使用格式 { $id } · { $name }

forms-tool-action-track = 选择轨道 { $id } · { $name }

forms-tool-action-inspect = 查看 { $value }

forms-tool-action-review-retry-using-remembered-source = 审核使用已保存来源的重试操作

forms-tool-action-authorize-account = 授权账户

forms-tool-action-review-again-after-waiting = 等待后再次审核

forms-tool-action-review-after-completing-the-provider-action = 请先在服务提供方完成操作，然后重新检查

forms-tool-action-refresh-job = 刷新任务

forms-tool-action-request-next-region = 请求下一区间

forms-tool-action-pause = 暂停

forms-tool-action-resume = 继续

forms-tool-action-review-retirement-and-retain-files = 审核移除操作并保留文件

forms-tool-action-review-available-region = 查看可用区间

forms-tool-action-review-authorized = 审核已授权的请求

forms-tool-action-finish-live = 使用已有分片结束录制

forms-gui-tools-shortcuts = Tab 切换控件　Ctrl+Enter 检查或提交　Esc 返回

forms-gui-actions = 命令

forms-gui-search-action = 搜索命令和分区

forms-gui-no-action = 未找到匹配的命令。
