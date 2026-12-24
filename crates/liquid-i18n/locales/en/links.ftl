### Links: presentation; intentions and canonical errors are not localized.
links-common-conflict = The batch changed. Refresh its revision, keep the draft and confirm again. ({ $code })
links-common-invalid-batch = Check the name, directory and list: at most 64 KiB and 128 non-empty lines. ({ $code })
links-common-invalid-url = Use a direct HTTP or HTTPS link without credentials in the URL. Review that row before accepting. ({ $code })
links-common-invalid-edit = The edit could not be applied. Refresh the batch and review its pending rows. ({ $code })
links-common-unavailable = The batch is no longer available. Refresh the list; accepted jobs are preserved. ({ $code })
links-common-capacity = A limit for batches or retained intentions was reached. Review saved batches before creating another. ({ $code })
links-common-entry-accepted = This row already has an accepted job. Open that job to control it; its capture is not rewritten. ({ $code })
links-common-empty-selection = Select at least one pending row before accepting the batch. ({ $code })
links-common-destination-conflict = Several entries use the same destination. Rename or deselect one; files are not overwritten. ({ $code })
links-common-reference = An accepted reference cannot be established. Refresh the batch; do not create a replacement job. ({ $code })
links-common-queue-unavailable = The queue is no longer available. Choose another and review options before applying. ({ $code })
links-common-input-selection = Select between 1 and 8 UTF-8 text files.
links-common-input-path = Select a file with a shorter path (at most 4096 bytes).
links-common-input-regular = Select a regular file; directories, symbolic links, devices and pipes cannot be imported.
links-common-input-size = Input exceeds 64 KiB. Split the file or selection.
links-common-input-utf8 = Save the list as UTF-8 text; an initial BOM is accepted.
links-common-input-controls = Use one link per line, without controls other than CR and LF.
links-common-input-lines = Input exceeds 128 non-empty lines. Split the list.
links-common-input-empty = Input contains no link lines. Choose another list.
links-common-input-read = Cannot read the complete, stable input. Check access and try again.
links-common-input-cancelled = Import cancelled.
links-common-input-busy = An import is still finishing. Wait before starting another.
links-common-input-file = File { $index }: { $message }
links-common-status-accepted = Saved in queue
links-common-status-started = Start accepted
links-common-status-already-accepted = Already accepted
links-common-status-rejected = Rejected
links-common-duplicate-url = Same literal input URL
links-common-duplicate-destination = Same destination
links-common-duplicate-entry = row { $id }
links-common-duplicate-job = job { $id }
links-common-duplicate = { $kind }: { $target }
links-common-public-diagnostic =
    { $guidance }
    Public message: { $message }
    Recovery action: { $action }
    { $notice }
links-common-diagnostic-abbreviated = Public diagnostic abbreviated; private record retained.
links-cli-input = { $message } ({ $code })
links-cli-queue-required = Provide --queue to customize batch options.
links-cli-invalid-directory = Invalid directory.
links-cli-directory-choice = Provide --directory or --inherit-directory.
links-cli-directory-required = Provide --directory.
links-cli-input-worker = Cannot read bounded input. Check access and try again.
links-cli-edit-required = Provide --output or --url.
links-cli-list-empty = No batches. Use links create or Links in the TUI.
links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }
links-cli-batch = { $id }  r{ $revision }  { $name }
links-cli-snapshot = Batch snapshot: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }
links-cli-directory = Directory: { $path }
links-cli-retired = Retired acceptance: { $id } r{ $revision }; original capture preserved, not a current job.
links-cli-pending-options-only = Current batch configuration describes pending entries only; it does not establish a job's previous options.
links-cli-pending-queue = Applied pending-row queue: { $queue } / { $priority }
links-cli-origins = Policy: { $policy }; directory: { $directory }
links-cli-entry = { $id } [{ $selected }] { $name }  { $source }
links-cli-size-unknown = Size: unknown
links-cli-size = Observed size in bytes: { $bytes }
links-cli-job = Accepted job: { $id }
links-cli-current = Current job: { $id } r{ $revision } / { $state }
links-cli-current-options = Current options: { $mode } / { $streams } / { $rate }
links-cli-current-queue = Current queue: { $queue } / { $priority }
links-cli-current-unavailable = Current options are unavailable; the original capture does not establish current options.
links-cli-result = Row { $id }: { $status }
links-cli-removed = Batch removed; jobs and files preserved: { $id }
links-cli-capture-path = Original capture destination: { $path }
links-cli-current-path = Current destination: { $path }
links-cli-pending-path = Pending-row destination: { $path }

# GPUI Links/import/batches; integration fragment, not a runtime resource.
links-gui-one-link-per-line-pasting-does-not-start-downloads = Paste one link per line
links-gui-package-name = Batch name
links-gui-existing-destination-directory = Existing destination directory
links-gui-utf-8-file-path = UTF-8 file path
links-gui-leave-empty-to-keep-the-private-link = Leave empty to keep the private link
links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = A batch accepts at most 64 KiB of text without NUL characters. Reduce the input.
links-gui-batch-prepared-for-review-no-downloads-have-been-started = Batch prepared for review. No downloads have been started.
links-gui-review-changes-saved = Review changes saved.
links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Pending-entry options saved. Accepted jobs keep their configuration.
links-gui-batch-restored-from-the-daemon = Batch restored from the daemon.
links-gui-batch-removed-jobs-and-files-are-kept = Batch removed. Jobs and files are kept.
links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = Reload the list to review it.
links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Wait for the current operation or save/discard the edit before importing. The capture is kept.
links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Select at most 8 UTF-8 link files. None were loaded.
links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Reading files in the background. Import only prepares text; Review saves the batch.
links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Enter the path to a UTF-8 link list or a Metalink 4 file.
links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Confirm or cancel batch options before importing. The capture is kept.
links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Save or discard the entry edit before importing. The capture is kept.
links-gui-import-utf-8-link-files = Import UTF-8 link files
links-gui-could-not-open-the-picker-use-enter-path-to-load-a = Could not open the picker. Use Enter path to load a file.
links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Import cancelled; you can edit the capture. If the system is still finishing the read, wait before importing again.
links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = The capture changed during the read. That edit was kept; import again to review it.
links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Finish the request or save/discard the current edit before pasting another batch. The previous capture is kept.
links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = The existing capture uses another queue, inheritance or policy and is kept. Incoming text was not saved. Review the capture or clear its text, then copy/paste the links again with Add options.
links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Paste prepared for review; the single-download form is kept.
links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = The combined capture exceeds 64 KiB. The previous input was kept; reduce or replace the text in Links.
links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = The entry has unsaved changes. Save or discard the edit before leaving.
links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Enter links, a batch name and an existing directory. Text accepts up to 64 KiB.
links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = No pending entries remain or batch identity changed. Edited selection is kept; nothing was applied.
links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Local selection kept. Review will freeze its values in the daemon; nothing has downloaded yet.
links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = Batch changed during selection. Reopen and review it again; no option was applied.
links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Choose General or another queue to reconfigure; the previous review is kept.
links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = Confirmation no longer matches the batch or no entries remain pending. Review it again.
links-gui-save-or-discard-the-edit-before-changing-entries = Save or discard the edit before changing entries.
links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Enter a file name without separators and an existing directory. The daemon will check the destination.
links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Save or discard the entry edit before accepting the batch.
links-gui-save-or-discard-the-edit-before-removing-the-batch = Save or discard the edit before removing the batch.
links-gui-custom-policy-for-pending-entries = Custom policy for pending entries
links-gui-stream-ceiling-1-64 = Stream ceiling (1–64)
links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Rate bytes/s (empty or 0 has no own cap)
links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = Custom policy is incomplete or invalid. Correct the fields before confirming.
links-gui-custom-policy = Custom policy
links-gui-confirm-pending-entry-options = Confirm pending-entry options
links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Another client changed the batch. Keep previous options, reload the review and choose again; this confirmation will not apply.
links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = Directories of ALL pending entries are REPLACED, including custom ones. Every file name is kept. Accepted entries and their files are unchanged.
links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = The destination and its origin are kept for EVERY row. Only queue, priority and policy of pending entries change.
links-gui-no-directory-choose-again = No directory: choose again
links-gui-keep-previous-options = Keep previous options
links-gui-refresh-revision-preview-keep-fields = Refresh revision/preview; keep fields
links-gui-import-files = Import files…
links-gui-enter-path = Enter path
links-gui-append-to-capture = Append
links-gui-replace-capture = Replace list
links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Import UTF-8 link lists or one Metalink 4 document. Limit: 64 KiB and 128 entries.
links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = A successful load replaces the capture text. Cancelling or an error keeps the previous text.
links-gui-link-file = Link file
links-gui-load-file = Load file
links-gui-no-directory = No directory
links-gui-destination-directory = Destination directory
links-gui-prepare-a-batch = Add multiple links
links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Paste one link per line, up to 128 entries and 64 KiB. Review saves the draft without downloading. Sizes are still unknown.
links-gui-package = Group name
links-gui-batch-links-one-per-line = Batch links, one per line
links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = The paste exceeds 64 KiB or contains NUL. Nothing was inserted; reduce the text.
links-gui-review-batch = Review links
links-gui-batch-queue-and-inheritance = Options
links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = Queue, recipe or global base changed. Request a new preview; text, name, directory and retry key are kept.
links-gui-saved-batches = Saved batches
links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = Prepared batches appear here and can be reopened from any client of this profile.
links-gui-reopen = Reopen
links-gui-record-not-observed-reload = Record not observed; reload
links-gui-unknown-size = Unknown size
links-gui-edit = Edit
links-gui-batch-entries = Batch entries
links-gui-edit-selected-entry = Edit selected entry
links-gui-back-to-entries = Back to entries
links-gui-invalid-origin-correct-this-entry-s-link = Invalid origin: correct this entry's link.
links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = These are literal matches, not evidence of the same content. Both entries can be kept at different destinations; none are silently skipped.
links-gui-replace-link-optional = Replace link (optional)
links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Leave empty to keep the private link. The daemon validates a replacement; only the current origin appears here.
links-gui-save-entry-changes = Save entry changes
links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = There are unsaved changes. Accepting the batch uses only the saved review.
links-gui-discard-local-edit = Discard local edit
links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = The job record was retired. Fields show the batch's saved original capture. Its files were kept; this receipt does not start or recover a job.
links-gui-view-receipt-in-library = View receipt in Library
links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = This entry already has a job. Changing the batch review does not modify its file or duplicate it.
links-gui-open-job-in-downloads = Open job in Downloads
links-gui-job-record = Job record
links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Inspect the job by UUID or reload the batch to obtain its current record. The capture is kept and another download will not be started.
links-gui-batches-new = Batches / new
links-gui-save-or-discard-the-edit-before-returning-to-batches = Save or discard the edit before returning to batches.
links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = These options are saved. Editing a queue does not change the batch; Reconfigure takes a new revision only for pending entries.
links-gui-select-all = Select all
links-gui-deselect-all = Deselect all
links-gui-remove-batch = Remove batch…
links-gui-reconfigure-pending-queue-and-options = Reconfigure pending queue and options…
links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Another client changed the batch. Local edits were kept; reloading replaces those fields with the current review.
links-gui-confirm-remove-this-batch = Confirm: remove this batch
links-gui-keep-batch = Keep batch
links-gui-save-selected-in-queue = Save selected in queue
links-gui-add-and-start-selected = Add and start selected
links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Save keeps new entries without starting them. Add and start also starts their already accepted Held jobs; other accepted jobs are not restarted.
links-gui-links-and-batches = Links and batches
links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = Waiting for the daemon's confirmation. The intention is kept; do not send another operation.
links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Local read in progress. You can go to Downloads and control jobs; the capture is kept until completion.
links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = The system is finishing the cancelled read. The capture is editable; another import waits for it to finish.
links-gui-cancel-read = Cancel read
links-gui-retry-the-same-request = Retry the same request
links-gui-pending-entry-options = Pending-entry options
links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = General · saved explicit pending-entry options; this does not prove past accepted-job options
links-gui-review-updated = Review updated.
links-gui-included = included
links-gui-excluded = excluded
links-gui-included-2 = Included
links-gui-include = Include
links-gui-captured-file-name = Captured file name
links-gui-file-name = File name
links-gui-captured-directory = Captured directory
links-gui-this-entry-s-directory = This entry's directory
links-gui-discard-edit-and-reload = Discard edit and reload
links-gui-reload-review = Reload review
links-gui-import-complete =
    { $files ->
        [one] One file imported. Review the text and choose Review batch. No downloads have started.
       *[other] { $files } files imported. Review the text and choose Review batch. No downloads have started.
    }
links-gui-submission-summary = New accepted: { $accepted } · Started: { $started } · Already accepted: { $existing } · Need correction: { $rejected }
links-gui-no-own-cap-aggregate = No own cap; aggregate ceilings still apply
links-gui-policy-summary = { $mode } · { $streams } max streams · { $rate }
links-gui-retired-receipt = Retired record · { $id } · r{ $previous } → r{ $revision } · receipt { $sequence }
links-gui-job-details = Job record r{ $revision } · { $state } · { $policy } · { $destination }
links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }
links-gui-with-sources = { $summary } · { $sources }
links-gui-batch-placement = Pending-entry options · { $queue } · Pending-entry revision r{ $revision } · { $priority } · { $origin } · { $policy } · Directory: { $directory }
links-gui-retired-provenance = { $receipt } · The link and destination capture is kept. Previous applied queue and policy cannot be verified.
links-gui-unobserved-provenance = UUID { $id } · The link and destination capture is kept. Without the current record, applied queue and policy cannot be verified; inspect the UUID or reload.
links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Policy: { $policy } · Destination: { $directory }
links-gui-reconfigure-title = Reconfigure batch «{ $name }» r{ $revision }
links-gui-configure-scope = Applies to { $pending } pending entries, whether selected or not. { $accepted } accepted entries keep their jobs and options.
links-gui-new-directory-value = New directory: { $directory }
links-gui-apply-pending = Apply to { $pending } pending entries
links-gui-inherited-directory-value = Inherited queue directory: { $directory }
links-gui-batch-counts = { $entries } entries · { $accepted } accepted
links-gui-reopen-name = Reopen batch { $name }
links-gui-state-size = { $state } · { $size }
links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }
links-gui-toggle-row = Toggle inclusion of row { $id }
links-gui-source-destination = { $source } · { $destination }
links-gui-entry-heading = Entry { $id }
links-gui-captured-origin-value = Captured origin: { $origin }
links-gui-origin-value = Origin: { $origin }
links-gui-selected-count = { $selected } selected / { $total } · Total space unknown
links-gui-remove-title = Remove batch «{ $name }»
links-gui-remove-consequence = { $accepted } accepted jobs are kept. Only the batch record is removed. Jobs and files are not deleted.
links-gui-observation-unavailable = No current Links reading. The local capture is kept; wait for a valid daemon reading before reviewing or applying changes.
links-gui-observation-last-known = Showing the last known batches and queues. The capture and edits are kept; wait for a current daemon reading before applying changes.

# F4.6 Links TUI proposal. Root merges; capture, selection, nonce and DTO contracts stay canonical.
links-tui-the-capture-changed-loaded-text-was-not = The capture changed; loaded text was not applied. Import again.
links-tui-tab-action-arrows-space-change-enter-apply = Tab Action | Arrows/Space Change
    Enter Apply | Esc Back
links-tui-reading-esc-cancel-d-downloads-ctrl-c = Reading; Esc cancel | d Downloads
    Ctrl+C quit
links-tui-waiting-esc-downloads-ctrl-c-quit = Waiting; Esc Downloads | Ctrl+C quit
links-tui-f2-esc-back-up-down-scroll = F2/Esc Back; Up/Down Scroll
links-tui-up-down-pageup-pagedown-scroll-j-job = Up/Down/PageUp/PageDown scroll
    j Job | Esc/Enter Back
links-tui-g-confirm-pending-options-esc-enter-back = g Confirm pending options
    Esc/Enter Back without applying
links-tui-n-new-f-import-enter-open-d = n New | f Import | Enter Open
    d Downloads
links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter Field | Ctrl+G Queue
    Ctrl+O Policy F2 Sources Esc Batches
links-tui-tab-action-enter-line-button-esc-back = Tab action | Enter line/button
    Esc back | Ctrl+U clear paths
links-tui-space-mark-all-none-e-edit-v = Space mark */- all/none e edit v Options
    Ctrl+G Queue Ctrl+O Policy f import
    h save i start j job x remove H Library
links-tui-tab-field-enter-apply-blank-url-keeps = Tab field | Enter apply | Blank URL keeps | Esc back
links-tui-h-confirm-save-esc-back = h Confirm save | Esc back
links-tui-i-confirm-start-esc-back = i Confirm start | Esc back
links-tui-x-confirm-remove-batch-only-esc-back = x Confirm remove batch only | Esc back
links-tui-capture-values-and-sources = Capture values and sources
links-tui-last-preview-draft-changed = Last preview; draft changed
links-tui-no-daemon-values-ctrl-g-previews = No daemon values; Ctrl+G previews.
links-tui-0-no-job-cap-global-host-caps = 0 clears the job cap; global, host and queue caps stay.
links-tui-all-pending-including-edited-paths-names-kept = ALL pending, including edited paths.
    Names kept; accepted entries preserved.
    Their directory is replaced by queue's.
links-tui-options-of-all-pending-entries-only-each = Options of ALL pending entries only.
    Each destination/origin is kept.
    Accepted entries and jobs are preserved.
links-tui-applied-queue = Applied queue
links-tui-priority = Priority
links-tui-policy = Policy
links-tui-directory = Directory
links-tui-captured-destination = Captured destination
links-tui-captured-origin = Captured origin
links-tui-previous-applied-options-are-not-verifiable-from = Previous applied options are not verifiable from this capture. Current batch configuration describes pending entries only.
links-tui-retired-acceptance = Retired acceptance
links-tui-original-capture-data-not-current-job-options = Original capture data; not current job options. This entry stays accepted and creates no new download.
links-tui-accepted-actual-job-options-j-opens-effective = Accepted: actual job options; j opens effective job policy.
links-tui-refresh-batch-or-press-j-to-inspect = Refresh batch or press j to inspect the same UUID. This entry remains accepted.
links-tui-links-one-per-line-64kib = Links: one per line;64KiB
links-tui-inherited-directory-field-unused = Inherited directory (field unused)
links-tui-package-batch = Batch
links-tui-create-review-no-transfer = [ Create review; no transfer ]
links-tui-import-files = [ Import files... ]
links-tui-utf-8-files-up-to8-one-per = Link lists, Metalink 4
links-tui-reading-files-capture-is-kept = Reading files; capture is kept
links-tui-esc-cancel-read = [ Esc Cancel read ]
links-tui-d-downloads-read-in-background = d: Downloads; read in background
links-tui-no-batches-n-new-or-paste-links = No batches. n New or paste links.
    Review before starting.
links-tui-batch = Batch
links-tui-selected = Selected
links-tui-full-destination-name = Full destination/name
links-tui-new-url-blank-keeps = New URL (blank keeps)
links-tui-stored-url-stays-private-change-destination-to = Stored URL stays private.
    Change destination to keep both.
links-tui-apply-revision = [ Apply revision ]
links-tui-remove-batch-only = Remove batch only
links-tui-save-selected = Save selected
links-tui-start-selected = Start selected
links-tui-jobs-and-files-are-preserved = Jobs and files are preserved.
links-tui-duplicates-are-literal-evidence-not-identity-go = Duplicates are literal evidence, not identity. Go back to keep both with distinct destinations. Rejections reported per row; size unknown.
links-tui-size-unknown = Size unknown
links-tui-retired = Retired
links-tui-error = Error
links-tui-reload = Reload
links-tui-warning = Warning
links-tui-ready = Ready
links-tui-retired-acceptance-original-capture = Retired acceptance; original capture
links-tui-policy-prepared = Policy prepared locally; Ctrl+G reviews queue and scope.
links-tui-pending-capture = Wait for the pending Links confirmation; capture is kept.
links-tui-invalid-paste = Invalid paste or over 64 KiB; capture is kept. Split the list or remove controls.
links-tui-invalid-input = Invalid or oversized input. Correct the field; the draft is kept.
links-tui-no-pending-config = No pending entries to configure. Accepted jobs keep their options.
links-tui-no-pending-options = No pending entries; j opens each job's options.
links-tui-recipe-preview = Ctrl+G: preview and accept the recipe before creating the batch.
links-tui-incomplete-response = Incomplete batch response. Keep the draft and inspect the same intent before retrying.
links-tui-batch-removed = Batch removed; jobs and files kept.
links-tui-retry-notice = Repeat the same action if needed; key and revision are kept.
links-tui-read-cancelled = Read cancelled; capture is kept.
links-tui-technical-error = Could not prepare the destination. Review the path; the draft is kept. Technical detail (may be abbreviated): { $detail }
links-tui-imported-count = { $files ->
    [one] { $files } file loaded. Review before creating; no download was started.
   *[other] { $files } files loaded. Review before creating; no download was started.
    }
links-tui-submission-counts = accepted:{ $accepted }; started:{ $started }; rejected:{ $rejected }
links-tui-field-value = { $label }: { $value }
links-tui-policy-values = { $mode } / { $streams } / { $rate }
links-tui-global-stamp = Stamp global r{ $revision }
links-tui-queue-stamp = Queue { $id } r{ $revision }
links-tui-identity = { $name }
    { $id }
    r{ $revision }
links-tui-queue-pending = { $name } r{ $revision } | { $pending } pending
links-tui-entry-identity = Batch { $id } r{ $revision } / entry { $entry }
links-tui-job-id = Job: { $id }
links-tui-retired-record = { $label }: { $id } r{ $revision }
links-tui-queue-policy-snapshot = Queue snapshot r{ $revision }: { $policy }
links-tui-queue-creation = Queue at creation: { $name } r{ $revision }
links-tui-append-capture = [ Append to capture ]
links-tui-replace-capture = [ Replace capture ]
links-tui-back-without-reading = [ Back without reading ]
links-tui-jobs = Jobs
links-tui-selection-count = { $selected }/{ $entries }
links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } selected
    { $warnings } warnings
    { $description }
links-tui-review-heading = { $name } | r{ $revision } | { $size }
links-tui-row-name = { $entry } { $name }
links-tui-submission-result = { $status }: { $problem }
links-tui-public-diagnostic-message = Public diagnostic message:
links-tui-public-diagnostic-action = Public diagnostic action:
links-tui-public-diagnostic-abbreviated = The public diagnostic is already abbreviated; the private record is kept.

links-package-title = Packages
links-package-none = No package
links-package-legacy = Package not recorded at acceptance
links-package-create = Create package
links-package-rename = Rename package
links-package-assign = Assign rows
links-package-remove = Remove empty package
links-package-unconfirmed = This edit was not confirmed. Inspect the batch and its packages before deciding what to do. It will not be sent again.
links-package-scope = { $action } · Batch { $batch }, revision { $revision } · Rows: { $rows }
links-package-label = { $name } (ID { $id })
links-package-row-accepted = Row { $row } · Accepted: { $label }
links-package-row-pending = Row { $row } · Pending: { $label }
links-package-heading = Packages of batch { $batch } · Revision { $revision }
links-package-no-origin = Job { $id }: no recorded batch origin.
links-package-origin = Job { $id } · Accepted from batch { $batch }, row { $row } · { $label }
links-package-invalid-name = [{ $code }] Enter a name of 1–128 UTF-8 bytes, without control characters or surrounding spaces.
links-package-capacity = [{ $code }] This batch already has 16 packages. Remove an unused package before creating another.
links-package-not-found = [{ $code }] No such package in this batch. Inspect the current package IDs.
links-package-invalid-rows = [{ $code }] Specify 1–128 distinct pending row IDs from this batch.
links-package-entry-accepted = [{ $code }] An accepted row keeps its original package. Remove it from the edit.
links-package-not-empty = [{ $code }] Move the pending rows out of this package before removing it.
links-package-group = { $label } · Selected: { $selected } · Pending: { $pending } · Accepted: { $accepted }
links-package-space = { $unknown ->
    [0] Selected pending rows · Total bytes: { $bytes } · Unknown sizes: 0.
   *[other] Selected pending rows · Known subtotal in bytes: { $bytes } · Unknown sizes: { $unknown } · Total unknown.
    }
links-package-all-selected = Selected across all packages: { $count }. Grouping does not change submission order.
links-package-tui-open = P Packages
links-package-tui-keys = Left/Right Group · Up/Down Row · Space Mark · N Create · R Rename · A Assign · D Remove · F5 Refresh · Esc Back
links-package-tui-name-keys = Enter Review · Esc Back
links-package-tui-confirm-keys = Y Apply · PgUp/PgDn Scroll · Esc Back. After a conflict or an unconfirmed edit: F5 refreshes; Enter reviews the new revision.
links-package-tui-origin = F8 Origin
links-package-tui-origin-keys = F5 Refresh · Up/Down Scroll · Esc Back
links-package-cli-help = Inspect or edit the packages of one batch; edits require its observed revision.
links-package-cli-list = List the packages and rows at exactly the requested batch revision.
links-package-cli-origin = Inspect the recorded batch origin of one job.
links-package-cli-name = Package name: 1–128 UTF-8 bytes, without surrounding whitespace.
links-package-cli-rows = Explicit pending row IDs; comma-separated or space-separated.
links-package-cli-revision = Use the observed batch revision. A conflict must be reviewed.
links-package-cli-none = Remove the package assignment from exactly the listed rows.
links-package-cli-package = Positive ID of a package in this batch.
links-package-cli-reread = The package and batch reads no longer describe the same revision. Inspect the batch again.
links-package-refresh = Refresh packages
links-package-back = Back
links-package-confirm = Confirm edit
links-package-name = Package name
links-package-mark-row = Mark or unmark row
links-package-inspect-origin = Inspect batch origin
links-package-pending = Waiting for confirmation…
links-package-review = Review package edit
links-package-detail-stale = The batch changed. Refresh its packages and review your draft before applying.
links-package-marks = Marked rows: { $rows }
links-package-prev = Previous group
links-package-next = Next group
links-gui-drop-occupied = Finish or close the current editor or pending operation, then drop the links again. Your place and capture were kept.
links-gui-drop-line = Dropped link { $line } is not a valid HTTP(S) URL without credentials, or it exceeds 8192 bytes. Nothing was added.
links-gui-drop-invalid = Drop one or more HTTP(S) links without credentials. Nothing was added.
links-gui-drop-read-failed = Liquid couldn’t read the data you dropped. Your draft is unchanged. Drop the links again or copy and paste them into Links.
links-gui-drop-limit = The capture would exceed 128 links or 64 KiB. Shorten the list and drop it again. Nothing was added.
links-gui-drop-controls = The existing capture contains control characters. Edit the capture before dropping links. Nothing was added.
links-gui-drop-prepared = Dropped links were appended to the capture. Review the list before saving a batch.
links-gui-drop-dismiss = Dismiss

clipboard-title = Clipboard
clipboard-watch = Watch copied links (F9)
clipboard-suspend = Clipboard on · Stop (F9)
clipboard-https = HTTPS only
clipboard-review = Add copied link to draft
clipboard-added = Copied link added to the draft. Review before saving.
clipboard-unavailable = Watching is unavailable in this session. Paste links into the draft.
clipboard-starting = Connecting to clipboard…
clipboard-finish-editor = Finish the current edit or operation, then add the copied link to the draft.
clipboard-tui-paste = F8 Paste
clipboard-tui-append = F8 Append
clipboard-tui-appended = Draft updated. Review before saving.
clipboard-tui-ssh = Clipboard disabled over SSH.
clipboard-tui-reading = Reading clipboard…
clipboard-tui-paste-failed = Paste failed. Check the copied text.
clipboard-tui-start = F9 Watch copied links
clipboard-tui-unavailable = Paste manually · F9 Retry watch
clipboard-tui-starting = Connecting to clipboard · F9 Stop
clipboard-tui-active = Clipboard on · F9 Stop
clipboard-tui-https = HTTPS, no ? or # · Ctrl+T Filter
clipboard-tui-http = HTTP/HTTPS, no ? or # · Ctrl+T Filter
clipboard-tui-review = Ctrl+Y Add copied link to draft
clipboard-rule = HTTP(S) links without credentials, query or fragment.
clipboard-stopping = Stopping clipboard watch…
clipboard-failed = Cannot watch the clipboard. Check clipboard permissions for this session, retry or paste manually.
clipboard-tui-failed = Clipboard error · F9 Retry or paste
clipboard-tui-permission = Check permission or paste · F9 Retry
clipboard-permission = Allow Liquid to read the clipboard in system settings or paste links manually.

links-metalink-invalid = One Metalink 4 document requires a simple file name, a whole-file SHA-256 and one to five HTTP(S) URLs per file. ({ $code })

links-metalink-separate = Import each XML document separately into an empty capture.

links-metalink-reference = Metalink SHA-256 { $hash } · Fallback URLs: { $count }

links-xml-invalid = Use a single UTF-8 Metalink 4 document without a DTD. Limit: 64 KiB and 4,096 XML nodes. ({ $code })
