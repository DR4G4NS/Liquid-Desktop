## Library. Missing translations use the English catalog.

library-common-cursor-stale = 文件库已发生变化。请保留搜索条件并返回首页。（{ $code }）

library-common-invalid-query = 请检查查询条件。搜索内容最多 256 字节，每页 1 至 32 条记录。（{ $code }）

library-common-conflict = 记录已更改，请先查看其当前修订版本再确认其他操作。（{ $code }）

library-common-retired = 记录已移除，接纳信息和文件会保留。（{ $code }）

library-common-not-found = 此记录不存在，请刷新文件库并选择其他 UUID。（{ $code }）

library-common-not-retirable = 此任务仍可执行或恢复。只能移除已完成或已取消且无工作线程的记录。（{ $code }）

library-common-not-in-library = 此记录不符合文件库当前的筛选条件，请查看其当前状态。（{ $code }）

library-common-invalid-path = 不支持此本地位置。请检查其绝对路径和类型。（{ $code }）

library-common-missing = 文件或目录已不可用。请将其还原到原位置或查看目标。（{ $code }）

library-common-access-denied = 无法访问此位置，请检查权限后再请求其他操作。（{ $code }）

library-common-artifact-unavailable = 无法检查该位置。请检查文件及其所在目录。（{ $code }）

library-common-artifact-changed = 当前对象已发生变化，请先查看再打开。其内容未经校验。（{ $code }）

library-common-not-published = 没有身份信息足以核对的已发布文件。打开文件夹是另一项操作。（{ $code }）

library-common-local-busy = 有一项本地操作正在等待结果，请勿重复执行。（{ $code }）

library-common-local-unavailable = 本地执行程序不可用。待确认的打开请求可能已发送，请勿自动重试。（{ $code }）

library-common-local-unsupported = 此平台尚未验证系统打开功能。请使用“探测”或详情中显示的位置。（{ $code }）

library-common-local-rejected = 系统未接纳此操作。请检查目标位置后再请求。（{ $code }）

library-common-local-service-unavailable = 执行此操作所需的桌面服务不可用。请检查会话中的桌面门户或文件管理器。（{ $code }）

library-common-local-cancelled = 桌面门户已取消请求。如仍要打开该文件或目录，请重新请求。（{ $code }）

library-common-local-outcome-unknown = 桌面确认响应已丢失。请先检查应用是否已经打开，再决定是否重新请求。Liquid 不会自动重试。（{ $code }）

library-common-public-diagnostic = { $guidance }
    公开消息：{ $message }
    公开操作：{ $action }
    { $notice }

library-common-completed = 已完成

library-common-history = 历史记录

library-common-date-not-recorded = 未记录日期

library-common-date-unavailable = 日期超出支持范围

library-common-recorded-utc = { $date } UTC

library-common-open-file = 打开文件

library-common-reveal-file = 在文件夹中显示文件

library-common-open-directory = 打开目录

library-common-probe = 仅探测，不打开

library-common-dispatch = 提交给系统

library-common-validated = 已检查，未打开应用或校验文件内容。

library-common-submitted = 已提交给系统，尚未确认是否打开，未校验文件内容。

library-common-receipt = 记录 { $id } 已移除：r{ $previous } → r{ $revision }，序号 { $sequence }

library-common-receipt-scope = 此操作回执不含可执行的任务或文件位置。查看回执不会启动下载或打开应用。

library-common-local-result = 本地操作：{ $id } r{ $revision }，{ $action }，{ $mode }

library-cli-page = 文件库 r{ $revision }：第 { $first } 至 { $last } 条，共 { $total } 条

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = 较旧记录的游标：{ $cursor }

library-cli-newer = 较新记录的游标：{ $cursor }

library-cli-transport = 响应尚未确认。请在同一范围内刷新后再重试。技术诊断：{ $detail }

library-cli-local-pending = 未收到本地操作的确认结果，请求可能已经提交给系统。请勿自动重试。

library-cli-artifact-target = 读取到的位置：{ $id } r{ $revision }：{ $path }

library-cli-help-about = 查看文件库和历史记录，或明确请求本地操作。

library-cli-help-list = 列出已完成的文件，--history 也包括已取消、失败和中断的任务。

library-cli-help-inspect = 查看记录或其移除回执，不会打开文件。

library-cli-help-retire = 仅移除记录，保留文件及其接纳标识。

library-cli-help-open = 请求打开已发布的文件，--probe 仅执行检查。

library-cli-help-locate = 请求在文件管理器中显示已发布的文件，--probe 仅执行检查。

library-cli-help-open-directory = 请求打开目标文件夹，此操作独立于打开文件。

library-cli-help-id = 记录的完整 UUID。

library-cli-help-revision = 明确指定已读取的修订版本，系统不会自动替换。

library-cli-help-history = 包括已取消、失败和中断的记录。

library-cli-help-search = 名称或完整 UUID。已移除记录的 UUID 仅返回其技术回执。

library-cli-help-limit = 每页显示 1 至 32 条。

library-cli-help-cursor = 文件库返回的 JSON older/newer 分页游标；搜索、筛选和每页大小保持不变。

library-cli-help-probe = 仅检查文件，不会打开应用或校验文件内容。

library-gui-finish-pending = 请先完成待处理的操作，或在当前确认步骤选择保留记录，再查看其他回执。

library-gui-reconnected = 已重新连接。请先刷新文件库再继续操作，搜索、确认内容和位置已保留。

library-gui-retired = 记录已移除，最终文件和部分下载文件均已保留。请刷新结果以继续。

library-gui-unknown-size = 大小未知

library-gui-record = 资料库记录

library-gui-back-results = 返回结果

library-gui-receipt-limit = 此回执保留操作标识，不含可执行任务或文件位置。查看回执不会启动另一项下载。

library-gui-select-record = 请选择一条记录。

library-gui-unknown = 未知

library-gui-integrity-history = 已记录的发布和完整性状态反映当时的情况。检查当前文件时将核对身份和大小，不会重新计算或校验其内容。

library-gui-open-file = 打开文件

library-gui-reveal-file = 在文件夹中显示文件

library-gui-probe-file = 检查标识和大小

library-gui-open-directory = 目标文件夹

library-gui-retire = 移除记录…

library-gui-confirm-retirement = 确认移除记录

library-gui-retirement-scope = 保留最终文件、部分下载文件、原批次请求、回执及已接纳的请求标识。WAL 或先前备份中的数据不会被安全擦除。

library-gui-retire-keep-files = 移除此记录并保留文件

library-gui-keep-record = 保留记录

library-gui-verification-none = 下载时未提供外部参考值，本地指纹无法证明真实性。

library-gui-verification-pending = 历史记录中与参考值的比对尚未完成。

library-gui-verification-matched = 发布时与提供的参考值一致。无法据此判断内容是否发生变化或证明其真实性。

library-gui-verification-mismatch = 文件与参考值不符，未作为已验证的完整文件发布。

library-gui-file-validated-directory = 已检查目标文件夹。未校验任何文件内容，也未向系统发送打开请求。

library-gui-file-validated = 已检查当前文件身份和大小。未校验文件内容，也未向系统发送打开请求。

library-gui-file-submitted = 系统已接纳请求，尚未确认应用是否打开或显示了文件，文件内容也未经校验。

library-gui-workspace = 资料库

library-gui-heading = 资料库与历史记录

library-gui-search-label = 按名称或 UUID 搜索，最多 256 字节

library-gui-refresh = 刷新

library-gui-search-help = 输入名称或完整 UUID，按 Enter 或选择“刷新”。已移除的 UUID 仅显示回执。每页最多 32 条记录，缺失的历史日期不会推断填充。

library-gui-query-draft = 修改后的搜索条件尚未应用到这些结果。

library-gui-catalog-stale = 这些是最近一次获取的结果，可能已有变化。请从首页刷新，收到有效响应前将保留搜索条件和位置。

library-gui-local-pending = 本地操作待确认，收到结果前不会再次发送打开请求。

library-gui-command-pending = 正在等待守护进程响应，查询和所选记录已保留。

library-gui-local-slow = 系统处理时间较长，操作仍在等待。切换页面不会取消或重复执行操作。

library-gui-results = 资料库结果

library-gui-empty = 当前结果中没有记录。请更改筛选条件或搜索内容并刷新。

library-gui-receipt-help = 技术回执不保留可执行的任务或文件位置。请更改搜索条件以查看其他记录。

library-gui-first = 第一页

library-gui-previous = 上一个

library-gui-next = 下一步

library-gui-file-scope = 本地响应与请求的操作不符。请检查结果，勿自动重复发送打开请求。

library-gui-page-scope = 文件库响应与查询和分页范围不符。请刷新首页，之前的结果会保留。

library-gui-retirement-scope-error = 回执与已确认的记录不符。请先查看该 UUID，再决定是否执行其他移除操作。

library-gui-artifact-scope = 返回的目标与所选记录不符。请先刷新文件库，再执行其他本地操作。

library-gui-unavailable = 尚未读取查询结果。请连接守护进程并选择“刷新”。

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = 移除记录“{ $name }” · { $id } r{ $revision }

library-gui-history-order = 历史记录顺序：{ $order } · { $date }

library-gui-value = { $value }

library-gui-destination = 目标：{ $path }

library-gui-recorded-size = 记录的大小：{ $size }

library-gui-hash-completion = 完成时的 SHA-256：{ $hash }

library-gui-hash-reference = SHA-256 参考值：{ $hash }

library-gui-receipt = 记录已移除 · { $id } · r{ $previous } → r{ $revision } · 回执 { $sequence }

library-tui-help-pending = 正在等待操作结果，不会重复操作
    Ctrl+C/q 退出客户端，系统操作仍会继续

library-tui-help-search = Enter 按名称或 UUID 搜索　Esc 保留文本
    输入时 h 和逗号按普通字符处理

library-tui-help-list = / 搜索　t 筛选　n 较旧　b 较新
    Enter 查看　o 打开　f 显示位置　d 文件夹　x 移除
    r 刷新首页　Esc 返回　, 设置

library-tui-help-receipt = / 按名称或 UUID 搜索　r 刷新　t 筛选
    ↑/↓ 滚动　Esc 返回　, 设置
    操作回执，只读

library-tui-help-inspect = ↑/↓ 滚动　o 打开　f 显示位置　d 文件夹
    x 移除　r 刷新　Esc 文件库　, 设置

library-tui-help-retire = x 确认移除记录
    Esc/Enter 保留记录　↑/↓ 滚动

library-tui-help-local = Tab 模式/提交/返回　空格 切换模式
    ↑/↓ 查看详情　Enter 选择　Esc 返回

library-tui-help-diagnostic = ↑/↓ 滚动　v/Esc/Enter 返回并放弃应用

library-tui-diagnostic-title = 资料库诊断，已保留上下文

library-tui-diagnostic-open = v 查看完整诊断并保留上下文

library-tui-search-label = 搜索名称或 UUID

library-tui-query = { $filter } | { $search }

library-tui-draft-search = 搜索草稿：{ $search }{ $cursor }

library-tui-page-range = r{ $revision } 第 { $first } 至 { $last } 条，共 { $total } 条记录{ $stale }

library-tui-refresh-required = （请先刷新）

library-tui-no-records = 没有匹配的记录。按 t 更改筛选条件。

library-tui-loading = 正在读取资料库记录…

library-tui-record-retired = 记录已移除

library-tui-receipt-revisions = 修订版本 r{ $previous } → r{ $revision }

library-tui-receipt-sequence = 回执序号：{ $sequence }

library-tui-receipt-identity = 此回执保留了已接纳操作的标识。

library-tui-receipt-no-location = 其中不含可执行的任务或文件位置。

library-tui-receipt-no-effects = 查看此项不会启动下载或打开应用。

library-tui-receipt-other-query = 搜索名称或完整 UUID 以查看其他记录。

library-tui-bytes = 已接收：{ $received } 字节 · 总计：{ $total } 字节

library-tui-unknown = 未知

library-tui-history-order = 历史序号 { $ordinal }，日期 { $date }

library-tui-historical-evidence = 发布记录和哈希值反映的是当时的情况。

library-tui-action-identity-check = 操作文件时才会核对文件是否存在及其当前身份。

library-tui-no-content-recheck = 打开或探测文件不会重新校验内容。

library-tui-local-hash = 本地 SHA-256：{ $hash }

library-tui-reference-hash = SHA-256 参考值：{ $hash }

library-tui-unavailable = 不可用

library-tui-not-supplied = 未提供

library-tui-verification = 历史验证结果：{ $verification }

library-tui-retire-title = 移除这条资料库记录？

library-tui-retire-file-kept = 下载的文件将保留。

library-tui-retire-keys-kept = 已接纳的批次条目和请求标识会保留。

library-tui-retire-no-erasure = 此操作并非安全擦除。先前的备份或 WAL 可能仍保留历史记录。

library-tui-retire-confirm = [ x 移除此记录 ]

library-tui-retire-back = 按 Esc/Enter 保留记录。

library-tui-local-identity = 操作文件前将核对其记录在案的身份。

library-tui-local-unverified = 当前内容尚未验证。

library-tui-local-mode = 模式：{ $mode }

library-tui-probe-submit = [ 仅探测，不打开应用 ]

library-tui-dispatch-submit = [ 提交给系统 ]

library-tui-local-back = [ 返回并保留记录 ]

library-tui-probe-result = 已检查，未打开应用。文件当前的内容尚未校验。

library-tui-dispatch-result = 已提交给系统，尚未确认是否打开，也未校验文件当前的内容。

library-tui-local-delayed = 本地操作延迟，请求可能已经发送。请等待，避免重复执行。

library-tui-retired-notice = 记录 { $id } r{ $revision } 已移除，文件已保留。请刷新首页。

library-tui-page-mismatch = 返回的文件库页面与查询不符，请刷新首页

library-tui-retirement-mismatch = 移除回执与所选记录不符，请保持当前选择并先核查再重试

library-tui-target-mismatch = 返回的文件位置属于其他记录，请刷新文件库记录

library-tui-local-mismatch = 本地执行结果与请求不符，继续操作前请先检查

library-tui-no-published-file = 没有已记录身份的已发布文件。打开目标文件夹是单独的操作（d）。

library-tui-search-limit = 搜索内容最多 256 字节，不能含控制字符

library-tui-cannot-retire = 只能移除已完成或已取消且无工作线程的记录。请先取消仍可恢复的任务。

library-tui-technical = 操作未能完成。重试前请保留当前范围并检查状态。技术详情（可能已缩短）：{ $detail }

library-cli-cursor-too-long = 游标超过 1024 字节。请使用文件库返回的 JSON 游标。

library-cli-cursor-invalid = 请使用文件库返回的 JSON 游标，并保持搜索、筛选和每页大小不变。

library-common-diagnostic-scroll = ↑/↓ 滚动　F5 查看同一 UUID　Esc 返回

library-gui-archive-empty = 已完成的下载会显示在这里。

library-gui-history-empty = 暂无下载记录。
