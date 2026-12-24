downloads-link-archive-file = Paste a direct file link or open Links and choose Providers and accounts to resolve the collection.
downloads-link-gofile = Copy the direct download link for the file from GoFile and paste it here.
downloads-link-onefichier = Finish the wait or verification on 1fichier and paste the download link.
downloads-gui-other = More
downloads-link-invalid = Paste the full file link.
downloads-link-single = Use a public link to a single file without a password.
downloads-link-mega-key = Copy the full MEGA link, including the key after #.
downloads-link-private = Open the link in your browser and check that you can download the file without signing in.
downloads-link-quota = The site has limited downloads. Try again later.
downloads-link-temporary = MEGA is unavailable. Try again later.
downloads-link-integrity = This file doesn’t match the MEGA link. Check the link and download again.
## Navigation and common download values. Wire enums remain canonical.
downloads-section-downloads = Downloads
downloads-section-links = Links
downloads-section-queues = Queues
downloads-section-automations = Automations
downloads-section-settings = Settings
downloads-section-library = Library
downloads-state-held = Saved in queue
downloads-state-queued = Queued
downloads-state-transferring = Downloading
downloads-state-pausing = Pausing
downloads-state-paused = Paused
downloads-state-cancelling = Cancelling
downloads-state-finalizing = Finalizing
downloads-state-completed = Completed
downloads-state-cancelled = Cancelled
downloads-state-failed = Failed
downloads-state-interrupted = Interrupted
downloads-control-start = Start
downloads-control-pause = Pause
downloads-control-resume = Resume
downloads-control-retry = Retry
downloads-control-cancel = Cancel
downloads-control-renew-source = Renew source
downloads-control-replace-source = Replace source
downloads-control-set-policy = Apply policy
downloads-control-set-mirrors = Apply mirrors
downloads-control-set-job-queue = Assign queue
downloads-control-apply-job-options = Apply options
downloads-phase-awaiting-ack = Awaiting acknowledgement
downloads-phase-awaiting-barrier = Saving progress…
downloads-phase-indeterminate = Unconfirmed outcome; inspect current state
downloads-phase-settled = Confirmed state
downloads-phase-rejected = Request rejected
downloads-phase-reconciled = State inspected; original acceptance is unproven
downloads-mode-auto = Automatic
downloads-mode-sequential = Sequential
downloads-mode-manual = Manual
downloads-verification-not-requested = No external verification reference
downloads-verification-pending = SHA-256 comparison pending
downloads-verification-matched = Matches the supplied reference
downloads-verification-mismatch = Does not match the supplied reference
downloads-reason-abbreviated = Public metric detail abbreviated; private record retained
downloads-reason-sequential = One stream; startup or sequential transfer
downloads-reason-measuring = Measuring before increasing streams
downloads-reason-exploring = Testing more streams; retained only with measured gain
downloads-reason-gain-confirmed = More streams improved two measurement windows
downloads-reason-no-gain = Reduced: more streams brought no measured gain
downloads-reason-errors = Reduced due to transfer errors
downloads-reason-disk = Waiting for data to be saved.
downloads-reason-writer-observed = Checking disk speed.
downloads-reason-rate = Waiting for a rate budget or server restriction
downloads-reason-resource = Limited by shared resource budgets
downloads-reason-remaining = Too little remaining data to justify more streams
downloads-reason-manual = Configured ceiling; subject to shared limits
downloads-reason-cooling = Waiting before exploring again
downloads-reason-unknown = Insufficient measurements
downloads-resume-held = Saved in queue: waiting for Start; the server has not been contacted and no file has been created.
downloads-resume-candidate = Resume candidate: the engine will check the file and server version before reusing bytes.
downloads-resume-unavailable = No candidate checkpoint for resume; restarting from zero requires an explicit action.
downloads-error-technical = Technical detail, possibly abbreviated: { $detail }. Inspect the state before acting again.

downloads-cli-field = { $label }: { $value }
downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }
downloads-cli-unknown = unknown
downloads-cli-unlimited = Unlimited
downloads-cli-queue-priority = Queue and priority
downloads-cli-applied-policy = Applied policy
downloads-cli-applied-directory = Applied directory
downloads-cli-destination = Destination
downloads-cli-origin = Origin
downloads-cli-durable-bytes = Durable bytes
downloads-cli-generation = Generation
downloads-cli-policy = Mode: { $mode }; Stream ceiling: { $streams }; Job rate cap: { $rate }
downloads-cli-metrics = Useful rate: { $rate }; Active streams: { $streams }; ETA: { $eta }
downloads-cli-engine-decision = Engine decision
downloads-cli-mirrors = Mirrors (restart from zero; SHA-256 reference retained)
downloads-cli-verification = Verification
downloads-cli-reference = Supplied reference SHA-256
downloads-cli-calculated = Calculated SHA-256
downloads-cli-fingerprint-only = Local fingerprint, without a reference comparison.
downloads-cli-no-authenticity = A match compares the supplied reference; it does not establish authenticity.
downloads-error-conflict = This job changed since the previous read. Refresh its detail and review the action before sending a new request. Code: { $code }.
downloads-error-state = This action is unavailable in the current state. Refresh the detail; keep your intention until its result is known. Code: { $code }.
downloads-error-not-found = This record is no longer available. Refresh the catalog; this result does not create or restart a download. Code: { $code }.
downloads-error-resume = Safe resume cannot be confirmed now. Inspect the state and durable coverage before deciding whether to restart explicitly. Code: { $code }.
downloads-error-integrity = Integrity verification found a difference. Preserve the material and review the file and reference before resuming or restarting. Code: { $code }.
downloads-error-resource-unavailable = The server could not find the file. Check the original link, then use Change link to supply a replacement. Code: { $code }.
downloads-error-network = This transfer could not continue. Check the connection and confirmed state before retrying; visual progress does not confirm durable bytes. Code: { $code }.
downloads-error-destination = The destination exists and will not be overwritten. Choose another destination or review the existing file before acting again. Code: { $code }.
downloads-error-storage = A storage operation could not be confirmed. Restart to reconcile state, then review disk and permissions before resuming. Code: { $code }.

downloads-cli-schedule-review = Schedule needs review: new admissions are blocked. Use schedule get or schedule disable; manual profile control may remain open.
downloads-cli-control-view = Control view: residents / records: { $resident } / { $total }; Active: { $active }
downloads-cli-resident-only = This list contains resident jobs only. Use liquid jobs list to browse the full catalog.
downloads-cli-empty = No downloads. Use liquid add or liquid tui.
downloads-cli-accepted = Operation accepted.

downloads-cli-all = All
downloads-cli-catalog = Catalog: { $shown } / { $total }; State: { $filter }; Queue: { $queue }
downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }
downloads-cli-search = Literal search
downloads-cli-older = Older
downloads-cli-newer = Newer
downloads-cli-help-add = Add an HTTP/HTTPS download to the profile daemon.
downloads-cli-help-list = Read resident jobs and control status; jobs list browses the catalog.
downloads-cli-help-inspect = Read a job's detail and confirmed state by UUID.
downloads-cli-help-start = Explicitly start a saved queue entry.
downloads-cli-help-pause = Request pause and its write barrier; the receipt alone does not confirm Paused.
downloads-cli-help-resume = Request resume with file and server revalidation.
downloads-cli-help-retry = Explicitly restart from zero.
downloads-cli-help-cancel = Cancel the job, preserving material according to its state.
downloads-cli-help-jobs = Browse the catalog in pages or review an action for specific download revisions.
downloads-cli-help-jobs-list = Read up to32 jobs per page with filters, search and cursors.

downloads-tui-waiting-for-daemon-confirmation = Waiting for confirmation...

downloads-tui-waiting-for-the-write-barrier-no-final = Saving download progress...

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Press F5 to check the download before trying again.

downloads-tui-current-state-inspected-the-original-acceptance-is = Current state inspected; the original acceptance is not confirmed.

downloads-tui-add-download = Add download

downloads-tui-details = Details

downloads-tui-recovering-inspection-is-available-wait-before-changing = Restoring downloads. Wait before making changes.

downloads-tui-waiting-for-confirmation = Waiting for confirmation...

downloads-tui-pausing-saving-pending-writes = Saving download progress...

downloads-tui-s-start = s Start

downloads-tui-p-pause = p Pause

downloads-tui-r-resume = r Resume

downloads-tui-r-restart = R Restart

downloads-tui-u-change-link = u Change link

downloads-tui-o-o-policy = o/O Options

downloads-tui-v-queue = v Queue

downloads-tui-m-mirrors = m Mirrors

downloads-tui-c-cancel = c Cancel

downloads-tui-the-profile-is-recovering-keep-the-draft = Wait for your downloads to recover before making changes.

downloads-tui-the-record-is-retired-keep-the-draft = The record is retired. Keep the draft and inspect its receipt in Library.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = Press F5 to refresh the download before making changes.

downloads-tui-inspect-the-pending-action-s-result-first = Inspect the pending action's result first.

downloads-tui-pause-the-job-to-edit-it-mirrors = Pause the job to edit it. Mirrors require a supplied SHA-256 reference.

downloads-tui-cancellation-is-unavailable-in-this-state = Cancellation is unavailable in this state.

downloads-tui-pause-or-stop-the-job-before-changing = Pause the download to change the link.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = This download cannot resume. Press R to restart.

downloads-tui-action-unavailable-in-this-state-wait-for = Please wait or check the download details.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Resize to at least 40x14.
    q: close client

downloads-tui-filter-queues = Filter queues

downloads-tui-apply-options = Apply options

downloads-tui-queue-and-options = Queue and options

downloads-tui-add-download-2 = Add download

downloads-tui-help = Help

downloads-tui-connected = Connected

downloads-tui-connecting = Connecting...

downloads-tui-cancel-this-download = Cancel this download?

downloads-tui-the-transfer-will-stop-the-partial-file = The transfer will stop. The partial file is kept.

downloads-tui-c-confirm-cancellation-esc-back = c  Confirm cancellation     Esc  Back

downloads-tui-restart-from-zero = Restart from zero?

downloads-tui-the-previous-partial-file-is-kept = The previous partial file is kept.

downloads-tui-r-confirm-restart-esc-back = R Confirm restart  Esc Back

downloads-tui-downloads-will-continue-in-the-daemon = Transfers will continue in the background.

downloads-tui-q-enter-close-client-esc-back = q / Enter  Close client     Esc  Back

downloads-tui-f7-automations-weekly-schedule = F7          Automations: weekly schedule

downloads-tui-f6-manual-profile-control-in-downloads = F6          Manual profile control in Downloads

downloads-tui-a-add-an-http-https-download = a           Add a download link

downloads-tui-settings-keeps-the-current-form = ,           Settings; keeps the current form

downloads-tui-literal-name-uuid-search-enter-applies = /           Search by name or ID

downloads-tui-t-state-f-queue-newer-older-f5 = t State f Queue [ Newer ] Older F5 First page

downloads-tui-up-down-select-pageup-pagedown-scroll = Up/Down     Select; PageUp/PageDown scroll

downloads-tui-enter-inspect-selection = Enter       View details

downloads-tui-c-cancel-selection-with-confirmation = c           Cancel selection (with confirmation)

downloads-tui-s-start-a-job-saved-in-queue = s           Start a job saved in queue

downloads-tui-p-pause-and-save-pending-writes = p           Pause and save progress

downloads-tui-r-resume-after-revalidation = r           Check and resume

downloads-tui-r-restart-from-zero-confirm = R           Restart from zero (confirm)

downloads-tui-u-change-link-and-restart-confirm = u           Change link and restart (confirm)

downloads-tui-o-m-policy-mirrors = o / m       Options / alternate sources

downloads-tui-g-shared-profile-limits = g           Shared profile limits

downloads-tui-tab-next-field-in-the-form = Tab         Next field in the form

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      Clear the field being edited

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  Disconnect without stopping jobs

downloads-tui-esc-enter-back = Esc / Enter Back

downloads-tui-selected-uuid-outside-page-enter-inspects = Selected UUID outside page; Enter inspects.

downloads-tui-f5-inspect-this-uuid = F5 Refresh download

downloads-tui-awaiting-acknowledgement-durable-barrier = Waiting for confirmation...

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C Quit

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Prepare new download
    Esc Keep receipt and return

downloads-tui-search-type-enter-apply-esc-finish-editing = Search: type  Enter: apply  Esc: finish editing

downloads-tui-r-confirm-restart-esc-enter-back = R: confirm restart  Esc/Enter: back

downloads-tui-c-confirm-cancellation-esc-enter-back = c: confirm cancellation  Esc/Enter: back

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter: close client  Esc: back

downloads-tui-esc-enter-back-2 = Esc/Enter: back

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Refresh h Library Backspace/Esc Back q Quit

downloads-tui-f6-profile-a-add-l-links-b = F6 Profile a Add l Links b Queues
    h Library , Settings / Search g ? q

downloads-tui-schedule-review-disable-f7-blocked = Schedule: review/disable F7 | blocked

downloads-tui-profile-status-pending-f6 = Profile status pending | F6

downloads-tui-profile-pausing-f6-barriers = Pausing downloads  F6

downloads-tui-profile-paused-f6-queue-waiting = Profile paused | F6 | queue waiting

downloads-tui-all = All

downloads-tui-unavailable = Unavailable

downloads-tui-loading = Loading

downloads-tui-error = Error

downloads-tui-changed-f5 = F5 Refresh

downloads-tui-draft-search-enter-applies = Draft search: Enter applies

downloads-tui-reading-the-daemon-catalog = Loading downloads…

downloads-tui-f5-retries-no-resident-jobs-does-not = Press F5 to refresh.

downloads-tui-no-rows-in-this-scope = No rows in this scope.

downloads-tui-review-search-state-queue-or-press-f5 = Check your search term and filters.

downloads-tui-your-next-download-starts-here = No downloads yet

downloads-tui-press-a-to-enter-a-url-and = Paste a link to choose where to save the file.

downloads-tui-the-same-queue-is-available-on-the = The same queue is available on the desktop.

downloads-tui-record-retired-f5-refreshes = Record retired; F5 refreshes

downloads-tui-wait-review-schedule = Wait: review schedule

downloads-tui-wait-profile-pause = Wait: profile pause

downloads-tui-name = Name

downloads-tui-state-received = State / received

downloads-tui-state = State

downloads-tui-received-total = Received / total

downloads-tui-record-retired = Record retired

downloads-tui-it-contains-no-executable-job-or-file = It contains no executable job or file location.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Library  F5 Inspect receipt  Backspace/Esc Back

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 Refresh  Esc Back

downloads-tui-unknown = unknown

downloads-tui-saving-pending-writes-before-confirming-the-pause = Saving download progress before pausing...

downloads-tui-calculated-sha-256 = Calculated SHA-256:

downloads-tui-supplied-reference-sha-256 = Supplied reference SHA-256:

downloads-tui-a-match-does-not-establish-authenticity = A match does not establish authenticity.

downloads-tui-local-fingerprint-without-reference-comparison = Local fingerprint; without reference comparison.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Public diagnostic abbreviated; private record retained.

downloads-tui-esc-back = Backspace/Esc: back

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = Recovering { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Received: { $received } B; durable: { $durable } B

downloads-tui-filter-all = All

downloads-tui-page-newer = Newer

downloads-tui-page-older = Older

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t State f Queue [ { $newer } ] { $older } F5

downloads-tui-size-unknown = unknown

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Custom

downloads-tui-origin-global = Inherited global

downloads-tui-origin-global-revision = Global r{ $revision }

downloads-tui-origin-profile = Profile { $id } r{ $revision }

downloads-tui-origin-batch = Batch { $id } r{ $revision }

downloads-tui-origin-queue = Inherited queue { $id } r{ $revision }

downloads-tui-origin-mixed = Sources per field

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Loading record...

downloads-tui-record-unavailable = Record unavailable in this view.

downloads-tui-loading-record-revision = Refreshing download...

downloads-tui-record-observation = Last observed record revision


downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } stream
       *[other] { $streams } streams
    } | ETA { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = Destination: { $value }

downloads-tui-detail-source = Origin: { $value }

downloads-tui-detail-received = Received: { $value }

downloads-tui-detail-durable = Durable bytes: { $bytes }

downloads-tui-detail-generation = Generation: { $generation }

downloads-tui-priority-low = Low

downloads-tui-priority-normal = Normal

downloads-tui-priority-high = High

downloads-tui-detail-queue = Queue and priority: { $id } / { $priority }

downloads-tui-detail-policy-origin = Applied policy: { $origin }

downloads-tui-detail-directory-origin = Applied directory: { $origin }

downloads-tui-origin-mode = Mode: { $origin }

downloads-tui-origin-streams = Streams: { $origin }

downloads-tui-origin-rate = Rate: { $origin }

downloads-tui-detail-verification = Verification: { $value }

downloads-tui-public-technical-message = Message: { $value }

downloads-tui-public-technical-action = Next step: { $value }

downloads-tui-detail-transfer-policy = Mode: { $mode } · Up to { $ceiling } connections

downloads-tui-rate-unlimited = no individual limit


downloads-tui-detail-rate-cap = Speed limit: { $rate }

downloads-tui-detail-mirrors = Mirrors (restart 0, require SHA-256): { $value }

downloads-gui-all-queues = All queues

downloads-gui-alternatives = Alternatives…

downloads-gui-applied-policy = Download settings

downloads-gui-back = Back

downloads-gui-cancel-confirm = Confirm cancellation

downloads-gui-cancel-confirm-label = Confirm download cancellation

downloads-gui-cancel-download = Cancel download

downloads-gui-catalog-draft = Press Enter to search.

downloads-gui-catalog-pending = Refreshing downloads…

downloads-gui-catalog-stale = Refresh the list to see the latest changes.

downloads-gui-change-link = Change link…

downloads-gui-concurrency-label = Concurrency decision

downloads-gui-connected = Connected

downloads-gui-connected-stale = Connected · state outdated

downloads-gui-connecting = Connecting…

downloads-gui-control-barrier = Waiting for the write barrier; final state is not confirmed yet

downloads-gui-control-indeterminate = Indeterminate result. Inspect current state before retrying

downloads-gui-control-reconciled = Current state inspected; the original request remains unconfirmed

downloads-gui-destination = Destination

downloads-gui-destination-origin = Destination origin

downloads-gui-detail-elsewhere = The selected download is on another page.

downloads-gui-diagnostic-abbreviated = Public diagnostic abbreviated; private record retained.

downloads-gui-durable-label = Saved to disk

downloads-gui-empty-help = Try a different name or change the filters.

downloads-gui-empty-title = No downloads in these results

downloads-gui-eta-label = Time left

downloads-gui-eta-unavailable = No reliable estimate

downloads-gui-expected-sha256 = Supplied SHA-256 reference

downloads-gui-field-options = Effective options per field…

downloads-gui-filter-by-queue = Filter downloads by queue

downloads-gui-filter-by-state = Filter downloads by state

downloads-gui-inspect-by-id = File details

downloads-gui-inspected-id = Inspected UUID

downloads-gui-inspection-not-observed = Refresh to see details for this download.

downloads-gui-inspection-unconfirmed = Detail was not confirmed

downloads-gui-list-keyboard = Arrow keys move between rows. Space marks or unmarks a download. You can also use the Mark button on each row and choose an action to review it. Enter opens the overview. S starts a saved job, P pauses, R resumes and Shift+R opens restart.

downloads-gui-loading-help = Loading history…

downloads-gui-loading-title = Loading downloads

downloads-gui-local-sha256 = Local SHA-256 fingerprint

downloads-gui-lookup-label = Record lookup

downloads-gui-lookup-pending = Refreshing…

downloads-gui-mirrors-empty = No alternatives configured

downloads-gui-mirrors-label = Alternative origins

downloads-gui-newer = Newer

downloads-gui-older = Older

downloads-gui-operation-busy = Wait for the current action to finish.

downloads-gui-options = Options…

downloads-gui-origin = Origin

downloads-gui-overview = Overview

downloads-gui-overview-accessible = Download overview

downloads-gui-pausing = Pausing…

downloads-gui-payload-cap-label = Speed limit

downloads-gui-payload-unlimited = No per-job limit

downloads-gui-queue-options = Queue and priority…

downloads-gui-queue-priority-label = Queue / priority

downloads-gui-queue-unavailable = Queue unavailable

downloads-gui-received = Received

downloads-gui-recovery-cancelled = Restarting keeps the partial file separate.

downloads-gui-recovery-held = Choose Start when you’re ready.

downloads-gui-recovery-mismatch = The file does not match the expected SHA-256. Liquid kept the temporary file. Check the reference before trying again.

downloads-gui-recovery-pausing = Saving pending writes before pausing.

downloads-gui-recovery-resumable = You can continue where you left off if the file is still available.

downloads-gui-recovery-unavailable = You can start again. The partial file will be kept.

downloads-gui-refresh = Refresh

downloads-gui-refresh-first = Refresh downloads

downloads-gui-resources = Resources

downloads-gui-resources-accessible = Profile limits and logical storage usage

downloads-gui-restart = Restart…

downloads-gui-restart-confirm = Confirm restart

downloads-gui-restart-confirm-label = Confirm restart from zero

downloads-gui-retired-label = Record retired

downloads-gui-retired-record = Retired record

downloads-gui-retry-stale = The job changed or disconnected. Review its state before restarting.

downloads-gui-search = Search

downloads-gui-search-accessible = Search downloads. Press Enter to search.

downloads-gui-sections = Sections

downloads-gui-settings-shortcut = Settings, Ctrl+comma

downloads-gui-status = Status
downloads-gui-record-inspected = Record inspected · revision { $revision }

downloads-gui-streams-label = Active streams / ceiling

downloads-gui-switch-language = Change language

downloads-gui-throughput-label = Speed

downloads-gui-transfer-mode = Transfer mode

downloads-gui-unread-help = Check the connection to the local service and refresh the list.

downloads-gui-unread-title = Downloads unavailable

downloads-gui-verification-label = Comparison

downloads-gui-your-downloads = Your downloads

downloads-gui-inspect-current = Inspect current state

downloads-gui-job-operation = Job operation

downloads-gui-keyboard-help = Ctrl+N add · Ctrl+F search · ↑↓ select · Enter details · Ctrl+PageUp/PageDown newer/older · Ctrl+R first page · S start · P pause · R resume. Closing keeps downloads running.

downloads-gui-pending-configuration = Waiting for configuration confirmation. Edited fields are kept.

downloads-gui-pending-links = Waiting for confirmation of the Links batch. Its entries and this download draft are kept.

downloads-gui-pending-resources = Waiting for Resource confirmation. Edited fields are kept.

downloads-gui-reconnect = Reconnect

downloads-gui-reconnected-catalog = Connection renewed. Refresh the catalog; page and search are kept.

downloads-gui-reconnected-detail = Reconnected. Refresh this download.

downloads-gui-actions-aria = Actions: { $name }

downloads-gui-cancel-description = Cancel: { $name }. This download will stop. The partial file and completed files are preserved.

downloads-gui-close = Close

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Record retired r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = All

downloads-gui-filter-state = { $state }

downloads-gui-inspection-error = { $detail } Refresh this record to retry without starting a download.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Batch { $id } r{ $revision }

downloads-gui-origin-custom = Custom

downloads-gui-origin-global = Inherited global

downloads-gui-origin-global-revision = Global r{ $revision }

downloads-gui-origin-mixed = Sources per field

downloads-gui-origin-profile = Profile { $id } r{ $revision }

downloads-gui-origin-queue = Inherited from queue { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } bytes/s

downloads-gui-policy-origins = Mode: { $mode } · Streams: { $streams } · Rate: { $rate }

downloads-gui-priority-high = High

downloads-gui-priority-low = Low

downloads-gui-priority-normal = Normal

downloads-gui-problem-technical = Untranslated excerpt from the original diagnostic: { $message } · Original action: { $action }

downloads-gui-profile-summary = { $profile }  ·  { $active } active

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received }

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Recovering pending jobs: { $pending }. Wait for recovery before changing a download.

downloads-gui-retired-detail = Retired record · { $id } · r{ $previous } → r{ $revision } · receipt { $sequence }. The receipt will open in Library when its pending action finishes; there is no executable job.

downloads-gui-retry-description = { $name } will restart from the beginning. The partial file will be kept separately. Received { $received } and saved { $durable } to disk.

downloads-gui-row-retired = Retired record { $id }. Inspect its receipt or refresh the catalog.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Results: { $filter }

downloads-gui-scope-queue = Results: { $filter } · Queue { $queue }

downloads-gui-scope-queue-search = Results: { $filter } · Queue { $queue } · Search: { $search }

downloads-gui-scope-search = Results: { $filter } · Search: { $search }

downloads-gui-search-placeholder = Search by name

downloads-gui-shown = Shown: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }


downloads-units-size = { $amount } { $unit }
downloads-units-rate = { $amount } { $unit }/s
downloads-units-seconds = { $seconds } s
downloads-units-minutes = { $minutes } min { $seconds } s
downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab moves through Transfer, Profiles, Resources and Browser integration · Ctrl+comma opens Settings.
downloads-gui-keyboard-library = Ctrl+F searches · ↑↓ select · Enter inspects · Esc goes back. Open and reveal are explicit actions; retiring a record keeps files.
downloads-gui-keyboard-schedule = Tab moves through days, times, zone and actions · Ctrl+Enter saves disabled · Ctrl+Shift+P requests preview · F5 refreshes state and revision while keeping fields · Esc goes back and keeps the draft. Disabling does not resume.
downloads-gui-keyboard-queues = Ctrl+Shift+Q Queues · Tab next · Esc back. Priority affects which download starts first. Closing the window keeps downloads running.
downloads-gui-keyboard-links = Ctrl+Shift+N Links · Ctrl+O import files · Ctrl+Enter review · ↑↓ row · Space include · Enter edit · Esc back. Import and paste do not start downloads.
downloads-gui-compact-exact = { $compact } ({ $exact })
downloads-cli-wait-detached = Client disconnected; the daemon keeps the job.
downloads-cli-wait-timeout = Wait timed out; the daemon keeps the job.

# Static shell completions.
completion-cli-about = Write a completion script to stdout. Generating it neither installs it nor starts the daemon.
completion-cli-shell = Shell that will load the script.
completion-cli-script-only = Completions are shell scripts. Omit --json to generate one.
completion-cli-write-failed = Unable to write the completion script
completion-cli-no-directory-match = No matching directories

downloads-help-root = Liquid — downloads managed by a local daemon

downloads-help-exits = Leaving the TUI or interrupting --wait disconnects the client and keeps the job. Exit codes: 0 success, 1 failure, 2 arguments, 3 intervention, 4 daemon/protocol, 5 timeout.

downloads-help-url = HTTP/HTTPS source URL.

downloads-help-output = Destination file path; existing files are never overwritten.

downloads-help-queue = Queue UUID. Omitted fields inherit their values.

downloads-help-queue-revision = Queue revision at first acceptance; if omitted, read it to reconcile retries.

downloads-help-filename = File name within the inherited directory; do not pass a path.

downloads-help-sha = Reference SHA-256: 64 hexadecimal digits. Requires a match before publication.

downloads-help-hold = Save without starting. Run liquid start UUID to begin the download.

downloads-help-wait = Wait for the result. A pause exits with code 3; Ctrl+C only disconnects.

downloads-help-timeout = Seconds for --wait: 1 to 31536000. The download continues after timeout.

downloads-help-inherit-mode = Inherit the transfer mode.

downloads-help-inherit-streams = Inherit the stream ceiling.

downloads-help-inherit-rate = Inherit the rate cap; --rate 0 clears the job’s own cap.

downloads-help-filter-scope = Filters the list; no job is changed.

downloads-help-filter-missing = Unavailable: { $id }

downloads-error-rate-scope-capacity = Rate limits are in use or still replenishing their credit. Wait and inspect the job before retrying. Code: { $code }.

downloads-error-rate-scope-in-use = Another transfer for this job still holds its rate limit. Wait for it to finish and refresh its state. Code: { $code }.

downloads-reason-queue-wait = A stream is waiting for the queue rate limit.
downloads-reason-budget-wait = A stream is waiting for a local rate budget.
downloads-cli-signal-unavailable = Could not listen for an interrupt; the daemon keeps running.

downloads-selection-mark = Mark
downloads-selection-marked-row = Marked · { $row }
downloads-selection-unmark = Unmark
downloads-selection-review = Review selection
downloads-selection-apply = Apply
downloads-selection-clear = Clear selection
downloads-selection-back = Back without sending
downloads-selection-close = Close
downloads-selection-notice = Only the listed revisions are affected. Each download has its own result. An accepted pause can still be waiting for disk writes.
downloads-selection-waiting = Waiting for the daemon’s receipt.
downloads-selection-unconfirmed = Result unconfirmed. Inspect each marked UUID before deciding what to do. Clearing this view does not cancel or repeat the command.
downloads-selection-result-title = Selection results
downloads-selection-operation = { $action } · Request { $request }
downloads-selection-scope = { $count ->
    [one] 1 marked download
   *[other] { $count } marked downloads
    }
downloads-selection-target = { $id } · revision { $revision }
downloads-selection-accepted = { $target } · Accepted: { $state }, revision { $revision }
downloads-selection-invalid = [{ $code }] Select 1–32 distinct UUIDs, each with its observed positive revision.
downloads-selection-full = [{ $code }] All 32 places are used. Unmark a download before marking another.
downloads-selection-duplicate = [{ $code }] A UUID appears twice. Include each UUID only once.
downloads-selection-uncertain-error = [{ $code }] Result unconfirmed. Inspect this UUID before deciding on another action.
downloads-selection-not-attempted = [{ $code }] This download was not acted on because an earlier result was unconfirmed.
downloads-selection-tui-hint = Space Mark   M Review
downloads-selection-tui-review-keys = Left/Right Action   Up/Down Scroll   Enter Review   X Clear   Esc Back
downloads-selection-tui-confirm-keys = Y Apply   Esc Back
downloads-selection-tui-read-keys = Up/Down Scroll   X Clear   Esc Back
downloads-selection-tui-pending-keys = Up/Down Scroll   Esc Back
downloads-selection-tui-offline = Refresh the connection and wait for profile recovery before sending.
downloads-selection-tui-empty = No marked downloads. Go back and press Space on each row to mark it.
downloads-selection-cli-help = Review a control over specific job revisions; nothing is sent without --apply.
downloads-selection-cli-targets = 1–32 distinct UUID@REV entries in the order to process.
downloads-selection-cli-apply = Send exactly the reviewed revisions once. Individual rows can fail.
downloads-selection-cli-preview = Local review. To send, repeat these exact arguments with --apply.

downloads-gui-start-title = Drop a link here

downloads-gui-start-caption = Paste multiple links to review them together.

downloads-gui-paste = Paste link

downloads-gui-keys = Shortcuts

downloads-gui-active = Active

downloads-gui-activity = Activity

downloads-gui-files = Files

downloads-gui-origins = Sources

downloads-gui-job-options = Options

downloads-gui-all-actions = Search actions

downloads-gui-clear-search = Clear filters

downloads-gui-global-speed = Total speed

downloads-gui-protocols = Other protocols

downloads-gui-close-notice = Transfers continue after you close this window.
