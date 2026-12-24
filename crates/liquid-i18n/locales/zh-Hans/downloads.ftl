downloads-link-archive-file = 请粘贴文件直链，或在「链接」中从集合里选择一个文件。
downloads-link-gofile = 在 GoFile 中复制文件的直接下载链接，然后粘贴到这里。
downloads-link-onefichier = 在 1fichier 等待倒计时结束或完成验证，然后粘贴下载链接。
downloads-gui-other = 更多选项
downloads-link-invalid = 请粘贴完整的文件链接。
downloads-link-single = 请使用无需密码的单个文件的公开链接。
downloads-link-mega-key = 请复制完整的 MEGA 链接，包括 # 后的密钥。
downloads-link-private = 请在浏览器中打开链接，确认无需登录即可下载。
downloads-link-quota = 网站限制了下载，请稍后重试。
downloads-link-temporary = MEGA 暂时不可用，请稍后重试。
downloads-link-integrity = 文件与 MEGA 链接不符。请检查链接并重新下载。
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = 下载

downloads-section-links = 链接

downloads-section-queues = 队列

downloads-section-automations = 自动化

downloads-section-settings = 设置

downloads-section-library = 资料库

downloads-state-held = 已保存到队列

downloads-state-queued = 排队中

downloads-state-transferring = 正在下载

downloads-state-pausing = 正在暂停

downloads-state-paused = 已暂停

downloads-state-cancelling = 正在取消

downloads-state-finalizing = 正在完成

downloads-state-completed = 已完成

downloads-state-cancelled = 已取消

downloads-state-failed = 失败

downloads-state-interrupted = 已中断

downloads-control-start = 开始

downloads-control-pause = 暂停

downloads-control-resume = 继续

downloads-control-retry = 重试

downloads-control-cancel = 取消

downloads-control-renew-source = 更新来源

downloads-control-replace-source = 替换来源

downloads-control-set-policy = 应用策略

downloads-control-set-mirrors = 应用镜像来源

downloads-control-set-job-queue = 分配队列

downloads-control-apply-job-options = 应用选项

downloads-phase-awaiting-ack = 等待回执

downloads-phase-awaiting-barrier = 等待持久写入完成

downloads-phase-indeterminate = 结果尚未确认，请查看当前状态

downloads-phase-settled = 已确认的状态

downloads-phase-rejected = 请求已被拒绝

downloads-phase-reconciled = 已查看状态，原请求是否被接纳仍无法确认

downloads-mode-auto = 自动

downloads-mode-sequential = 顺序

downloads-mode-manual = 手动

downloads-verification-not-requested = 无外部校验参考值

downloads-verification-pending = 等待比对 SHA-256

downloads-verification-matched = 与提供的参考值一致

downloads-verification-mismatch = 与提供的参考值不一致

downloads-reason-abbreviated = 公开指标详情已缩短，私有记录已保留

downloads-reason-sequential = 单流：正在启动或按顺序传输

downloads-reason-measuring = 正在测量，之后再决定是否增加并发流

downloads-reason-exploring = 正在测试增加数据流，仅在实测提速时保留

downloads-reason-gain-confirmed = 增加数据流后，连续两个测量窗口的速度均有提升

downloads-reason-no-gain = 已减少数据流，实测增加数据流没有提速

downloads-reason-errors = 因传输出错已降低并发数

downloads-reason-disk = 正在等待写入器及其检查点

downloads-reason-writer-observed = 已观察到写入器等待，正在检查是否持续

downloads-reason-rate = 正在等待可用带宽或服务器解除限制

downloads-reason-resource = 受共享资源预算限制

downloads-reason-remaining = 剩余数据较少，无需增加数据流

downloads-reason-manual = 配置的上限，仍受共享限制约束

downloads-reason-cooling = 等待再次扫描

downloads-reason-unknown = 测量数据不足

downloads-resume-held = 已保存在队列中，等待启动。尚未联系服务器或创建文件。

downloads-resume-candidate = 存在恢复候选。重用已写入的字节前，引擎会检查文件和服务器上的版本。

downloads-resume-unavailable = 没有可用于恢复的候选检查点。从零重新开始需要明确操作。

downloads-error-technical = 技术详情（可能已截短）：{ $detail }。再次操作前请检查状态。

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = 未知

downloads-cli-unlimited = 无限制

downloads-cli-queue-priority = 队列和优先级

downloads-cli-applied-policy = 已应用的策略

downloads-cli-applied-directory = 已应用的目录

downloads-cli-destination = 保存位置

downloads-cli-origin = 来源

downloads-cli-durable-bytes = 已持久保存的字节数

downloads-cli-generation = 代次

downloads-cli-policy = 模式：{ $mode }，数据流上限：{ $streams }，任务限速：{ $rate }

downloads-cli-metrics = 有效速率：{ $rate }，活动数据流：{ $streams }，预计剩余时间：{ $eta }

downloads-cli-engine-decision = 引擎决策

downloads-cli-mirrors = 镜像来源（从零重新开始，保留 SHA-256 参考值）

downloads-cli-verification = 校验

downloads-cli-reference = 已提供的 SHA-256 参考值

downloads-cli-calculated = 已计算的 SHA-256

downloads-cli-fingerprint-only = 本地指纹，未经参考值比对。

downloads-cli-no-authenticity = 匹配表示与提供的参考值相同，无法据此确认来源的真实性。

downloads-error-conflict = 上次读取后任务已更改。发送新请求前，请刷新详情并核对要执行的操作。代码：{ $code }。

downloads-error-state = 当前状态不允许此操作。请刷新详情，并保留原请求直至结果明确。代码：{ $code }。

downloads-error-not-found = 此记录已不可用。请刷新目录。此结果不会创建或重新启动下载。代码：{ $code }。

downloads-error-resume = 目前无法确认能否安全续传。在决定是否从头重新开始之前，请检查状态和已持久保存的数据范围。代码：{ $code }。

downloads-error-integrity = 完整性校验发现结果不一致。请保留数据，在续传或从头重新开始前检查文件和参考值。代码：{ $code }。

downloads-error-resource-unavailable = 服务器找不到文件。请检查原始链接，然后使用“更改链接”提供替代链接。代码：{ $code }。

downloads-error-network = 传输无法继续。重试前请检查连接和已确认的状态。屏幕上的进度并不能确认有多少字节已持久保存。代码：{ $code }。

downloads-error-destination = 目标文件已存在，不会被覆盖。再次操作前请选择其他保存位置或检查现有文件。代码：{ $code }。

downloads-error-storage = 无法确认存储操作的结果。请重启守护进程以核对状态，并在继续下载前检查磁盘和权限。代码：{ $code }。

downloads-cli-schedule-review = 计划需要检查，已阻止接纳新任务。请运行 schedule get 或 schedule disable，手动控制可能仍允许接纳。

downloads-cli-control-view = 控制视图：常驻任务 / 记录 { $resident } / { $total }，活动 { $active }

downloads-cli-resident-only = 此列表仅包含常驻任务。请使用 liquid jobs list 浏览完整目录。

downloads-cli-empty = 没有下载任务。请使用 liquid add 或 liquid tui。

downloads-cli-accepted = 操作已受理。

downloads-cli-all = 全部

downloads-cli-catalog = 目录：{ $shown } / { $total }，状态：{ $filter }，队列：{ $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = 按字面搜索

downloads-cli-older = 较早

downloads-cli-newer = 较新

downloads-cli-help-add = 向当前配置文件的守护进程添加 HTTP/HTTPS 下载。

downloads-cli-help-list = 查看常驻任务和控制状态，使用 jobs list 浏览完整目录。

downloads-cli-help-inspect = 按 UUID 查看任务详情及已确认的状态。

downloads-cli-help-start = 手动启动已保存到队列的任务。

downloads-cli-help-pause = 请求暂停并等待写入完成，仅凭回执无法确认任务已暂停。

downloads-cli-help-resume = 请求恢复传输，并重新验证文件和服务器。

downloads-cli-help-retry = 明确要求从头下载。

downloads-cli-help-cancel = 取消任务，并按其当前状态保留已有数据。

downloads-cli-help-jobs = 分页浏览目录，或检查针对特定下载修订版本的操作。

downloads-cli-help-jobs-list = 使用筛选、搜索和游标分页查看任务，每页最多 32 项。

downloads-tui-waiting-for-daemon-confirmation = 正在等待守护进程确认。

downloads-tui-waiting-for-the-write-barrier-no-final = 正在等待写入完成，最终状态尚未确认。

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = 结果无法确定。按 F5 查看同一 UUID，暂时不要重复操作。

downloads-tui-current-state-inspected-the-original-acceptance-is = 已查看当前状态，原请求是否被接纳仍未确认。

downloads-tui-add-download = 添加下载

downloads-tui-details = 详情

downloads-tui-recovering-inspection-is-available-wait-before-changing = 正在恢复，现可查看任务，请稍后再修改。

downloads-tui-waiting-for-confirmation = 正在等待确认…

downloads-tui-pausing-saving-pending-writes = 正在暂停，保存待处理的写入…

downloads-tui-s-start = s 开始

downloads-tui-p-pause = p 暂停

downloads-tui-r-resume = r 继续

downloads-tui-r-restart = R 重新开始

downloads-tui-u-change-link = u 更改链接

downloads-tui-o-o-policy = o/O 策略

downloads-tui-v-queue = v 队列

downloads-tui-m-mirrors = m 镜像

downloads-tui-c-cancel = c 取消

downloads-tui-the-profile-is-recovering-keep-the-draft = 配置文件正在恢复。请保留草稿并等待，期间仍可查看记录。

downloads-tui-the-record-is-retired-keep-the-draft = 记录已移除。请保留草稿，并在文件库中查看其回执。

downloads-tui-record-continuity-was-lost-inspect-this-uuid = 记录更新出现中断，请在应用更改前查看此 UUID。

downloads-tui-inspect-the-pending-action-s-result-first = 请先查看待处理操作的结果。

downloads-tui-pause-the-job-to-edit-it-mirrors = 请先暂停任务再编辑。使用备用镜像须提供 SHA-256 参考值。

downloads-tui-cancellation-is-unavailable-in-this-state = 当前状态下无法取消。

downloads-tui-pause-or-stop-the-job-before-changing = 请先暂停或停止任务，再更换链接。

downloads-tui-no-candidate-checkpoint-r-can-restart-from = 没有可用的检查点。任务状态允许时，可按 R 从零重新开始。

downloads-tui-action-unavailable-in-this-state-wait-for = 当前状态下不可执行此操作，请等待确认或查看详情。

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    请将终端调整到至少 40×14。
    q 关闭客户端

downloads-tui-filter-queues = 筛选队列

downloads-tui-apply-options = 应用选项

downloads-tui-queue-and-options = 队列和选项

downloads-tui-add-download-2 = 添加下载

downloads-tui-help = 帮助

downloads-tui-connected = 已连接

downloads-tui-connecting = 正在连接...

downloads-tui-cancel-this-download = 取消这项下载？

downloads-tui-the-transfer-will-stop-the-partial-file = 传输将停止，部分下载文件会保留。

downloads-tui-c-confirm-cancellation-esc-back = c 确认取消 · Esc 返回

downloads-tui-restart-from-zero = 从头重新下载？

downloads-tui-the-previous-partial-file-is-kept = 先前的部分下载文件将保留。

downloads-tui-r-confirm-restart-esc-back = R 确认从头下载 · Esc 返回

downloads-tui-downloads-will-continue-in-the-daemon = 传输将在后台继续。

downloads-tui-q-enter-close-client-esc-back = q / Enter 关闭客户端 · Esc 返回

downloads-tui-f7-automations-weekly-schedule = F7  自动化：每周计划

downloads-tui-f6-manual-profile-control-in-downloads = F6 在下载页面手动控制当前配置文件中的任务

downloads-tui-a-add-an-http-https-download = a  添加 HTTP/HTTPS 下载

downloads-tui-settings-keeps-the-current-form = , 打开设置并保留当前表单

downloads-tui-literal-name-uuid-search-enter-applies = / 按名称或 UUID 进行字面搜索，按 Enter 应用

downloads-tui-t-state-f-queue-newer-older-f5 = t 状态　f 队列　[ 较新　] 较旧　F5 首页

downloads-tui-up-down-select-pageup-pagedown-scroll = ↑/↓ 选择　PageUp/PageDown 滚动

downloads-tui-enter-inspect-selection = Enter  查看所选条目

downloads-tui-c-cancel-selection-with-confirmation = c 取消所选任务（需要确认）

downloads-tui-s-start-a-job-saved-in-queue = s  启动保存在队列中的任务

downloads-tui-p-pause-and-save-pending-writes = p  暂停并保存待处理的写入

downloads-tui-r-resume-after-revalidation = r  重新验证后继续

downloads-tui-r-restart-from-zero-confirm = R  从头下载（需确认）

downloads-tui-u-change-link-and-restart-confirm = u 更换链接并重新开始（需要确认）

downloads-tui-o-m-policy-mirrors = o / m  策略 / 镜像来源

downloads-tui-g-shared-profile-limits = g  配置内共享的限制

downloads-tui-tab-next-field-in-the-form = Tab  移至表单的下一字段

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U  清空正在编辑的字段

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C 断开连接，任务继续运行

downloads-tui-esc-enter-back = Esc / Enter 返回

downloads-tui-selected-uuid-outside-page-enter-inspects = 选定的 UUID 不在本页，按 Enter 查看。

downloads-tui-f5-inspect-this-uuid = F5 查看此 UUID

downloads-tui-awaiting-acknowledgement-durable-barrier = 正在等待回执或持久写入屏障

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C 关闭客户端

downloads-tui-n-prepare-new-download-esc-keep-receipt = n 准备新下载
    Esc 保留回执并返回

downloads-tui-search-type-enter-apply-esc-finish-editing = 输入搜索内容　Enter 应用　Esc 结束编辑

downloads-tui-r-confirm-restart-esc-enter-back = R 确认从头下载 · Esc/Enter 返回

downloads-tui-c-confirm-cancellation-esc-enter-back = c 确认取消 · Esc/Enter 返回

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter 关闭客户端 · Esc 返回

downloads-tui-esc-enter-back-2 = Esc/Enter 返回

downloads-tui-f5-refresh-h-library-esc-back-q = F5 刷新　h 文件库　Backspace/Esc 返回　q 退出

downloads-tui-f6-profile-a-add-l-links-b = F6 配置文件　a 添加　l 链接　b 队列
    h 文件库　, 设置　/ 搜索　g　?　q

downloads-tui-schedule-review-disable-f7-blocked = 计划已阻止操作 · F7 审核或停用

downloads-tui-profile-status-pending-f6 = 正在等待配置状态 · F6

downloads-tui-profile-pausing-f6-barriers = 配置正在暂停 · F6 · 等待写入屏障

downloads-tui-profile-paused-f6-queue-waiting = 配置已暂停 · F6 · 队列等待中

downloads-tui-all = 全部

downloads-tui-unavailable = 不可用

downloads-tui-loading = 正在加载

downloads-tui-error = 错误

downloads-tui-changed-f5 = 已有变更：F5 刷新

downloads-tui-draft-search-enter-applies = 搜索草稿：按 Enter 应用

downloads-tui-reading-the-daemon-catalog = 正在加载下载列表…

downloads-tui-f5-retries-no-resident-jobs-does-not = 按 F5 刷新。

downloads-tui-no-rows-in-this-scope = 此范围内没有条目。

downloads-tui-review-search-state-queue-or-press-f5 = 请检查搜索条件、状态和队列，或按 F5 返回首页。

downloads-tui-your-next-download-starts-here = 在这里添加下一项下载。

downloads-tui-press-a-to-enter-a-url-and = 按 a 输入 URL 和目标文件路径。

downloads-tui-the-same-queue-is-available-on-the = 桌面端也可访问同一队列。

downloads-tui-record-retired-f5-refreshes = 记录已移除 · F5 刷新

downloads-tui-wait-review-schedule = 等待审核计划

downloads-tui-wait-profile-pause = 等待配置解除暂停

downloads-tui-name = 名称

downloads-tui-state-received = 状态 / 已接收

downloads-tui-state = 状态

downloads-tui-received-total = 已接收 / 总量

downloads-tui-record-retired = 记录已移除

downloads-tui-it-contains-no-executable-job-or-file = 其中不含可执行的任务或文件位置。

downloads-tui-h-library-f5-inspect-receipt-esc-back = h 文件库　F5 查看回执　Backspace/Esc 返回

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 重新查看同一 UUID。按 Esc 保留选择并返回。

downloads-tui-unknown = 未知

downloads-tui-saving-pending-writes-before-confirming-the-pause = 正在完成待处理的写入，随后将确认暂停。

downloads-tui-calculated-sha-256 = 已计算的 SHA-256：

downloads-tui-supplied-reference-sha-256 = 已提供的 SHA-256 参考值：

downloads-tui-a-match-does-not-establish-authenticity = 比对一致不能证明来源真实。

downloads-tui-local-fingerprint-without-reference-comparison = 本地指纹，未经参考值比对。

downloads-tui-public-diagnostic-abbreviated-private-record-retained = 公开诊断信息已缩短，私有记录已保留。

downloads-tui-esc-back = Backspace/Esc 返回

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = 正在恢复 { $count } 项

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = 已接收 { $received } 字节，已持久写入 { $durable } 字节

downloads-tui-filter-all = 全部

downloads-tui-page-newer = 较新

downloads-tui-page-older = 较早

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t 状态　f 队列　[ { $newer }　] { $older }　F5

downloads-tui-size-unknown = 未知

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = 自定义

downloads-tui-origin-global = 继承全局值

downloads-tui-origin-global-revision = 全局 r{ $revision }

downloads-tui-origin-profile = 配置文件 { $id } r{ $revision }

downloads-tui-origin-batch = 批次 { $id } r{ $revision }

downloads-tui-origin-queue = 继承自队列 { $id } r{ $revision }

downloads-tui-origin-mixed = 各字段的值来源

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = 正在读取记录…

downloads-tui-record-unavailable = 此视图中没有该记录。

downloads-tui-loading-record-revision = 正在读取记录的修订版本…

downloads-tui-record-observation = 上次读取的记录修订版本

downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } 个数据流
       *[other] { $streams } 个数据流
    } | 预计剩余 { $eta }

downloads-tui-job-id = ID：{ $id }

downloads-tui-detail-destination = 目标：{ $value }

downloads-tui-detail-source = 来源：{ $value }

downloads-tui-detail-received = 已接收：{ $value }

downloads-tui-detail-durable = 已持久写入：{ $bytes } 字节

downloads-tui-detail-generation = 代次：{ $generation }

downloads-tui-priority-low = 低

downloads-tui-priority-normal = 普通

downloads-tui-priority-high = 高

downloads-tui-detail-queue = 队列及优先级：{ $id } / { $priority }

downloads-tui-detail-policy-origin = 已应用的策略：{ $origin }

downloads-tui-detail-directory-origin = 已应用的目录：{ $origin }

downloads-tui-origin-mode = 模式：{ $origin }

downloads-tui-origin-streams = 数据流：{ $origin }

downloads-tui-origin-rate = 限速：{ $origin }

downloads-tui-detail-verification = 验证：{ $value }

downloads-tui-public-technical-message = 公开技术详情：{ $value }

downloads-tui-public-technical-action = 公开技术操作：{ $value }

downloads-tui-detail-transfer-policy = 模式：{ $mode }，上限：{ $ceiling }

downloads-tui-rate-unlimited = 无单任务上限，仍受共享上限约束

downloads-tui-detail-rate-cap = 任务限速：{ $rate }

downloads-tui-detail-mirrors = 镜像（从零重启，须提供 SHA-256）：{ $value }

downloads-gui-all-queues = 所有队列

downloads-gui-alternatives = 备选来源…

downloads-gui-applied-policy = 已应用的策略

downloads-gui-back = 返回

downloads-gui-cancel-confirm = 确认取消

downloads-gui-cancel-confirm-label = 确认取消下载

downloads-gui-cancel-download = 取消下载

downloads-gui-catalog-draft = 在搜索框中按 Enter 键应用更改。

downloads-gui-catalog-pending = 正在刷新下载列表…

downloads-gui-catalog-stale = 目录已更改，请从首页刷新。搜索条件和详情已保留。

downloads-gui-change-link = 更改链接…

downloads-gui-concurrency-label = 并发数决策

downloads-gui-connected = 已连接

downloads-gui-connected-stale = 已连接，需刷新状态

downloads-gui-connecting = 正在连接…

downloads-gui-control-barrier = 正在等待写入完成，最终状态尚未确认

downloads-gui-control-indeterminate = 结果无法确定，重试前请检查当前状态

downloads-gui-control-reconciled = 已查看当前状态，原请求仍未确认

downloads-gui-destination = 保存位置

downloads-gui-destination-origin = 目标设置的来源

downloads-gui-detail-elsewhere = 所选详情不在本页。翻页不会取消任务或移除该记录。

downloads-gui-diagnostic-abbreviated = 公开诊断信息已缩短，私有记录已保留。

downloads-gui-durable-label = 已确认写入磁盘

downloads-gui-empty-help = 请更改筛选或搜索条件并刷新，或在上方添加链接。

downloads-gui-empty-title = 结果中没有下载任务

downloads-gui-eta-label = 预计剩余时间

downloads-gui-eta-unavailable = 暂无可靠估计

downloads-gui-expected-sha256 = 已提供的 SHA-256 参考值

downloads-gui-field-options = 各字段实际生效的选项…

downloads-gui-filter-by-queue = 按队列筛选下载

downloads-gui-filter-by-state = 按状态筛选下载

downloads-gui-inspect-by-id = 按 UUID 查看详情

downloads-gui-inspected-id = 已查看的 UUID

downloads-gui-inspection-not-observed = 当前控制状态中没有此 UUID。请刷新以查看记录，仅凭缺失无法确认记录已移除。

downloads-gui-inspection-unconfirmed = 详情尚未确认

downloads-gui-list-keyboard = 使用方向键切换行，空格标记或取消标记下载，也可使用各行的“标记”按钮并选择要检查的操作。Enter 打开概览，S 启动已保存的任务，P 暂停，R 恢复，Shift+R 打开重新开始选项。

downloads-gui-loading-help = 正在读取此配置文件的队列和历史记录。

downloads-gui-loading-title = 正在加载下载列表

downloads-gui-local-sha256 = 本地 SHA-256 指纹

downloads-gui-lookup-label = 查询记录

downloads-gui-lookup-pending = 正在读取所选 UUID，收到响应前将保留先前的详情。

downloads-gui-mirrors-empty = 未配置备选来源

downloads-gui-mirrors-label = 备选来源

downloads-gui-newer = 较新

downloads-gui-older = 较早

downloads-gui-operation-busy = 请等待当前操作确认后再发送下一项操作。

downloads-gui-options = 选项…

downloads-gui-origin = 来源

downloads-gui-overview = 概览

downloads-gui-overview-accessible = 下载概览

downloads-gui-pausing = 正在暂停…

downloads-gui-payload-cap-label = 有效载荷上限

downloads-gui-payload-unlimited = 无单任务上限

downloads-gui-queue-options = 队列和优先级…

downloads-gui-queue-priority-label = 队列 / 优先级

downloads-gui-queue-unavailable = 队列不可用

downloads-gui-received = 已接收

downloads-gui-recovery-cancelled = 下载已取消。从零重新开始时，将保留先前的临时文件。

downloads-gui-recovery-held = 已保存在队列中。选择“开始”前不会下载，可先调整选项或取消任务。

downloads-gui-recovery-mismatch = 文件指纹与参考值不符。临时文件已保留，尚未发布。再次下载前请检查参考值。

downloads-gui-recovery-pausing = 正在保存待处理的写入，完成后暂停。

downloads-gui-recovery-resumable = 已保存的数据可能可重用。恢复时会重新检查文件和服务器，再决定是否继续。

downloads-gui-recovery-unavailable = 没有有效的恢复检查点。可从零重新开始，并保留先前的临时文件。

downloads-gui-refresh = 刷新

downloads-gui-refresh-first = 刷新第一页

downloads-gui-resources = 资源

downloads-gui-resources-accessible = 配置限制及逻辑存储用量

downloads-gui-restart = 从头重新开始…

downloads-gui-restart-confirm = 确认重新开始

downloads-gui-restart-confirm-label = 确认从头下载

downloads-gui-retired-label = 记录已移除

downloads-gui-retired-record = 已移除的记录

downloads-gui-retry-stale = 任务已更改或连接已断开，重新启动前请检查其状态。

downloads-gui-search = 搜索

downloads-gui-search-accessible = 按名称或 UUID 搜索下载，按 Enter 应用

downloads-gui-sections = 分区

downloads-gui-settings-shortcut = 设置，Ctrl+,

downloads-gui-status = 状态

downloads-gui-record-inspected = 已查看记录 · 修订版本 { $revision }

downloads-gui-streams-label = 活动并发流 / 上限

downloads-gui-switch-language = 切换语言

downloads-gui-throughput-label = 有效吞吐量

downloads-gui-transfer-mode = 传输模式

downloads-gui-unread-help = 请检查与本地服务的连接，然后刷新列表。

downloads-gui-unread-title = 无法加载下载列表

downloads-gui-verification-label = 比较

downloads-gui-your-downloads = 我的下载

downloads-gui-inspect-current = 查看当前状态

downloads-gui-job-operation = 任务操作

downloads-gui-keyboard-help = Ctrl+N 添加　Ctrl+F 搜索　↑↓ 选择　Enter 详情　Ctrl+PageUp/PageDown 较新/较旧　Ctrl+R 首页　S 开始　P 暂停　R 恢复。关闭后下载继续运行。

downloads-gui-pending-configuration = 正在等待配置确认，已编辑的字段会保留。

downloads-gui-pending-links = 正在等待链接批次确认，其中的条目和本次下载草稿已保留。

downloads-gui-pending-resources = 正在等待资源设置确认，已修改的字段会保留。

downloads-gui-reconnect = 重新连接

downloads-gui-reconnected-catalog = 已重新连接，请刷新目录。当前页和搜索条件已保留。

downloads-gui-reconnected-detail = 已重新连接。请再次查看此 UUID，最近一次获取的状态已保留。

downloads-gui-actions-aria = 操作：{ $name }

downloads-gui-cancel-description = 取消 { $name } 将停止此次下载。部分下载文件及已完成的文件会保留。

downloads-gui-close = 关闭

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · 记录已移除 r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = 全部

downloads-gui-filter-state = 状态：{ $state }

downloads-gui-inspection-error = { $detail } 请刷新此记录以重试，不会启动下载。

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = 批次 { $id } r{ $revision }

downloads-gui-origin-custom = 自定义

downloads-gui-origin-global = 继承全局值

downloads-gui-origin-global-revision = 全局 r{ $revision }

downloads-gui-origin-mixed = 各字段的值来源

downloads-gui-origin-profile = 配置文件 { $id } r{ $revision }

downloads-gui-origin-queue = 继承自队列 { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } 字节/秒

downloads-gui-policy-origins = 模式：{ $mode } · 数据流：{ $streams } · 速率：{ $rate }

downloads-gui-priority-high = 高

downloads-gui-priority-low = 低

downloads-gui-priority-normal = 普通

downloads-gui-problem-technical = 原始诊断摘录（未翻译）：{ $message } · 原始操作：{ $action }

downloads-gui-profile-summary = 配置文件：{ $profile } · 活动：{ $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / 未知

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = 正在恢复待处理任务：{ $pending }。请等待恢复完成后再修改下载。

downloads-gui-retired-detail = 记录已移除 · { $id } · r{ $previous } → r{ $revision } · 回执 { $sequence }。待处理的操作完成后，文件库将显示此回执。当前没有可执行任务。

downloads-gui-retry-description = 重新开始“{ $name }”。下载将从零开始，之前的临时文件会单独保留。已接收：{ $received }，已持久写入磁盘：{ $durable }。

downloads-gui-row-retired = 记录 { $id } 已移除。请查看其回执或刷新目录。

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = 结果：{ $filter }

downloads-gui-scope-queue = 结果：{ $filter } · 队列 { $queue }

downloads-gui-scope-queue-search = 结果：{ $filter } · 队列 { $queue } · 搜索：{ $search }

downloads-gui-scope-search = 结果：{ $filter } · 搜索：{ $search }

downloads-gui-search-placeholder = 按名称或 UUID 搜索

downloads-gui-shown = 已显示：{ $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/秒

downloads-units-seconds = { $seconds } 秒

downloads-units-minutes = { $minutes } 分 { $seconds } 秒

downloads-units-hours = { $hours } 小时 { $minutes } 分 { $seconds } 秒

downloads-gui-keyboard-settings = Tab 切换传输、配置文件、资源和浏览器集成　Ctrl+逗号 打开设置。

downloads-gui-keyboard-library = Ctrl+F 搜索　↑↓ 选择　Enter 查看　Esc 返回。打开文件和显示其位置都需明确操作，移除记录会保留文件。

downloads-gui-keyboard-schedule = Tab 切换日期、时间、时区和操作　Ctrl+Enter 以禁用状态保存　Ctrl+Shift+P 请求预览　F5 刷新状态和修订版本并保留字段　Esc 返回并保留草稿。停用不会恢复传输。

downloads-gui-keyboard-queues = Ctrl+Shift+Q 队列　Tab 切换控件　Esc 返回。优先级影响接纳顺序，不改变带宽。关闭客户端后守护进程会继续运行。

downloads-gui-keyboard-links = Ctrl+Shift+N 链接　Ctrl+O 导入文件　Ctrl+Enter 检查　↑↓ 选择行　空格 纳入　Enter 编辑　Esc 返回。导入和粘贴都不会启动下载。

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = 客户端已断开，守护进程会继续执行任务。

downloads-cli-wait-timeout = 等待已超时，守护进程仍保留该任务。

completion-cli-about = 将 shell 补全脚本写至标准输出。生成脚本不会安装它或启动守护进程。

completion-cli-shell = 要加载此脚本的 shell。

completion-cli-script-only = 补全文件是供 shell 使用的脚本。生成时请省略 --json。

completion-cli-write-failed = 无法写入命令补全脚本

completion-cli-no-directory-match = 没有匹配的目录

downloads-help-root = Liquid — 通过本地守护进程管理下载

downloads-help-exits = 退出终端界面或中断 --wait 会断开客户端，任务继续运行。退出码：0 成功，1 失败，2 参数错误，3 需要干预，4 守护进程或协议错误，5 超时。

downloads-help-url = HTTP/HTTPS 来源 URL。

downloads-help-output = 目标文件路径，已有文件不会被覆盖。

downloads-help-queue = 队列 UUID。省略的字段使用继承值。

downloads-help-queue-revision = 首次接纳时的队列修订版本。省略时将读取修订版本，以便在重试时核对。

downloads-help-filename = 请输入继承目录下的文件名，无需填写路径。

downloads-help-sha = SHA-256 参考值须为 64 个十六进制字符。文件须通过比对才能发布。

downloads-help-hold = 保存但暂不启动。运行 liquid start UUID 开始下载。

downloads-help-wait = 等待结果。任务暂停时以退出码 3 退出，按 Ctrl+C 仅断开连接。

downloads-help-timeout = --wait 的等待时间为 1 至 31536000 秒，超时后下载仍会继续。

downloads-help-inherit-mode = 继承传输模式。

downloads-help-inherit-streams = 继承并发流上限。

downloads-help-inherit-rate = 继承速率限制，--rate 0 可清除该任务自身的限速。

downloads-help-filter-scope = 仅筛选列表，任务不受影响。

downloads-help-filter-missing = 不可用：{ $id }

downloads-error-rate-scope-capacity = 限速额度正在使用或仍在补充。请稍候并检查任务状态，再决定是否重试。代码：{ $code }。

downloads-error-rate-scope-in-use = 同一任务的另一项传输仍在使用该限速额度。请等待它结束，然后刷新状态。代码：{ $code }。

downloads-reason-queue-wait = 有一个数据流正在等待队列释放带宽。

downloads-reason-budget-wait = 有一个数据流正在等待本地可用带宽。

downloads-cli-signal-unavailable = 无法监听中断信号，守护进程仍在运行。

downloads-selection-mark = 标记

downloads-selection-marked-row = 已标记 · { $row }

downloads-selection-unmark = 取消标记

downloads-selection-review = 审核所选条目

downloads-selection-apply = 应用

downloads-selection-clear = 清除选择

downloads-selection-back = 返回，不发送

downloads-selection-close = 关闭

downloads-selection-notice = 此操作仅影响列出的修订版本，每项下载各有结果。暂停请求已接纳时，仍可能在等待磁盘写入完成。

downloads-selection-waiting = 正在等待守护进程的回执。

downloads-selection-unconfirmed = 结果未确认。请先查看各个已标记的 UUID，再决定下一步。清除此视图不会取消或重复执行命令。

downloads-selection-result-title = 选择结果

downloads-selection-operation = { $action } · 请求 { $request }

downloads-selection-scope = 已选 { $count } 个下载任务

downloads-selection-target = { $id } · 修订版本 { $revision }

downloads-selection-accepted = { $target } · 已接纳：{ $state }，修订版本 { $revision }

downloads-selection-invalid = [{ $code }] 请选择 1 至 32 个不同的 UUID，并为每个 UUID 提供已读取的正整数修订版本。

downloads-selection-full = [{ $code }] 已标记 32 项下载。请先取消标记一项，再标记其他下载。

downloads-selection-duplicate = [{ $code }] UUID 重复。每个 UUID 只能列出一次。

downloads-selection-uncertain-error = [{ $code }] 结果未确认。请先查看此 UUID，再决定下一步。

downloads-selection-not-attempted = [{ $code }] 先前有一项结果未确认，因此未对此下载执行操作。

downloads-selection-tui-hint = 空格键标记 · M 审核

downloads-selection-tui-review-keys = ←/→ 选择操作　↑/↓ 滚动　Enter 检查　X 清除　Esc 返回

downloads-selection-tui-confirm-keys = Y 应用 · Esc 返回

downloads-selection-tui-read-keys = ↑/↓ 滚动 · X 清除 · Esc 返回

downloads-selection-tui-pending-keys = ↑/↓ 滚动 · Esc 返回

downloads-selection-tui-offline = 请刷新连接，等待配置文件恢复完成后再发送。

downloads-selection-tui-empty = 尚未标记任何下载。请返回并在所需条目上按空格键进行标记。

downloads-selection-cli-help = 检查针对指定任务修订版本的控制操作。仅在指定 --apply 时发送。

downloads-selection-cli-targets = 按处理顺序列出 1 至 32 个不同的 UUID@REV 条目。

downloads-selection-cli-apply = 仅一次发送已检查的各个修订版本，个别条目可能失败。

downloads-selection-cli-preview = 本地检查。要发送请求，请原样使用这些参数并添加 --apply。

downloads-gui-start-title = 首次下载

downloads-gui-start-caption = 将链接拖到此处，或粘贴网址开始下载。

downloads-gui-paste = 粘贴链接

downloads-gui-keys = 键盘快捷键

downloads-gui-active = 进行中

downloads-gui-activity = 活动

downloads-gui-files = 文件

downloads-gui-origins = 来源

downloads-gui-job-options = 选项

downloads-gui-all-actions = 搜索操作

downloads-gui-clear-search = 清除筛选条件

downloads-gui-global-speed = 总速度

downloads-gui-protocols = 其他协议

downloads-gui-close-notice = 关闭此窗口后传输仍会继续。
