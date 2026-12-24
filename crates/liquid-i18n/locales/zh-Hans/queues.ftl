## Queues. Missing translations use the English catalog.

queues-common-conflict = 选择后数据已有变化。请保留草稿，刷新修订版本或预览后再确认。（{ $code }）

queues-common-unavailable = 队列已不可用，请刷新列表并另选队列，任务和文件会保留。（{ $code }）

queues-common-protected = 无法移除“常规”队列。您可以编辑该队列或另建队列。（{ $code }）

queues-common-in-use = 有任务或待处理条目正在使用此队列。请先移动任务或更改待处理批次的队列，再移除此队列。文件将保留。（{ $code }）

queues-common-capacity = 已达到 32 个活动队列的上限。请移除一个未使用的队列，“常规”队列将保留。（{ $code }）

queues-common-history-capacity = 已达到 4096 条保留队列请求的上限。请使用其他配置文件，先前的请求标识会保留。（{ $code }）

queues-common-invalid = 请检查名称（1 至 128 字节）、任务数上限（1 至 64）和目录绝对路径。（{ $code }）

queues-common-directory = 接纳前请检查目标目录或其继承设置。（{ $code }）

queues-common-intention-conflict = 此标识已用于不同的参数。请查看原请求，或明确准备一个新请求。（{ $code }）

queues-common-ambiguous = 同时提供了整套自定义选项和逐字段自定义选项，请只使用其中一种表示方式。（{ $code }）

queues-common-public-diagnostic = { $guidance }
    公开消息：{ $message }
    恢复操作：{ $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · 活动 { $active }/{ $limit } · 等待 { $waiting } · 暂缓 { $held } · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = 接纳优先级：{ $priority }，活动任务上限：{ $limit }

queues-common-directory-intent = 新接纳任务的目标目录：{ $directory }

queues-common-profile = 传输基准：{ $profile }

queues-common-global-base = 全局

queues-common-inherit = 已继承，请查看实际生效的设置预览

queues-common-policy-intent = 单项任务方案：{ $mode } / { $streams } 个数据流 / { $rate }

queues-common-consequences = 优先级和活动任务数控制任务接纳，方案中的限速按任务生效。此队列中的 HTTP 下载共享队列上限，包括正在传输的任务；更改上限不会修改它们的方案。

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = 请检查参数并重试。

queues-cli-invalid-directory = 目录无效。

queues-cli-unavailable = 队列不可用。

queues-cli-effective = 新接纳任务的生效策略：{ $mode } / { $streams } 个数据流 / { $rate }

queues-cli-removed = 已移除队列 { $id }，任务和文件均已保留

queues-cli-help-about = 此配置文件的任务队列。所有客户端都通过同一守护进程访问。

queues-cli-help-list = 列出队列及已观测的计数。

queues-cli-help-inspect = 查看配置值和生效值，不作修改。

queues-cli-help-create = 创建队列的请求可重复提交，不会启动任务。

queues-cli-help-edit = 编辑配置时明确指定修订版本。

queues-cli-help-remove = 移除没有任务或待处理条目的队列，保留文件。

queues-cli-help-assign = 更改已停止任务的队列或优先级，保留其目标路径。

queues-cli-help-id = 指定任务或队列的标准格式 UUID。

queues-cli-help-name = 队列名称，长度为 1 至 128 个 UTF-8 字节。

queues-cli-help-revision = 已读取的队列或任务修订版本。即使发生冲突，草稿也会保留。

queues-cli-help-queue-revision = 已查看的目标队列修订版本。

queues-cli-help-priority = 接纳优先级可选 low、normal 或 high，此项不负责分配带宽。

queues-cli-help-active = 同时活动任务数上限为 1 至 64，已占用名额的任务不会被中断。

queues-cli-help-directory = 新接纳条目的文件夹，已接纳的文件不会被移动。

queues-cli-help-profile = 用作基准的传输配置文件 UUID。

queues-cli-help-key = 此次创建请求的 UUID，重复提交时请保持原参数。

queues-cli-help-no-directory = 明确指定无目录，不继承。

queues-cli-help-inherit-directory = 恢复继承基准目录。

queues-cli-help-global = 解除配置文件绑定并使用全局基准。

queues-cli-help-inherit-policy = 继承策略字段。分配时重新应用策略，目标路径保持不变。

queues-cli-help-mode = 模式值为 auto、sequential 或 manual，发送时使用这些原始值。

queues-cli-help-streams = 每项任务的数据流上限为 1 至 64，自动模式将实测有效的并发数。

queues-cli-help-rate = 每项任务的字节/秒。0 表示不设置任务自身的限制，上层限制仍然有效。

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = 队列和优先级已应用于任务，目标路径已保留。

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = 已查看当前状态，原请求仍未确认。再次应用前，请先检查队列和优先级。

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = 已重新连接，当前选择已保留。再次应用前请查看任务当前状态，原请求仍未确认。

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = 已重新连接，草稿已保留。请检查队列并再次保存以核对结果。

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = 已查看此 UUID 的修订版本。所选队列和优先级已保留，请检查后再应用。

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = 读取后任务已更改或仍在运行。选择已保留，请等待状态稳定并刷新此 UUID 后再应用。

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = 此 UUID 已移除。选择已保留，目前没有可应用该选择的任务。

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = 读取已结束，未获得确认响应。请再次刷新此 UUID，队列和优先级已保留，未应用更改。

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = 预览中没有目录。请选择自定义目标或配置可继承的目录。

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = 预览与当前选择不符，请重新请求。草稿已保留。

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = 队列已保存。现有任务保留其目标路径和已生效的策略。

queues-gui-queue-removed-no-files-were-deleted = 队列已移除，文件均已保留。

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = 名称须为 1 至 128 字节，目录须为最多 4096 字节的绝对路径，活动任务数上限为 1 至 64。自定义策略可选 1 至 64 个数据流，速率须为每秒整数字节数。

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = 队列已不可用，字段已保留，未应用更改。

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = 修订版本和基准已刷新。修改的名称、优先级、上限、方案和覆盖值均已保留，保存后将应用到当前修订版本。

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = 正在读取此 UUID 的修订版本，队列和优先级会保留。

queues-gui-edit-queue-and-inheritance = 编辑队列及继承设置

queues-gui-name = 名称

queues-gui-active-job-ceiling-1-64 = 活动任务上限（1–64）

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = 优先级和上限影响后续接纳，不会抢占活动任务。目录和策略仅应用于新接纳的任务，或在明确重新应用时生效。

queues-gui-reusable-transfer-profile = 可复用的传输配置

queues-gui-no-recipe-global-base = 未选用方案，使用全局默认值

queues-gui-save-queue = 保存队列

queues-gui-back = 返回

queues-gui-refresh-revision-and-base-keep-fields = 刷新修订版本与基准值，保留字段

queues-gui-admission-priority = 调度优先级

queues-gui-queues = 队列

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = 这些队列是守护进程当前配置文件中的分组，全局上限仍然有效。收集的条目保留已应用的选项，之后修改队列不会追溯更改。

queues-gui-waiting-for-daemon-confirmation-draft-kept = 正在等待守护进程确认，草稿已保留。

queues-gui-remove-queue = 移除队列

queues-gui-confirm-removal = 确认移除

queues-gui-queue-changed-review-it-again-before-removal = 队列已更改，请在移除前重新检查。

queues-gui-new-queue = 新建队列

queues-gui-back-to-links = 返回链接

queues-gui-back-to-downloads = 返回下载

queues-gui-transfer-profiles = 传输配置…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = 无单独上限，仍受汇总上限约束

queues-gui-no-default-directory = 无默认目录

queues-gui-edit-queue = 编辑队列

queues-gui-apply-to-job = 应用到任务

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = 任务修订版本已更改或未获确认。请先刷新此 UUID 再应用，当前选择已保留。

queues-gui-refresh-job-revision-keep-selection = 刷新任务修订版本并保留选择

queues-gui-replace-directories-of-all-pending-entries = 替换所有待处理条目的目标文件夹

queues-gui-keep-every-pending-destination = 保留每个待处理条目的目标

queues-gui-destination-inherit-queue-directory = 目标：继承队列目录

queues-gui-destination-custom-path = 目标：自定义路径

queues-gui-review-selection-in-links = 在链接中审核所选条目

queues-gui-use-when-adding = 添加时使用

queues-gui-general-with-explicit-options = 常规队列，使用明确指定的选项

queues-gui-row = { $name } · 活动 { $active } · 等待 { $waiting } · 暂缓 { $held }

queues-gui-details = { $name } r{ $revision } · 活动任务上限：{ $active } · 队列优先级：{ $priority }

queues-gui-effective-policy = { $origin } · { $mode } · 最多 { $streams } 个数据流

queues-gui-rate = 方案对每项任务的实际限速：{ $rate }

queues-gui-directory-value = 文件夹：{ $directory }

queues-gui-remove-confirmation = 移除队列“{ $name }” r{ $revision }。仅当没有任务引用此队列时可移除，文件将保留。

queues-gui-assignment-scope = 应用到任务“{ $name }”。下次传输时会使用新队列的共享限速，策略、各值来源和目标路径保持不变。

queues-gui-observation-unavailable = 尚未读取到当前队列状态。本地修改已保留，请等待守护进程返回有效状态后再应用。

queues-gui-observation-last-known = 正在显示最近一次获取的队列和方案。本地修改已保留，请等待守护进程返回当前状态后再应用。

queues-tui-input-too-long-or-contains-controls = 输入过长或包含控制字符

queues-tui-revision-refreshed-visible-fields-are-kept-save = 修订版本已刷新，修改的字段已保留。请检查并保存以应用。

queues-tui-check-name-low-normal-high-priority-jobs1 = 请检查名称、优先级（low/normal/high）、活动任务数（1 至 64）、目录和方案（inherit/custom），并确保模式、数据流数及速率有效。

queues-tui-n-new-e-edit-v-sources-p = n 新建　e 编辑　v 来源　p 配置文件
    x 移除　Ctrl+D 全局默认值　d 下载

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab 字段/保存/修订版本　Enter 应用
    Esc 返回　Ctrl+U 清空

queues-tui-x-confirm-removal-esc-enter-back = x 确认移除 · Esc/Enter 返回

queues-tui-up-down-scroll-esc-back = ↑/↓ 滚动 · Esc 返回

queues-tui-daemon-supplied-no-field-sources-refresh = 守护进程未返回各字段的来源，请刷新。

queues-tui-admission-priority-not-bandwidth = 调度优先级决定接收顺序，不决定带宽。

queues-tui-waiting = 等待中

queues-tui-waiting-for-daemon-queues = 正在等待守护进程的队列…

queues-tui-remove-configuration-only-reassign-jobs-first-if = 仅移除配置。若仍有归属此队列的任务，请先重新分配。“常规”队列将保留。

queues-tui-profile-unavailable = 配置不可用

queues-tui-selected-profile = 选定的配置

queues-tui-arrows-cycle-none-uses-global-defaults = 用方向键切换，none 表示使用全局默认值。

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = 优先级和上限影响后续接纳。
    目录和策略适用于新接纳的任务。
    活动任务继续运行。inherit 表示继承方案。

queues-tui-waiting-for-confirmation = 正在等待确认…

queues-tui-queue = 队列

queues-tui-unavailable = 不可用

queues-tui-priority = 优先级

queues-tui-policy = 策略

queues-tui-inherit-queue-values = 继承队列设置

queues-tui-use-form-policy = 使用表单中的策略

queues-tui-keep-applied-policy = 保留已应用的策略

queues-tui-directories = 目录

queues-tui-replace-all-pending-directories = 替换所有待处理条目的目录

queues-tui-keep-every-pending-destination = 保留每个待处理条目的目标

queues-tui-destination = 保存位置

queues-tui-field-name-in-inherited-directory = 字段值为继承目录中的文件名

queues-tui-explicit-form-path = 表单中指定的路径

queues-tui-destination-and-file-are-preserved = 目标和文件均会保留

queues-tui-accept-preview = [ 接受预览 ]

queues-tui-apply = [ 应用 ]

queues-tui-preview = [ 预览 ]

queues-tui-refresh-revisions-keep-options = [ 刷新修订版本并保留选项 ]

queues-tui-explicit-general-no-inheritance = [ 明确选择常规队列，不继承 ]

queues-tui-pending-options-confirm-afterward = 选项尚待应用，之后需要确认。

queues-tui-local-capture-choosing-queue-does-not-create = 在本地收集链接，选择队列不会创建批次。

queues-tui-new-download-choosing-queue-does-not-add = 新建下载时，选择队列不会直接添加任务。

queues-tui-preview-to-see-resolved-values-and-sources = 请预览以查看生效值及其来源。

queues-tui-custom = 自定义

queues-tui-every-pending-destination-is-kept = 所有待处理条目的目标均会保留

queues-tui-no-inheritable-directory = 无可继承的目录

queues-tui-enter-accept-v-sources-per-field = Enter 接受 · v 查看各字段来源

queues-tui-esc-then-o-preview-apply-reset = 先按 Esc，再按 O，预览应用或重置的效果

queues-tui-arrows-space-changes-tab-selects-action = 方向键或空格键更改选项 · Tab 选择操作

queues-tui-confirmed = 回执已确认。

queues-tui-observation-required = 当前没有有效的读取结果。请保留草稿，等待守护进程返回列表后再刷新修订版本。

queues-tui-catalog-current = 守护进程当前提供的列表。

queues-tui-catalog-last-known = 显示最近一次获取的列表，修订版本尚未刷新。

queues-tui-catalog-unavailable = 列表不可用，请等待守护进程。

queues-tui-list-row = { $name }　{ $active }/{ $limit }　{ $waiting } 个等待中

queues-tui-global = 全局

queues-tui-field-name = 名称

queues-tui-field-priority = 优先级：low/normal/high

queues-tui-field-active = 活动任务数 1..64

queues-tui-field-directory = 目录：inherit、none 或路径

queues-tui-field-policy = 策略：inherit/custom

queues-tui-field-mode = 模式：inherit/auto/sequential/manual

queues-tui-field-streams = 并发流：inherit 或 1..64

queues-tui-field-rate = 任务速率：inherit 或数值，0 表示无单独上限

queues-tui-field-profile = 配置：none/UUID（方向键选择）

queues-tui-save = [ 保存 ]

queues-tui-refresh-revision = [ 刷新修订版本并保留字段 ]

queues-tui-refresh-timeout = 读取记录超时。请保留选择并再次刷新此 UUID。

queues-tui-record-retired = 记录已移除。请保留所选修改并在文件库查看回执。目前无法重新分配。

queues-tui-refresh-mismatch = 读取结果与先前记录的 UUID 或修订版本不符。请保留当前选择并再次刷新。

queues-tui-original-unproven = 已查看当前状态，原请求是否被接纳仍无法确认。请先检查再重新应用。

queues-tui-preview-mismatch = 预览标识与请求不符，请刷新并重新预览。

queues-tui-technical-error = 操作未能完成。请保留修改并检查状态后再重试。技术详情（可能已缩短）：{ $detail }

queues-tui-diagnostic-title = 操作诊断，已保留草稿

queues-tui-diagnostic-help = ↑/↓ 滚动　v/Esc/Enter 返回并放弃应用

queues-tui-diagnostic-open = v 查看完整诊断并保留编辑

queues-common-aggregate = 队列共享速率：{ $rate }

queues-common-no-queue-cap = 无队列上限

queues-common-rate-entry-error = 队列限速须为 0 至 1099511627776 的整数，单位为字节/秒。填 0 可清除共享限速。

queues-common-invalid-rate = 队列共享限速无效，请输入 1 至 1099511627776 字节/秒，或清除限制。（{ $code }）

queues-common-rate-field = 队列速率上限（B/s，0 表示无限制）

queues-common-rate-scope = 此队列中所有活动的 HTTP 下载共享此上限，其他限制仍然有效。

queues-cli-help-aggregate-rate = 此队列共享的 HTTP 有效载荷速率上限（字节/秒），填 0 可清除。适用于当前和后续传输。
