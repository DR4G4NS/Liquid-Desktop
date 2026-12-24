## Schedule. Missing translations use the English catalog.

schedule-enabled = 已启用

schedule-disabled = 已停用

schedule-not-set = 未配置

schedule-yes = 是

schedule-no = 否

schedule-day-mon = 星期一

schedule-day-tue = 星期二

schedule-day-wed = 星期三

schedule-day-thu = 星期四

schedule-day-fri = 星期五

schedule-day-sat = 星期六

schedule-day-sun = 星期日

schedule-result-idle = 没有待处理操作

schedule-result-saved = 已保存，尚未启用

schedule-result-disabled = 已停用

schedule-result-removed = 已移除

schedule-result-paused = 自动暂停已完成

schedule-result-continued = 自动恢复已完成

schedule-result-skipped-manual = 已保留手动暂停状态

schedule-result-waiting-barrier = 等待待处理的写入完成

schedule-result-deferred-quota = 等待配额可用后继续

schedule-result-manual-override = 手动控制持续至下一个计划切换点

schedule-result-clock-behind = 当前时钟早于上次确认的计划切换时间

schedule-result-needs-review = 接纳新下载前需要检查

schedule-month-jan = 1月

schedule-month-feb = 2月

schedule-month-mar = 3月

schedule-month-apr = 4月

schedule-month-may = 5月

schedule-month-jun = 6月

schedule-month-jul = 7月

schedule-month-aug = 8月

schedule-month-sep = 9月

schedule-month-oct = 10月

schedule-month-nov = 11月

schedule-month-dec = 12月

schedule-date = { $year }年{ $month }{ $day }日 { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local }（{ $offset }，UTC { $utc }）

schedule-date-unavailable = 日期不可用

schedule-problem-conflict = 其他客户端更改了计划。请刷新状态，并明确采用新的修订版本后再提交。代码：{ $code }。

schedule-problem-stale = 预览已过期。请刷新并检查预期效果后再启用。代码：{ $code }。

schedule-problem-indeterminate = 无法确认结果。请保留请求标识并查看状态，避免在结果不明时重复操作。代码：{ $code }。

schedule-problem-owner-limit = 此次暂停涉及的任务数超过可控制的上限。请减少活动任务后重新检查。代码：{ $code }。

schedule-problem-not-configured = 尚未保存计划。请先保存一个禁用的时间段，检查预览后再启用。代码：{ $code }。

schedule-problem-quota = 此操作的元数据配额不足。请检查“资源”或移除不再需要的记录，然后刷新状态。代码：{ $code }。

schedule-problem-origin = 该标识属于自动控制操作。新的手动操作请使用新的标识。代码：{ $code }。

schedule-problem-input = 计划输入无效。请保留草稿，检查星期、不同的起止时间和 IANA 时区。代码：{ $code }。

schedule-problem-calendar = 无法在支持的日历范围内计算时间段。请检查日期和时区，再重新请求预览。代码：{ $code }。

schedule-problem-invalid-view = 收到的状态无效，已保留最近一次有效状态。请先刷新再操作。代码：{ $code }。

schedule-problem-zone = 守护进程使用的固定版本时区数据库不含此 IANA 时区。请核对名称后重新请求预览。代码：{ $code }。

schedule-problem-technical = 此技术错误暂无专门的译文（{ $code }）。请先查看操作诊断并刷新其状态，再决定是否重试。

schedule-gui-activation-requirements = 请先以禁用状态保存计划。启用时须使用相同的设置、有效预览以及已读取的计划和配置文件修订版本。

schedule-gui-back = 返回计划

schedule-gui-disable = 停用计划

schedule-gui-disabled-description = 计划已保存，当前为停用状态。

schedule-gui-discard-tracking = 放弃本地跟踪

schedule-gui-draft-only = 尚未保存计划。这些字段是本地草稿。

schedule-gui-edge-close = 关闭时段

schedule-gui-edge-open = 开启时段

schedule-gui-editor-policy = 当前配置文件每周一个时间段。本地时间不存在时跳过整个时间段；时间重复时取较早时刻；从挂起恢复后仅按最近的一次切换协调状态。

schedule-gui-enable = 启用计划

schedule-gui-enabled-description = 守护进程已启用该计划。

schedule-gui-end-label = 结束 · HH:MM

schedule-gui-field-days-error = 请至少选择一个开始日。

schedule-gui-field-end-error = 请用 HH:MM 输入结束时间。与开始时间不能相同，早于开始时间则表示次日。

schedule-gui-field-start-error = 开始时间采用 HH:MM，范围为 00:00 至 23:59。

schedule-gui-field-zone-error = 请输入最多 64 字节的 ASCII 格式 IANA 时区名称，如 America/Mexico_City。

schedule-gui-last-known = 这里显示的是最近一次获取的状态。操作前请向守护进程刷新状态。

schedule-gui-notice-confirmed = 操作回执已确认。请查看计划执行结果，暂停操作可能仍在等待写入完成。

schedule-gui-notice-discarded = 已放弃本地跟踪，守护进程的操作未被取消或重复执行。

schedule-gui-notice-refreshed = 状态和修订版本已刷新，草稿已保留。

schedule-gui-operation-scope = 保存后计划将停用。停用或移除计划不会恢复当前配置文件中的传输，暂缓和单独暂停的任务保持原状。关闭客户端后守护进程会继续运行，但不会唤醒计算机，停止后也不会执行计划。

schedule-gui-overnight = 在所选开始日的次日结束。

schedule-gui-owns-pause = 此计划发起了当前暂停，只能恢复本批暂停任务中可恢复的任务。

schedule-gui-preview-action = 仅预览，尚未生效

schedule-gui-preview-closed-effect = 若现在启用计划，将阻止新任务启动。如果配置文件原先允许启动，还会请求暂停传输。手动暂停将保留，仍须等待写入和发布完成。

schedule-gui-preview-expired = 预览已过期或状态有变。请刷新预览后再启用。

schedule-gui-preview-open-effect = 现在启用计划时，只能恢复由此计划发起的暂停，手动暂停的任务将保持暂停。

schedule-gui-preview-pending = 守护进程返回日历后会显示预览，查看预览不会启用计划。

schedule-gui-preview-title = 计划预览

schedule-gui-refresh-preview = 刷新预览

schedule-gui-refresh-state = 刷新状态和修订版本 · F5

schedule-gui-remove = 移除计划

schedule-gui-save = 保存为停用

schedule-gui-stale-revision = 其他客户端更改了此计划。请刷新修订版本，修改的字段会保留。

schedule-gui-start-days = 开始日期

schedule-gui-start-label = 开始 · HH:MM

schedule-gui-title = 配置的每周计划

schedule-gui-unknown-help = 查看同一请求的回执。放弃跟踪不会取消或重复执行守护进程中的操作。

schedule-gui-unobserved = 尚未读取计划。

schedule-gui-waiting-response = 正在等待响应，草稿已保留。

schedule-gui-zone-label = IANA 时区 · 手动指定

schedule-gui-field-aria = { $label }，例如 { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = 技术详情（可能已缩短）：{ $details }

schedule-gui-manual-until = 手动控制截至 { $until }

schedule-gui-last-transition = 最近一次记录的状态切换：{ $time }

schedule-gui-preview-meta = IANA { $version } · 显示 UTC 和偏移量 · 计算时间 { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }：已选择

schedule-gui-day-unselected = { $day }：未选择

schedule-gui-omitted = { $count ->
        [0] 在预览范围内，没有因本地时间不存在而跳过的时间段。
        [one] 在预览范围内，因本地时间不存在跳过了一个时间段。
       *[other] 在预览范围内，因本地时间不存在跳过了 { $count } 个时间段。
    }

schedule-gui-phase-awaiting-ack = 等待回执

schedule-gui-phase-awaiting-barrier = 等待持久写入完成

schedule-gui-phase-settled = 已确认的状态

schedule-gui-phase-rejected = 请求已被拒绝

schedule-gui-phase-indeterminate = 结果尚未确认，请查看当前状态

schedule-gui-phase-reconciled = 已查看状态，但无法据此确认原请求是否被接纳

schedule-gui-error-preview-changed = 计划或配置文件已更改。请刷新状态和预览，草稿已保留。

schedule-gui-error-read-timed-out = 查询等待时间已结束。请手动刷新，草稿已保留。

schedule-tui-refreshed-conflict = 修改已保留。发起新请求前请比对修订版本，选择“使用当前修订版本”并重新预览。

schedule-tui-refreshed = 状态已刷新，本地编辑已保留。

schedule-tui-read-expired = 读取超时。按 F5 重新读取，草稿和待确认的请求已保留。

schedule-tui-preview-unconfirmed = 预览尚未确认，请保留修改并重新请求预览。

schedule-tui-preview-mismatch = 修改内容已变更，或响应与此次请求不符。请重新请求预览。

schedule-tui-conflict-guidance = F5 会保留修改。请比对后选择“使用当前修订版本”，再重新保存。

schedule-tui-receipt-confirmed = 回执已确认。保存、停用或移除计划时，当前配置文件中的任务将保持暂停。

schedule-tui-preview-blocked = 请刷新并核对待确认的操作，再请求新预览。

schedule-tui-complete-editor = 请先保存一个禁用的时间段，或先完成编辑。

schedule-tui-profile-observation-required = 请先获取有效的配置文件控制状态。

schedule-tui-requesting-preview = 正在向守护进程请求预览，不会保存或启用计划。

schedule-tui-mutation-blocked = 请刷新或查看待确认的回执，此请求不会重复发送。

schedule-tui-enable-stale = 只能启用已保存且预览有效的时间段，配置文件修订版本也必须未更改。请重新预览。

schedule-tui-paste-invalid = 请粘贴一行文字，长度须在字段限制内。

schedule-tui-discard-prefix = 已放弃的本地待提交操作：

schedule-tui-discard-effect = 守护进程的操作未被重复执行或取消。

schedule-tui-rebased = 基准版本已更新，字段内容已保留。请检查后再保存。

schedule-tui-field-limit = 此字段已达到长度上限，输入内容未被截断。

schedule-tui-action-edit = 编辑每周时段

schedule-tui-action-preview-saved = 预览已保存的时段

schedule-tui-action-disable = 停用，保持当前暂停状态

schedule-tui-action-review-enable = 审核启用操作

schedule-tui-action-remove = 移除配置

schedule-tui-action-refresh = 刷新状态和回执

schedule-tui-action-back = 返回

schedule-tui-action-create = 创建或继续编辑本地草稿

schedule-tui-action-enable = 启用当前时段

schedule-tui-action-preview-back = 返回并保留编辑

schedule-tui-action-preview-refresh = 刷新预览

schedule-tui-action-remove-confirm = 移除并保留配置当前状态

schedule-tui-action-remove-keep = 保留配置

schedule-tui-action-discard-tracking = 放弃本地待提交操作

schedule-tui-request-preview = 请先请求预览。

schedule-tui-remove-explanation = 移除计划不会恢复接纳新任务，也不会更改任务或文件。

schedule-tui-unavailable = 尚无计划状态，按 F5 读取。

schedule-tui-stale = 当前显示上次观测值，请先刷新再修改。

schedule-tui-reading = 正在读取状态和回执…

schedule-tui-preview-computing = 守护进程正在计算预览…

schedule-tui-cannot-enable = 无法启用，请保存此时间段或刷新预览和比较交换状态。

schedule-tui-help-days = ←/→ 切换星期　空格 选取/取消　Tab 字段
    Esc 保留　F5 状态

schedule-tui-help-edit = Tab 字段/操作　Enter 选择
    Esc 保留　F5 状态　Ctrl+U 清空

schedule-tui-help-actions = Tab 选择操作　Enter 选择　Esc 返回
    F5 状态　PageUp/PageDown 查看信息

schedule-tui-editing = 编辑中

schedule-tui-current = 当前

schedule-tui-policies = 保存后计划处于禁用状态，任务保持暂停。时间跳过时略过该段，时间重复时取较早时刻，错过执行时按最新状态处理。

schedule-cli-overnight = 次日结束

schedule-cli-empty = 为此配置创建一个每周时段。

schedule-cli-admission-blocked = 计划正在阻止接纳新任务。请检查该时间段或禁用计划，手动控制可能仍允许接纳。

schedule-cli-preview-readonly = 仅预览，不启用或保存。

schedule-cli-preview-current-open = 按当前设置，仅可恢复此计划自身暂停的任务。

schedule-cli-preview-current-close = 按当前设置，将请求暂停此配置文件中的任务，并等待相关操作完成。

schedule-cli-preview-policies = 本地时间跳过：跳过时间段　时间重复：取较早时刻　错过执行：按最新状态协调

schedule-cli-unknown-guidance = 重试前请运行 schedule get 查看状态，并原样使用之前的 nonce、修订版本和参数。

schedule-tui-day-mon = 周一

schedule-tui-day-tue = 周二

schedule-tui-day-wed = 周三

schedule-tui-day-thu = 周四

schedule-tui-day-fri = 周五

schedule-tui-day-sat = 周六

schedule-tui-day-sun = 周日

schedule-tui-days-required = 至少选择一天

schedule-tui-distinct-times = 开始与结束时间必须不同

schedule-tui-read-first = 按 F5 读取计划

schedule-tui-technical-error = 技术详情（可能已缩短）：{ $detail }

schedule-tui-discarded = 已放弃本地请求 { $request }。守护进程中的操作未被重复执行或取消。

schedule-tui-edit-revisions = 正在编辑 r{ $revision } | 当前 r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = 日期

schedule-tui-field-start = 开始

schedule-tui-field-end = 结束

schedule-tui-field-zone = IANA 时区

schedule-tui-field-preview = 预览

schedule-tui-field-save = 保存为停用

schedule-tui-field-use-revision = 使用当前修订版本

schedule-tui-field-discard-edit = 放弃编辑并加载已保存的设置

schedule-tui-field-back = 返回并保留编辑

schedule-tui-phase-awaiting-ack = 正在等待回执

schedule-tui-phase-awaiting-barrier = 正在等待写入屏障

schedule-tui-phase-indeterminate = 结果尚未确认

schedule-tui-phase-settled = 已确认

schedule-tui-phase-rejected = 已拒绝

schedule-tui-phase-reconciled = 已查看状态

schedule-cli-state-header = 计划 r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = 上次结果：{ $result }

schedule-cli-state-override = 手动控制截至：{ $time }

schedule-cli-state-transition = 上次状态切换：{ $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = 回执：{ $request } / { $digest }

schedule-cli-preview-computed = 计算时间：{ $time } | tzdb { $version }

schedule-cli-preview-open = 允许 | { $time }

schedule-cli-preview-close = 暂停 | { $time }

schedule-cli-preview-omitted = 跳过的时间段：{ $count }

schedule-cli-preview-stamp = 预览标记：{ $stamp }

schedule-cli-error-days = 请使用以逗号分隔的星期缩写 mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = 星期重复

schedule-cli-error-empty-days = 至少选择一天

schedule-cli-error-stamp = 校验值须为 64 位小写十六进制 SHA-256 值

schedule-cli-transport-error = 未获得计划守护进程的确认。技术详情：{ $detail }

schedule-cli-unknown-detail = 结果尚未确认：{ $detail }

schedule-cli-unknown-intent = 请保留此请求：{ $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = 当前配置文件的每周计划，支持预览，需手动启用。

schedule-cli-help-policies = 保存后计划将停用。停用或移除计划时，当前配置文件中的传输将保持暂停。Gap=SkipWindow、Fold=Earlier、Misfire=ReconcileLatest。

schedule-cli-help-get = 查看配置、手动干预和最近一次操作结果，不会触发计划操作。

schedule-cli-help-preview = 最多预览四次状态切换，不会保存或启用计划。

schedule-cli-help-save = 始终以禁用状态保存，并保持此配置文件的暂停状态。

schedule-cli-help-enable = 使用守护进程的预览和配置文件的比较交换检查来启用计划。不会启动暂缓的任务，也不会重试失败的任务。

schedule-cli-help-disable = 停用今后的计划操作，配置文件中的暂停状态将保留。

schedule-cli-help-remove = 移除配置，保留任务、文件及当前暂停状态。

schedule-cli-help-days = 开始日期可用 mon,tue,wed,thu,fri,sat,sun 表示，最低位（第 0 位）代表周一。

schedule-cli-help-start = 开始时间使用本地时间和 24 小时制 HH:MM 格式。

schedule-cli-help-end = 结束时间须为 HH:MM 且与开始时间不同。早于开始时间则表示次日。

schedule-cli-help-zone = 请输入准确的 IANA 时区标识，如 America/Mexico_City。守护进程将验证时区规则。

schedule-cli-help-request = 请求的 UUID。核对结果时请沿用原始修订版本和参数。

schedule-cli-help-revision = 已读取的计划修订版本。省略时将读取一次。

schedule-cli-help-profile-revision = 与原始预览标记绑定的配置文件控制修订版本。

schedule-cli-help-preview-stamp = 请提供准确的预览标记。省略这些选项时，将读取状态并请求新的预览。

schedule-cli-help-limit = 状态转换次数，范围为 1 到 4。

schedule-cli-help-json = 以带版本号的 JSON 格式输出，标准输出不含进度信息。

schedule-cli-help-no-color = 禁用颜色，也遵循 NO_COLOR 设置。

schedule-cli-help-lang = 界面消息的语言。

schedule-cli-help-profile = 共享守护进程的本地配置。

pc-phase-running = 允许接收新任务

pc-phase-pausing = 正在暂停，等待写入屏障

pc-phase-paused = 配置已暂停

pc-action-pause = 暂停此配置

pc-action-continue = 恢复此配置的传输

pc-conflict = 配置文件已更改。请刷新状态后再发送其他请求。代码：{ $code }。

pc-barriers = 请等待待处理写入完成，再刷新配置文件。代码：{ $code }。

pc-indeterminate = 再次操作前请查看同一请求的回执。代码：{ $code }。

pc-invalid = 配置文件状态无效。请刷新最近一次读取的状态。代码：{ $code }。
