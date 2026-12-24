# Library presentation; canonical DTOs and actions remain unchanged.
library-common-cursor-stale = Library changed. Return to the first page while keeping the search. ({ $code })
library-common-invalid-query = Check the query: search up to256 bytes and pages of1–32 records. ({ $code })
library-common-conflict = The record changed. Inspect its current revision before confirming another action. ({ $code })
library-common-retired = The record was retired; its acceptance is retained and its file is not deleted. ({ $code })
library-common-not-found = This record does not exist. Refresh Library and select another UUID. ({ $code })
library-common-not-retirable = This job is still executable or recoverable. Only completed or cancelled records without a worker can be retired. ({ $code })
library-common-not-in-library = The record is outside this Library filter. Inspect its current state. ({ $code })
library-common-invalid-path = This local location is unsupported. Check its absolute path and type. ({ $code })
library-common-missing = The file or directory is no longer available. Restore its location or inspect the destination. ({ $code })
library-common-access-denied = The location is inaccessible. Check permissions before requesting another action. ({ $code })
library-common-artifact-unavailable = The location could not be checked. Review the file and its directory. ({ $code })
library-common-artifact-changed = The current object changed. Inspect it before opening; its contents were not verified. ({ $code })
library-common-not-published = No published file has sufficient identity. Opening the directory is a separate action. ({ $code })
library-common-local-busy = A local action is pending. Wait for its result without repeating it. ({ $code })
library-common-local-unavailable = The local worker is unavailable. A pending opening may have been submitted; do not retry automatically. ({ $code })
library-common-local-unsupported = Native opening is unverified on this platform. Use Probe or the inspector location. ({ $code })
library-common-local-rejected = The system did not accept the action. Check its location before requesting it again. ({ $code })
library-common-local-service-unavailable = The desktop service for this action is unavailable. Check the desktop portal or file manager in your session. ({ $code })
library-common-local-cancelled = The desktop portal cancelled the request. Request it again only if you want to open the file or directory. ({ $code })
library-common-local-outcome-unknown = Confirmation from the desktop was lost. Check whether an application opened before requesting the action again. Liquid will not retry automatically. ({ $code })
library-common-public-diagnostic = { $guidance }
    Public message: { $message }
    Public action: { $action }
    { $notice }
library-common-completed = Completed
library-common-history = History
library-common-date-not-recorded = Date not recorded
library-common-date-unavailable = Date outside the supported range
library-common-recorded-utc = { $date } UTC
library-common-open-file = Open file
library-common-reveal-file = Reveal file
library-common-open-directory = Open directory
library-common-probe = Probe without opening
library-common-dispatch = Submit to the system
library-common-validated = Validated without opening applications; contents not verified.
library-common-submitted = Submitted to the system; opening unconfirmed and contents not verified.
library-common-receipt = Record retired: { $id } r{ $previous } → r{ $revision }; sequence { $sequence }
library-common-receipt-scope = Operation receipt without an executable job or location. Inspecting it starts no download and opens no applications.
library-common-local-result = Local action: { $id } r{ $revision }; { $action }; { $mode }
library-cli-page = Library r{ $revision }: { $first }–{ $last } / { $total }
library-cli-row = { $id } | { $state } | { $name }
library-cli-older = Older cursor: { $cursor }
library-cli-newer = Newer cursor: { $cursor }
library-cli-transport = The response was not confirmed. Refresh the same scope before retrying. Technical diagnostic: { $detail }
library-cli-local-pending = The local action has no confirmed result; it may already have been submitted to the system. Do not retry automatically.
library-cli-artifact-target = Observed location: { $id } r{ $revision }: { $path }
library-cli-help-about = Query Library and history and request explicit local actions.
library-cli-help-list = Completed files; --history includes cancelled, failed and interrupted jobs.
library-cli-help-inspect = Inspect the record or its retirement receipt without opening files.
library-cli-help-retire = Retire only the record; preserve the file and its acceptance identity.
library-cli-help-open = Request opening the published file; --probe only checks.
library-cli-help-locate = Request revealing the published file; --probe only checks.
library-cli-help-open-directory = Request opening the destination directory independently of opening the file.
library-cli-help-id = Exact record UUID.
library-cli-help-revision = Explicit observed revision; never replaced automatically.
library-cli-help-history = Include cancelled, failed and interrupted records.
library-cli-help-search = Name or full UUID; a retired UUID returns only its technical receipt.
library-cli-help-limit = Page size between1 and32.
library-cli-help-cursor = JSON older/newer cursor returned by Library; retains search, filter and size.
library-cli-help-probe = Check without opening applications or verifying file contents.

# GPUI Library presentation proposal; Root merges the runtime catalogue.
library-gui-finish-pending = Finish the pending action or keep the record in the current confirmation before inspecting another receipt.
library-gui-reconnected = Reconnected. Refresh Library before another action; search, confirmation and position are kept.
library-gui-retired = Record retired. Final and partial files were kept. Refresh results to continue.
library-gui-unknown-size = Unknown size
library-gui-record = Library record
library-gui-back-results = Back to results
library-gui-receipt-limit = This receipt retains the operation's identity, not an executable job or a file location. Inspecting it does not start another download.
library-gui-select-record = Select a record.
library-gui-unknown = Unknown
library-gui-integrity-history = Recorded publication and integrity are historical. Checking the current file validates identity and size without recomputing or verifying its contents.
library-gui-open-file = Open file
library-gui-reveal-file = Reveal file
library-gui-probe-file = Check identity and size
library-gui-open-directory = Destination folder
library-gui-retire = Retire record…
library-gui-confirm-retirement = Confirm record retirement
library-gui-retirement-scope = Final and partial files are kept. Original batch intentions, receipts and accepted keys are retained. This is not secure erasure of WAL or previous backups.
library-gui-retire-keep-files = Retire this record; keep files
library-gui-keep-record = Keep record
library-gui-verification-none = No external reference was supplied; a local fingerprint does not prove authenticity.
library-gui-verification-pending = Historical reference comparison was not completed.
library-gui-verification-matched = The supplied reference matched at publication; this does not establish current contents or authenticity.
library-gui-verification-mismatch = The reference did not match; it was not published as a verified complete file.
library-gui-file-validated-directory = The destination folder was checked. No file contents were verified and no activation was sent to the system.
library-gui-file-validated = Current identity and size were checked. Contents were not verified and no activation was sent to the system.
library-gui-file-submitted = The system accepted the explicit request. This does not confirm that an application opened or showed the file; contents were not verified.
library-gui-workspace = Library
library-gui-heading = Library and history
library-gui-search-label = Search by name or UUID, up to 256 bytes
library-gui-refresh = Refresh
library-gui-search-help = Search by name or full UUID and press Enter or Refresh. A retired UUID shows only its receipt. Up to 32 records per page; missing historical dates are not invented.
library-gui-query-draft = The edited search has not yet been applied to these results.
library-gui-catalog-stale = These results are last known or have changed. Refresh from the first page; search and position are kept until a valid reply.
library-gui-local-pending = Local action pending. Another activation will not be sent while awaiting its result.
library-gui-command-pending = Waiting for the daemon response. Query and selected record are kept.
library-gui-local-slow = The system is taking time. The action remains pending; changing sections does not cancel or repeat it.
library-gui-results = Library results
library-gui-empty = No records in these results. Change the filter or search and refresh.
library-gui-receipt-help = Technical receipt: no executable job or file location is retained. Change the search to inspect another record.
library-gui-first = First page
library-gui-previous = Previous
library-gui-next = Next
library-gui-file-scope = The local reply does not match the requested action. Do not repeat an activation automatically; review its result.
library-gui-page-scope = The Library reply does not match the query and page scope. Refresh the first page; previous results are kept.
library-gui-retirement-scope-error = The receipt does not match the confirmed record. Inspect that UUID before deciding another retirement.
library-gui-artifact-scope = The returned target does not match the selected record. Refresh Library before another local action.
library-gui-unavailable = These results have not been read yet. Connect to the daemon and choose Refresh.
library-gui-page-empty = 0 / { $total } · r{ $revision }
library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }
library-gui-row-title = { $name } · { $state } · { $size }
library-gui-record-identity = { $name } · { $id } r{ $revision }
library-gui-retirement-identity = Retire record “{ $name }” · { $id } r{ $revision }
library-gui-history-order = History order: { $order } · { $date }
library-gui-value = { $value }
library-gui-destination = Destination: { $path }
library-gui-recorded-size = Recorded size: { $size }
library-gui-hash-completion = SHA-256 at completion: { $hash }
library-gui-hash-reference = SHA-256 reference: { $hash }
library-gui-receipt = Retired record · { $id } · r{ $previous } → r{ $revision } · receipt { $sequence }

# TUI Library proposal; Root merges. Canonical scopes/keys/queries/actions remain unchanged.
library-tui-help-pending = Waiting for this operation; no duplicate action
    Ctrl+C/q Quit client; no OS cancellation
library-tui-help-search = Enter Search name or UUID Esc Keep text
    h and comma are literal while typing
library-tui-help-list = / Search t Filter n Older b Newer
    Enter Inspect o Open f Locate d Folder x Retire
    r Refresh first Esc Back , Settings
library-tui-help-receipt = / Search name or UUID r Refresh t Filter
    Up/Down Scroll Esc Back , Settings
    Operation receipt; read only
library-tui-help-inspect = Up/Down Scroll o Open f Locate d Folder
    x Retire r Refresh Esc Library , Settings
library-tui-help-retire = x Confirm record retirement
    Esc/Enter Keep record Up/Down Scroll
library-tui-help-local = Tab Mode/Submit/Back Space Change mode
    Up/Down Details Enter Choose Esc Back
library-tui-help-diagnostic = Up/Down scroll; v/Esc/Enter Back without applying
library-tui-diagnostic-title = Library diagnostic; context preserved
library-tui-diagnostic-open = v View full diagnostic; keep the context
library-tui-search-label = Search name or UUID
library-tui-query = { $filter } | { $search }
library-tui-draft-search = Draft search: { $search }{ $cursor }
library-tui-page-range = r{ $revision } { $first }-{ $last } / { $total } records{ $stale }
library-tui-refresh-required = (refresh required)
library-tui-no-records = No matching records. t changes filter.
library-tui-loading = Loading library records...
library-tui-record-retired = Record retired
library-tui-receipt-revisions = Revision r{ $previous } -> r{ $revision }
library-tui-receipt-sequence = Receipt sequence: { $sequence }
library-tui-receipt-identity = This receipt retains an accepted operation's identity.
library-tui-receipt-no-location = It contains no executable job or file location.
library-tui-receipt-no-effects = Inspecting it starts no download and opens no applications.
library-tui-receipt-other-query = Search a name or complete UUID to inspect another record.
library-tui-bytes = Received bytes: { $received } · Total in bytes: { $total }
library-tui-unknown = unknown
library-tui-history-order = History ordinal { $ordinal }; date { $date }
library-tui-historical-evidence = Publication and hashes are historical evidence.
library-tui-action-identity-check = Current presence/identity is checked on explicit action.
library-tui-no-content-recheck = Content is not reverified by opening or Probe.
library-tui-local-hash = Local SHA256: { $hash }
library-tui-reference-hash = Reference SHA256: { $hash }
library-tui-unavailable = unavailable
library-tui-not-supplied = not supplied
library-tui-verification = Historical verification: { $verification }
library-tui-retire-title = Retire library record?
library-tui-retire-file-kept = The downloaded file is kept.
library-tui-retire-keys-kept = Accepted batch rows and request identities remain.
library-tui-retire-no-erasure = This is not secure erasure: previous backups/WAL may retain history.
library-tui-retire-confirm = [ x Retire this record ]
library-tui-retire-back = Esc/Enter keeps the record.
library-tui-local-identity = Historical identity is checked for file actions.
library-tui-local-unverified = Current contents are not verified.
library-tui-local-mode = Mode: { $mode }
library-tui-probe-submit = [ Probe only; no application opens ]
library-tui-dispatch-submit = [ Submit to system ]
library-tui-local-back = [ Back; keep record ]
library-tui-probe-result = Validated without opening applications. Current contents are not verified.
library-tui-dispatch-result = Submitted to the system. Opening is not confirmed; current contents are not verified.
library-tui-local-delayed = Local action delayed; it may already have been submitted. Wait; do not repeat it.
library-tui-retired-notice = Record retired: { $id } r{ $revision }. File kept. Refresh first page.
library-tui-page-mismatch = Unexpected library page acknowledgement; refresh first page
library-tui-retirement-mismatch = Unexpected retirement receipt; keep this scope and inspect before retrying
library-tui-target-mismatch = Unexpected artifact target; refresh the library record
library-tui-local-mismatch = Unexpected local action result; inspect before another action
library-tui-no-published-file = No historically identified published file; opening its destination folder is a separate action (d).
library-tui-search-limit = Search accepts up to256 bytes without controls
library-tui-cannot-retire = Only completed or cancelled records without a worker can be retired. Cancel recoverable work first.
library-tui-technical = The operation could not be completed. Keep the scope and inspect before retrying. Possibly abbreviated technical detail: { $detail }

library-cli-cursor-too-long = Cursor exceeds1024 bytes. Use the JSON cursor returned by Library.
library-cli-cursor-invalid = Use the JSON cursor returned by Library; retain search, filter and size.
library-common-diagnostic-scroll = Up/Down Scroll | F5 Inspect the same UUID | Esc Back

library-gui-archive-empty = Completed downloads will appear here.

library-gui-history-empty = No downloads in your history yet.
