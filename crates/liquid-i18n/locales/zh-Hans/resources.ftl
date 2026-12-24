## Resources. Missing translations use the English catalog.

resources-common-conflict = 其他客户端更改了资源设置。请比对当前值并刷新修订版本后再保存，草稿已保留。代码：{ $code }

resources-common-invalid-limits = 任务数、数据流数或每卷写入器数须为 1 至 64。速率最高为 1 TiB/s，也可不设自身限速。请更正字段后再保存。代码：{ $code }

resources-common-invalid-quotas = 每个逻辑配额须介于 65536 字节与 1 TiB 之间。调低配额时已有的预留和文件将保留。代码：{ $code }

resources-common-quota-exceeded = 逻辑配额阻止了此次操作。请检查用量和预留，提高配额或明确移除记录并保留其文件。代码：{ $code }

resources-common-revision = 修订版本：{ $value }

resources-common-active = 活动任务：{ $value }

resources-common-global-streams = 全局数据流数：{ $value }

resources-common-host-streams = 每台主机的数据流数：{ $value }

resources-common-writers = 每卷写入器数：{ $value }

resources-common-global-rate = 全局速率：{ $value }

resources-common-host-rate = 每台主机的速率：{ $value }

resources-common-quota-revision = 配额修订版本：{ $value }

resources-common-job-json = 任务 JSON：{ $value } 字节

resources-common-metadata = 元数据：{ $value } 字节

resources-common-ledger = 区段账本：{ $value } 字节

resources-common-events = 事件：{ $value } 字节

resources-home-title = 配置设置

resources-home-scope = 桌面和终端共用这些设置。切换页面会保留草稿，保存后更改生效。

resources-home-draft = 已保存的草稿：{ $name }

resources-home-resume = 继续编辑

resources-home-discard = 放弃本次本地编辑

resources-home-transfer = 传输

resources-home-defaults = 全局默认值 r{ $revision } · { $mode } · 数据流上限 { $streams }

resources-home-transfer-scope = 新下载使用的策略和目录。已接纳的下载和批次保留原有选项。

resources-home-edit-defaults = 编辑全局默认值

resources-home-profiles = 传输配置

resources-home-profiles-summary = 已保存 { $count } 个配置文件。队列可重用这些方案，并按字段继承设置。

resources-home-manage-profiles = 管理配置

resources-home-resources = 资源

resources-home-limits = 限制 r{ $revision } · 活动任务 { $jobs } · 全局数据流 { $streams } · 每卷取用 { $writers } 个写入器

resources-home-resources-scope = 查看任务、数据流、写入器、速度限制及逻辑存储用量。调低活动任务数时，正在下载的任务会继续，后续任务将等待。

resources-home-open-resources = 查看共享资源

resources-tui-options-per-field = 各字段的选项

resources-tui-profile-limits = 配置限制

resources-tui-mirrors = 镜像

resources-tui-transfer-policy = 传输策略

resources-tui-mode-keep-inherit-value = 模式：keep、inherit 或具体值

resources-tui-streams-keep-inherit-1-64 = 并发流：keep、inherit 或 1..64

resources-tui-rate-keep-inherit-0 = 速率：keep、inherit 或 0 以上的值

resources-tui-mode-inherit-value = 模式：inherit 或具体值

resources-tui-streams-inherit-1-64 = 并发流：inherit 或 1..64

resources-tui-rate-inherit-0 = 速率：inherit 或 0 以上的值

resources-tui-empty = 空

resources-tui-supplied = 已提供

resources-tui-waiting-for-confirmation = 正在等待确认…

resources-tui-prepare-ctrl-g-previews = [ 准备 · Ctrl+G 预览 ]

resources-tui-apply-list-empty-clears = [ 应用列表，留空则清除 ]

resources-tui-apply = [ 应用 ]

resources-tui-refresh-revision-keep-fields = [ 刷新修订版本并保留字段 ]

resources-tui-discard-edits-reload-observed = [ 放弃编辑并重新加载观测值 ]

resources-tui-up-down-tab-choose-enter-open = ↑/↓/Tab 选择 · Enter 打开

resources-tui-transfer-defaults = 默认传输设置

resources-tui-new-downloads-accepted-jobs-keep-their-options = 适用于新下载，已接纳的任务保留原有选项。

resources-tui-transfer-profiles = 传输配置

resources-tui-reusable-recipes-selected-by-queues = 队列选用的可复用设置方案。

resources-tui-resources = 资源

resources-tui-shared-limits-and-observed-logical-usage = 共享限制与已观测的逻辑用量。

resources-tui-shared-daemon-settings = 共享守护进程设置

resources-tui-individual-metadata-limits = 各项元数据的上限

resources-tui-incompatible-limits-use-the-same-version = 限制不兼容，请使用相同版本。

resources-tui-per-item-technical-limits-read-only-here = 每条记录的技术限制，在此处仅供查看。

resources-tui-global-byte-quotas-and-reservations-apply-per = 除这些限制外，各个池还分别执行全局字节配额和预留限制。

resources-tui-storage-quotas = 存储配额

resources-tui-quota-revision = 配额修订版本

resources-tui-over-quota = · 超出配额

resources-tui-used-reserved-committed-quota-in-logical-bytes = 已用 + 已预留 = 已承诺用量 / 配额，单位为逻辑字节。

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = 降低配额不会影响已有预留和活动下载。接纳新任务或增加用量时，可能需要等待或被拒绝。

resources-tui-new-acceptance-pre-reserves-up-to-540672 = 接纳新任务时会预留最多 540672 字节的 JSON 和 65536 字节的元数据，配额过小可能导致无法接纳。

resources-tui-events-are-pruned-by-bytes-and-a = 事件受字节数和最近 1024 个事件的窗口限制，超出的事件将被清理。事件没有持久预留空间。

resources-tui-retire-records-to-free-metadata-or-raise = 请移除记录以释放元数据空间，或提高配额。Liquid 不会自动删除文件。

resources-tui-observed-logical-use = 已观测的逻辑用量

resources-tui-current-observation = 当前观测值

resources-tui-last-observation-refresh = 显示上次观测值，请刷新

resources-tui-no-observation-connect-to-the-daemon = 尚无观测值，请连接守护进程

resources-tui-invalid-counters-refresh-the-connection = 计数器无效，请刷新连接

resources-tui-accounting-revision = 用量统计修订版本

resources-tui-other-metadata = 其他元数据

resources-tui-retained-jobs = 保留完整记录的任务

resources-tui-anchors = 锚点

resources-tui-accepted-requests = 已受理的请求

resources-tui-retired-jobs = 已移除的任务

resources-tui-ledger-blocks = 块记录表中的块

resources-tui-ledger-generations = 块记录表的代数

resources-tui-event-count = 事件数量

resources-tui-text-utf-8-integer-8-logical-b = TEXT 按 UTF-8 计算；INTEGER 按 8 个逻辑字节计算。

resources-tui-observed-logical-counts-quotas-and-reservations-are = 这里显示已读取的逻辑用量，各个池分别执行配额和预留限制。

resources-tui-not-disk-size-db-wal-indexes-backups = 此值不代表磁盘用量、数据库、WAL、索引、备份或驻留内存大小。

resources-tui-downloaded-file-payload-bytes-are-outside-these = 这些计数不含下载文件的有效载荷字节数。

resources-tui-revision-refreshed-four-fields-kept = 修订版本已刷新，四个字段均已保留。

resources-tui-wait-for-resource-confirmation-fields-are-kept = 请等待资源设置确认，字段内容已保留。

resources-tui-refresh-the-daemon-observation-before-applying = 应用前请向守护进程重新获取当前状态。

resources-tui-quotas-changed-compare-and-refresh-the-revision = 配额已更改。请比对并刷新修订版本，草稿已保留。

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = 每个池请输入 65536 至 1099511627776 之间的整数字节数。

resources-tui-refresh-revision = [ 刷新修订版本 ]

resources-tui-discard-edit = [ 放弃编辑 ]

resources-tui-compare-baseline-current-edited = [ 比较基准值、当前值和编辑值 ]

resources-tui-lowering-preserves-credit-no-file-deletion = 调低上限会保留已获得的额度，文件也会保留。

resources-tui-events-b = 事件（B）

resources-tui-field-mode = 模式

resources-tui-field-stream-ceiling = 并发流上限

resources-tui-field-bytes-per-second = 字节/秒（0 表示无限制）

resources-tui-field-link-1 = 链接 1

resources-tui-field-link-2 = 链接 2

resources-tui-field-link-3 = 链接 3

resources-tui-field-link-4 = 链接 4

resources-tui-field-active-jobs = 活动任务

resources-tui-field-global-streams = 全局并发流

resources-tui-field-host-streams = 每台主机的并发流

resources-tui-field-volume-writers = 每个卷的并发写入数

resources-tui-field-global-rate = 全局速率（字节/秒，0 表示无限制）

resources-tui-field-host-rate = 每台主机的速率（字节/秒，0 表示无限制）

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = 当前值：{ $value }

resources-tui-edited-value = 已修改：{ $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = 不适用

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = HTTP URL

resources-tui-metadata-strong-etag = 强 ETag

resources-tui-metadata-execution-base = 执行基础数据 JSON

resources-tui-metadata-legacy-record = 旧版私有记录

resources-tui-metadata-transition-growth = 状态转换产生的增量

resources-tui-metadata-private-page = 私有页面

resources-tui-metadata-public-job = 公开任务 DTO

resources-tui-metadata-diagnostic-text = 诊断信息

resources-tui-metadata-diagnostic-code = 诊断代码

resources-tui-metadata-metric-reason = 指标说明

resources-tui-pool-job-json = 任务 JSON

resources-tui-pool-metadata = 元数据

resources-tui-pool-ledger = 块记录表

resources-tui-pool-events = 事件

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = 有效预留：{ $active }，等待接纳：{ $pending }

resources-tui-legacy-reservations-count = 旧版状态切换：{ $transitions }，旧版请求预留：{ $intents }

resources-tui-quota-caption = 配额草稿 r{ $revision } / { $observed }
    F2 用量　F3 限制

resources-tui-quota-baseline-current = 基准：{ $base } | 当前：{ $current }

resources-tui-quota-job-json = 任务 JSON（B）

resources-tui-quota-metadata = 元数据（B）

resources-tui-quota-ledger = 块记录表（B）

resources-tui-quotas-saved = 存储配额已保存。

resources-tui-unexpected-quota-ack = 存储配额的确认响应异常。请刷新修订版本并检查后再应用，草稿已保留。

resources-gui-accepted-requests-2 = 已受理的请求

resources-gui-active-jobs-1-64 = 活动任务数（1–64）

resources-gui-apply-quotas = 应用配额

resources-gui-back-keep-draft = 返回并保留草稿

resources-gui-back-keep-drafts = 返回并保留草稿

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Enter 应用配额，Tab 切换四个字段、对比和操作，Esc 保留两份草稿。

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Enter 保存资源设置，Tab 切换六个字段和操作，Esc 保留草稿。

resources-gui-diagnostic-code = 诊断代码

resources-gui-diagnostic-text = 诊断信息

resources-gui-discard-edit = 放弃编辑

resources-gui-discard-edit-load-current-values = 放弃编辑并加载当前值

resources-gui-download-limits = 下载限制

resources-gui-edit-discarded-all-six-fields-now-show-the-current = 已放弃修改。六个字段现均显示当前限制，未应用任何更改。

resources-gui-events-b = 事件（B）

resources-gui-execution-base-json = 执行基础数据 JSON

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = 四个池的逻辑字节配额各为 65536 字节至 1 TiB。调低配额会保留已预留的额度和活动下载，接纳新任务或增加用量可能需要等待或被拒绝。移除记录会释放元数据并保留文件。接纳新任务时预留最多 540672 字节的 JSON 和 65536 字节的元数据，配额过小可能导致无法接纳。事件按字节数和最近 1024 个事件的窗口清理，无持久预留。这些数值不表示磁盘剩余空间或驻留内存（RSS）。

resources-gui-global-speed-bytes-s-empty-or-0-for-no = 全局限速（字节/秒，留空或填 0 表示不限速）

resources-gui-global-streams-1-64 = 全局并发流（1–64）

resources-gui-http-url = HTTP URL

resources-gui-individual-metadata-limits = 各项元数据的上限

resources-gui-job-anchors-2 = 任务锚点

resources-gui-job-and-anchor-json = 任务与锚点 JSON

resources-gui-ledger-blocks = 块记录表中的块

resources-gui-ledger-generations = 块记录表的代数

resources-gui-legacy-private-record = 旧版私有记录

resources-gui-limits-changed-in-another-client-compare-current-values-and = 其他客户端更改了限制。请比对当前值并刷新修订版本，草稿已保留。

resources-gui-limits-saved-for-all-downloads-in-this-profile = 已为此配置文件中的所有下载保存限制。

resources-gui-live-limits-for-all-downloads-in-this-profile-when = 当前配置文件的所有下载共享这些实时限制。调低活动任务数时，正在下载的任务会继续，后续任务将等待。速率仅统计文件字节，不计 TLS/TCP 开销。

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = 配置文件的逻辑字节数按以下方式计算：TEXT 计原始 UTF-8 字节数，每个非空 INTEGER 计 8 字节。JSON 包含已移除记录保留的关联数据，区段账本包含保留的旧代数据。总数不表示 SQLite 实际占用、索引、WAL、备份、下载文件或内存驻留集（RSS）的大小。各池分别执行逻辑配额和预留，详见“存储配额”。

resources-gui-logical-profile-storage-usage = 配置的逻辑存储用量

resources-gui-logical-total = 逻辑总量

resources-gui-metric-reason = 指标说明

resources-gui-n-a = 不适用

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = 尚未从守护进程读取到数据。请连接此配置文件以查看存储用量。

resources-gui-no-own-cap = 未设单独上限

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = 尚未获得有效的存储用量数据，将再次查询守护进程。

resources-gui-other-metadata = 其他元数据

resources-gui-private-page = 私有页面

resources-gui-public-job-dto = 公开任务 DTO

resources-gui-quotas-changed-in-another-client-compare-current-values-and = 其他客户端更改了配额。请比对当前值并刷新修订版本，字段内容已保留。

resources-gui-read-only-individual-technical-limits-for-this-version-these = 此处仅显示本版本的单项技术限制。要查看和编辑四个存储池的全局配额与预留，请打开“存储配额”。

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = 已重新连接。重试前请查看当前配额并刷新修订版本，字段内容已保留。

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = 已重新连接。请检查当前值并刷新修订版本，再次保存。字段内容已保留。

resources-gui-refresh-revision-keep-fields = 刷新修订版本并保留字段

resources-gui-resources = 资源

resources-gui-resume-ledger = 续传块记录表

resources-gui-retained-events = 保留的事件

resources-gui-retained-records-2 = 保留的记录

resources-gui-retired-records = 已移除的记录

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = 修订版本已刷新，修改的字段已保留，尚未应用更改。请检查后再保存。

resources-gui-revision-refreshed-four-fields-are-kept = 修订版本已刷新，四个字段均已保留。

resources-gui-shared-resources = 共享资源

resources-gui-speed-per-host-bytes-s-empty-or-0-for = 每台主机的限速（字节/秒，留空或填 0 表示不限速）

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = 存储用量数据不一致，暂时无法显示。请重新连接此配置文件以再次读取。

resources-gui-storage-quotas = 存储配额

resources-gui-storage-quotas-saved-for-this-profile = 此配置的存储配额已保存。

resources-gui-storage-usage = 存储用量

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = 存储用量只供查看。按 Tab 在各面板及返回按钮间切换，Esc 会保留限制草稿。

resources-gui-streams-per-host-1-64 = 每台主机的并发流（1–64）

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = 修订版本已更改。字段已保留，刷新修订版本不会应用草稿。

resources-gui-transition-growth = 状态转换产生的增量

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = 每个池请输入 65536 至 1099511627776 之间的整数字节数。

resources-gui-used-reserved-committed-quota-logical-bytes = 已用 + 已预留 = 已承诺用量 / 配额（逻辑字节数）

resources-gui-view-download-limits-keep-fields = 查看下载限制并保留字段

resources-gui-view-logical-storage-usage-keep-fields = 查看逻辑存储用量并保留字段

resources-gui-view-storage-quotas-keep-both-drafts = 查看存储配额并保留两份草稿

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = 正在等待资源设置确认。可继续查看两个面板，两份草稿均已保留。

resources-gui-writers-per-volume-1-64 = 每个卷的并发写入数（1–64）

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } 字节 · 已超过配额

resources-gui-count-capacity = 当前数量限制：保留记录 { $records } 条 · 任务关联记录 { $anchors } 条 · 已接纳请求 { $requests } 条。任务关联记录包括已移除的记录。桌面和终端共用同一配置文件的这些限制。

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = 当前 r{ $revision }：{ $summary }

resources-gui-draft-revision-value = 草稿修订版本 r{ $revision }

resources-gui-invalid-limits-help = 请输入整数。任务数、数据流数或每卷写入器数为 1 至 64。速率单位为字节/秒，最高 1 TiB/s。留空或填 0 可清除限速。

resources-gui-job-json = 任务 JSON

resources-gui-job-json-bytes = 任务 JSON（B）

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = 最近一次获取的限制 r{ $revision }：{ $summary }

resources-gui-ledger-bytes = 块记录表（B）

resources-gui-limits-reply-mismatch = 响应与提交的修订版本和六个值不符，应用操作尚未确认。请保留草稿并查看当前值。

resources-gui-limits-summary = 活动：{ $active } · 全局数据流：{ $global } · 每台主机的数据流：{ $host } · 每卷写入器：{ $writers } · 全局限速（字节/秒）：{ $global-rate } · 每台主机限速（字节/秒）：{ $host-rate }

resources-gui-metadata-bytes = 元数据（B）

resources-gui-observation-failed = 无法刷新守护进程状态：{ $error }。已保留最近一次读取的状态并将再次查询，限制草稿保持原样。

resources-gui-quota-comparison = 基准：{ $baseline } · 当前：{ $current }

resources-gui-quota-reply-mismatch = 响应与提交的修订版本和四项配额不符，应用操作尚未确认。请保留草稿并查看当前配额。

resources-gui-quota-revisions = 配额草稿 r{ $draft } · 已读取 { $current }

resources-gui-reservation-counts = 有效预留：{ $active } · 等待接纳：{ $pending } · 旧版状态切换：{ $transitions } · 旧版请求预留：{ $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = 保存资源设置

resources-gui-storage-status-current = 存储状态 r{ $revision } · 已随守护进程状态一起刷新。

resources-gui-storage-status-offline = 存储状态 r{ $revision } · 当前离线，最近一次读取的状态可能已过期。

resources-gui-storage-status-stale = 存储状态 r{ $revision } · 无法获得当前状态，最近一次读取的状态可能已过期。

resources-gui-strong-etag = 强 ETag

resources-gui-waiting-for-confirmation = 正在等待确认…

resources-home-observation-current = 当前从守护进程读取的数据。以下摘要均来自同一次读取。

resources-home-observation-last-known = 此处为最近一次有效读取，尚未刷新，可能已过期。草稿已保留。

resources-home-observation-unavailable = 尚未从守护进程读取到有效数据。请连接此配置文件以查看设置摘要。

resources-home-observation-value-unavailable = 没有有效观测值

pc-gui-group = 控制此配置中的所有下载

pc-gui-schedule-review = 计划需要检查，新的启动请求已被阻止。请检查或禁用计划，活动任务保持原有状态。

pc-gui-review-schedule = 审核计划

pc-gui-pause-label = 暂停此配置文件中的任务并等待写入完成

pc-gui-continue-label = 仅恢复因此配置的暂停操作而暂停的任务

pc-gui-refresh = 刷新状态

pc-gui-scope = 范围

pc-gui-scope-detail = 暂停将阻止新任务启动，并等待活动任务写入完成。继续时，在队列中等待启动的任务和单独暂停的任务保持原状，无法安全续传的下载不会重启。

pc-gui-unknown-guidance = 请刷新以核对同一请求。放弃跟踪不会取消守护进程的操作。

pc-gui-discard = 放弃跟踪

pc-gui-unobserved = 配置：等待获取状态

pc-gui-profile-state = 配置文件：{ $phase }

pc-gui-last-known = { $status } · 最近一次获取的状态

pc-gui-receipt = { $action }：{ $phase } · 请求 { $request } · 预期修订版本 { $revision }

pc-gui-cohort = 修订版本 { $revision } · 已纳入 { $included } · 待处理 { $pending } · 已暂停 { $paused } · 已跳过 { $skipped } · 已恢复 { $continued }

appearance-title = 外观
appearance-compact = 紧凑列表
appearance-confirm-exit = 有传输任务时在关闭前询问
appearance-on = 开
appearance-off = 关
appearance-saving = 正在保存…
appearance-failed = 未能保存。请检查服务连接，然后重试。
appearance-close-remember = 记住并关闭
appearance-close-title = 关闭 Liquid？
appearance-close-info = 传输将在后台继续。重新打开此配置即可查看。
appearance-close-now = 关闭客户端
appearance-stay = 返回
appearance-hint = 此配置的桌面和终端共用这些设置。

activity-title = 正在传输
activity-open = 打开分类即可查看任务。
activity-tools = 按 F10 打开工具
activity-count = { $group } · { $count }
activity-recent = 最近的传输
activity-history-error = 未能加载部分传输记录。
activity-all = 查看全部
activity-technical = 技术详情
activity-selected-files = 已选择的文件
