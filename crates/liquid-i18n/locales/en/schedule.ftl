## Liquid — schedule presentation; protocol identifiers stay canonical.
schedule-enabled = Enabled
schedule-disabled = Disabled
schedule-not-set = Not configured
schedule-yes = Yes
schedule-no = No
schedule-day-mon = Monday
schedule-day-tue = Tuesday
schedule-day-wed = Wednesday
schedule-day-thu = Thursday
schedule-day-fri = Friday
schedule-day-sat = Saturday
schedule-day-sun = Sunday
schedule-result-idle = No pending action
schedule-result-saved = Saved without enabling
schedule-result-disabled = Disabled
schedule-result-removed = Removed
schedule-result-paused = Automatic pause completed
schedule-result-continued = Automatic continuation completed
schedule-result-skipped-manual = Manual pause preserved
schedule-result-waiting-barrier = Waiting for pending writes
schedule-result-deferred-quota = Continuation waiting for quota
schedule-result-manual-override = Manual control until the next boundary
schedule-result-clock-behind = Clock behind the last confirmed boundary
schedule-result-needs-review = Review required before admitting new downloads
schedule-month-jan = January
schedule-month-feb = February
schedule-month-mar = March
schedule-month-apr = April
schedule-month-may = May
schedule-month-jun = June
schedule-month-jul = July
schedule-month-aug = August
schedule-month-sep = September
schedule-month-oct = October
schedule-month-nov = November
schedule-month-dec = December
schedule-date = { $month } { $day }, { $year }, { $clock }
schedule-date-utc = { $date } UTC
schedule-date-transition = { $local } ({ $offset }; UTC { $utc })
schedule-date-unavailable = Date unavailable
schedule-problem-conflict = Another client changed this schedule. Refresh the state and explicitly adopt its revision before submitting again. Code: { $code }.
schedule-problem-stale = This preview is no longer current. Refresh it and review its effect before enabling. Code: { $code }.
schedule-problem-indeterminate = The result could not be confirmed. Keep the request identifier and read the state; avoid blindly repeating the operation. Code: { $code }.
schedule-problem-owner-limit = This pause exceeds the number of jobs it can control. Reduce active jobs and review again. Code: { $code }.
schedule-problem-not-configured = No schedule is saved. Save a disabled window first and review its preview before enabling it. Code: { $code }.
schedule-problem-quota = This operation has insufficient metadata quota credit. Review Resources or retire records you no longer need, then refresh the state. Code: { $code }.
schedule-problem-origin = That identifier belongs to automatic control. Use a new identifier for a new manual action. Code: { $code }.
schedule-problem-input = The schedule input is invalid. Check days, distinct times and the IANA zone; keep your draft. Code: { $code }.
schedule-problem-calendar = A window could not be calculated within the supported calendar. Check the date and zone, then request a new preview. Code: { $code }.
schedule-problem-invalid-view = The received state is invalid. The last valid view is preserved; refresh it before acting. Code: { $code }.
schedule-problem-zone = This IANA zone is absent from the daemon's pinned data. Check its exact name and request another preview. Code: { $code }.
schedule-problem-technical = Technical error without a specific translation ({ $code }). Check the operation's diagnostic and refresh its state before repeating it.

schedule-gui-activation-requirements = Save the schedule and review the preview before enabling it.

schedule-gui-back = Back to schedule

schedule-gui-disable = Disable schedule

schedule-gui-disabled-description = Schedule disabled

schedule-gui-discard-tracking = Discard local tracking

schedule-gui-draft-only = Unsaved

schedule-gui-edge-close = Close window

schedule-gui-edge-open = Open window

schedule-gui-editor-policy = Daylight saving changes can skip an interval. When a time occurs twice, the first occurrence applies.

schedule-gui-enable = Enable schedule

schedule-gui-enabled-description = Schedule enabled

schedule-gui-end-label = Until

schedule-gui-field-days-error = Select at least one start day.

schedule-gui-field-end-error = End: use HH:MM different from start; an earlier time ends the next day.

schedule-gui-field-start-error = Start: use HH:MM between 00:00 and 23:59.

schedule-gui-field-zone-error = Enter a valid time zone, such as America/New_York.

schedule-gui-last-known = Refresh the schedule to see the latest changes.

schedule-gui-notice-confirmed = Change received. Check the schedule status.

schedule-gui-notice-discarded = Local tracking discarded; the daemon operation was not cancelled or repeated.

schedule-gui-notice-refreshed = Schedule refreshed. Your edits are still here.

schedule-gui-operation-scope = Schedules are saved disabled. Keep the computer awake and the service running for the schedule to work.

schedule-gui-overnight = Ends the day after the selected start day.

schedule-gui-owns-pause = Only downloads paused by this schedule will resume.

schedule-gui-preview-action = Preview

schedule-gui-preview-closed-effect = If enabled now, it closes new starts and requests pausing transfers if the profile was open. Manual pauses are kept and writes/publications must finish.

schedule-gui-preview-expired = Preview expired or state changed. Refresh it before enabling.

schedule-gui-preview-open-effect = If enabled now, it may only continue a pause acquired by this schedule. A manual pause is not continued.

schedule-gui-preview-pending = Preparing preview…

schedule-gui-preview-title = Schedule preview

schedule-gui-refresh-preview = Refresh preview

schedule-gui-refresh-state = Refresh schedule · F5

schedule-gui-remove = Remove schedule

schedule-gui-save = Save disabled

schedule-gui-stale-revision = Another client changed this schedule. Refresh its revision; edited fields are kept.

schedule-gui-start-days = Days

schedule-gui-start-label = From

schedule-gui-title = Weekly schedule

schedule-gui-unknown-help = Read the same request's receipt. Discarding tracking does not cancel or repeat daemon effects.

schedule-gui-unobserved = Schedule not yet observed.

schedule-gui-waiting-response = Waiting for confirmation…

schedule-gui-zone-label = Time zone

schedule-gui-field-aria = { $label }; example: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Technical detail, possibly abbreviated: { $details }

schedule-gui-manual-until = Manual control until { $until }

schedule-gui-last-transition = Last recorded transition: { $time }

schedule-gui-preview-meta = IANA { $version } · Explicit UTC and offset · Computed { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: selected

schedule-gui-day-unselected = { $day }: not selected

schedule-gui-omitted =
    { $count ->
        [0] No windows omitted for nonexistent local time in the horizon.
        [one] One window omitted for nonexistent local time in the horizon.
       *[other] { $count } windows omitted for nonexistent local time in the horizon.
    }

schedule-gui-phase-awaiting-ack = Awaiting acknowledgement

schedule-gui-phase-awaiting-barrier = Saving progress…

schedule-gui-phase-settled = Confirmed state

schedule-gui-phase-rejected = Request rejected

schedule-gui-phase-indeterminate = Unconfirmed outcome; inspect current state

schedule-gui-phase-reconciled = State observed; it does not prove original acceptance

schedule-gui-error-preview-changed = The schedule or profile changed. Refresh the state and preview; the draft is kept.

schedule-gui-error-read-timed-out = The bounded read ended. Refresh explicitly; the draft is kept.

schedule-tui-refreshed-conflict = Edit kept. Compare revisions and choose Use current revision before a new intention; preview again.

schedule-tui-refreshed = State refreshed; local edit kept.

schedule-tui-read-expired = The read deadline ended. F5 reads again; the draft and pending intention are kept.

schedule-tui-preview-unconfirmed = Preview was not confirmed. Keep the edit and request it again.

schedule-tui-preview-mismatch = The edit changed or this response does not match the request. Request another preview.

schedule-tui-conflict-guidance = F5 keeps the edit. Compare and choose Use current revision before saving again.

schedule-tui-receipt-confirmed = Receipt confirmed. Save, disable and remove never resume the profile.

schedule-tui-preview-blocked = Refresh and reconcile the pending operation before another preview.

schedule-tui-complete-editor = Save a disabled window or complete the editor first.

schedule-tui-profile-observation-required = A valid profile control observation is required.

schedule-tui-requesting-preview = Requesting daemon preview; nothing is saved or enabled.

schedule-tui-mutation-blocked = Refresh or inspect the pending receipt. The intention will not be repeated.

schedule-tui-enable-stale = Only the saved window with a fresh preview and unchanged profile revision can be enabled. Preview again.

schedule-tui-paste-invalid = Paste one line within this field's limit.

schedule-tui-discard-prefix = Local intention discarded:

schedule-tui-discard-effect = The daemon effect was not repeated or cancelled.

schedule-tui-rebased = Base updated; fields kept. Review before saving.

schedule-tui-field-limit = Field limit reached; no input was truncated.

schedule-tui-action-edit = Edit weekly window

schedule-tui-action-preview-saved = Preview saved window

schedule-tui-action-disable = Disable; does not resume

schedule-tui-action-review-enable = Review activation

schedule-tui-action-remove = Remove configuration

schedule-tui-action-refresh = Refresh state/receipt

schedule-tui-action-back = Back

schedule-tui-action-create = Create / resume local draft

schedule-tui-action-enable = Enable current window

schedule-tui-action-preview-back = Back; keep edit

schedule-tui-action-preview-refresh = Refresh preview

schedule-tui-action-remove-confirm = Remove; profile stays as set

schedule-tui-action-remove-keep = Keep configuration

schedule-tui-action-discard-tracking = Discard local intention

schedule-tui-request-preview = Request a preview.

schedule-tui-remove-explanation = Removing this schedule does not open admission or change jobs/files.

schedule-tui-unavailable = Schedule unavailable; F5 reads state.

schedule-tui-stale = Last observation; refresh before changing.

schedule-tui-reading = Reading state/receipt...

schedule-tui-preview-computing = Daemon is computing preview...

schedule-tui-cannot-enable = Cannot enable: save this window or refresh preview/CAS.

schedule-tui-help-days = Left/Right Day Space Toggle Tab Field
    Esc Keep F5 Status

schedule-tui-help-edit = Tab Field/Action Enter Choose
    Esc Keep F5 Status Ctrl+U Clear

schedule-tui-help-actions = Tab Action Enter Choose Esc Back
    F5 Status PageUp/PageDown Information

schedule-tui-editing = Editing

schedule-tui-current = current

schedule-tui-policies = Save disables; no resume. Gap skip / Fold earlier / Misfire latest.

schedule-cli-overnight = Ends the following day

schedule-cli-empty = Create one weekly window for this profile.

schedule-cli-admission-blocked = Admission blocked by schedule. Review or disable it; manual profile control may be open.

schedule-cli-preview-readonly = Preview; does not enable or save.

schedule-cli-preview-current-open = Now: could continue only this schedule's own pause.

schedule-cli-preview-current-close = Now: would request profile pause with barriers.

schedule-cli-preview-policies = Gap: skip window | Fold: earlier | Misfire: reconcile latest

schedule-cli-unknown-guidance = Inspect schedule get before repeating. Keep the exact nonce, revision and parameters.

schedule-tui-day-mon = Mo

schedule-tui-day-tue = Tu

schedule-tui-day-wed = We

schedule-tui-day-thu = Th

schedule-tui-day-fri = Fr

schedule-tui-day-sat = Sa

schedule-tui-day-sun = Su

schedule-tui-days-required = Select at least one day

schedule-tui-distinct-times = Start and end must differ

schedule-tui-read-first = Read the schedule with F5

schedule-tui-technical-error = Technical detail, possibly abbreviated: { $detail }

schedule-tui-discarded = Local intention discarded: { $request }. The daemon effect was not repeated or cancelled.

schedule-tui-edit-revisions = Editing r{ $revision } | current r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Days

schedule-tui-field-start = Start

schedule-tui-field-end = End

schedule-tui-field-zone = IANA zone

schedule-tui-field-preview = Preview

schedule-tui-field-save = Save disabled

schedule-tui-field-use-revision = Use current revision

schedule-tui-field-discard-edit = Discard edit; load saved

schedule-tui-field-back = Back; keep edit

schedule-tui-phase-awaiting-ack = Waiting for receipt

schedule-tui-phase-awaiting-barrier = Waiting for barriers

schedule-tui-phase-indeterminate = Unconfirmed outcome

schedule-tui-phase-settled = Confirmed

schedule-tui-phase-rejected = Rejected

schedule-tui-phase-reconciled = State inspected

schedule-cli-state-header = Schedule r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Last result: { $result }

schedule-cli-state-override = Manual override until: { $time }

schedule-cli-state-transition = Last transition: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Receipt: { $request } / { $digest }

schedule-cli-preview-computed = Computed: { $time } | tzdb { $version }

schedule-cli-preview-open = Allow | { $time }

schedule-cli-preview-close = Pause | { $time }

schedule-cli-preview-omitted = Omitted windows: { $count }

schedule-cli-preview-stamp = Stamp: { $stamp }

schedule-cli-error-days = Use comma-separated ISO weekday names mon,tue,wed,thu,fri,sat,sun

schedule-cli-error-repeat-day = Repeated weekday

schedule-cli-error-empty-days = Select at least one day

schedule-cli-error-stamp = Stamp must be lowercase64-digit hexadecimal

schedule-cli-transport-error = The schedule daemon was not confirmed. Technical detail: { $detail }

schedule-cli-unknown-detail = Unconfirmed outcome: { $detail }

schedule-cli-unknown-intent = Preserve this intention: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Weekly profile schedule, with explicit preview and activation.

schedule-cli-help-policies = Saving disables. Disabling or removing does not continue the profile. Gap=SkipWindow; Fold=Earlier; Misfire=ReconcileLatest.

schedule-cli-help-get = Read configuration, manual override and the last result; no effects are executed.

schedule-cli-help-preview = Preview up to four transitions; does not save or enable.

schedule-cli-help-save = Always save disabled and keep the profile pause.

schedule-cli-help-enable = Enable with daemon preview and profile CAS; does not start Held or retry failed jobs.

schedule-cli-help-disable = Disable future effects; never continues a profile pause.

schedule-cli-help-remove = Remove configuration; keep jobs, files and the current pause.

schedule-cli-help-days = Start days: mon,tue,wed,thu,fri,sat,sun; Monday is bit0.

schedule-cli-help-start = Civil start HH:MM in24-hour format.

schedule-cli-help-end = A distinct end HH:MM; an earlier end is on the following day.

schedule-cli-help-zone = Exact IANA zone, such as America/Mexico_City; the daemon validates its rules.

schedule-cli-help-request = Intention UUID; keep the original revision and parameters when reconciling.

schedule-cli-help-revision = Observed schedule revision; if omitted, read once.

schedule-cli-help-profile-revision = Profile control revision bound to the original preview stamp.

schedule-cli-help-preview-stamp = Exact preview stamp. Without these options, read state and request a new preview.

schedule-cli-help-limit = Number of transitions from1to4.

schedule-cli-help-json = Versioned JSON output; no progress on stdout.

schedule-cli-help-no-color = Disable colors; also respects NO_COLOR.

schedule-cli-help-lang = Language for human-readable output.

schedule-cli-help-profile = Local shared daemon profile.

pc-phase-running = Admission open

pc-phase-pausing = Pausing: barriers pending

pc-phase-paused = Profile paused

pc-action-pause = Pause all

pc-action-continue = Resume queue

pc-conflict = The profile changed. Refresh its state before sending another request. Code: { $code }.

pc-barriers = Wait for pending writes to finish, then refresh the profile. Code: { $code }.

pc-indeterminate = Read the receipt for the same request before acting again. Code: { $code }.

pc-invalid = The profile state is invalid. Refresh the last observation. Code: { $code }.
