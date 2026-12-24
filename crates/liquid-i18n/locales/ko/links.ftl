## Links. Missing translations use the English catalog.

links-common-conflict = 일괄 작업이 변경되었습니다. 초안을 유지한 채 리비전을 새로 고친 후 다시 확인하세요. ({ $code })

links-common-invalid-batch = 이름, 폴더, 목록을 확인하세요. 최대 64 KiB이며 빈 줄을 빼고 128줄까지 가능합니다. ({ $code })

links-common-invalid-url = 인증 정보가 없는 HTTP 또는 HTTPS 직접 링크를 입력하세요. 접수하기 전에 해당 행을 확인하세요. ({ $code })

links-common-invalid-edit = 편집 내용을 적용할 수 없습니다. 일괄 작업을 새로 고친 후 대기 중인 행을 확인하세요. ({ $code })

links-common-unavailable = 이 일괄 작업은 더 이상 사용할 수 없습니다. 목록을 새로 고치세요. 접수된 작업은 유지됩니다. ({ $code })

links-common-capacity = 일괄 작업 또는 보관할 수 있는 요청 수가 한도에 도달했습니다. 새로 만들기 전에 저장된 일괄 작업을 확인하세요. ({ $code })

links-common-entry-accepted = 이 행에는 이미 접수된 작업이 있습니다. 해당 작업을 열어 제어하세요. 원래 수집 내용은 유지됩니다. ({ $code })

links-common-empty-selection = 일괄 작업을 접수하기 전에 대기 중인 행을 하나 이상 선택하세요. ({ $code })

links-common-destination-conflict = 여러 항목의 저장 위치가 같습니다. 한 항목의 이름을 바꾸거나 선택을 해제하세요. 기존 파일은 덮어쓰지 않습니다. ({ $code })

links-common-reference = 접수된 참조를 확인할 수 없습니다. 대체 작업을 만들지 말고 일괄 작업을 새로 고치세요. ({ $code })

links-common-queue-unavailable = 이 대기열은 더 이상 사용할 수 없습니다. 다른 대기열을 선택하고 적용하기 전에 설정을 확인하세요. ({ $code })

links-common-input-selection = UTF-8 텍스트 파일을 1~8개 선택하세요.

links-common-input-path = 경로가 더 짧은 파일을 선택하세요(최대 4096바이트).

links-common-input-regular = 일반 파일을 선택하세요. 폴더, 심볼릭 링크, 장치, 파이프는 가져올 수 없습니다.

links-common-input-size = 입력이 64 KiB를 초과합니다. 파일이나 선택 항목을 나눠 주세요.

links-common-input-utf8 = 목록을 UTF-8 텍스트로 저장하세요. 맨 앞의 BOM은 허용됩니다.

links-common-input-controls = 한 줄에 링크 하나를 입력하세요. 제어 문자는 CR과 LF만 허용됩니다.

links-common-input-lines = 빈 줄을 제외하고 128줄을 초과합니다. 목록을 나눠 주세요.

links-common-input-empty = 링크가 있는 줄이 없습니다. 다른 목록을 선택하세요.

links-common-input-read = 입력이 바뀌지 않은 상태로 끝까지 읽을 수 없습니다. 접근 권한을 확인한 후 다시 시도하세요.

links-common-input-cancelled = 가져오기를 취소했습니다.

links-common-input-busy = 이전 가져오기를 마무리하는 중입니다. 완료된 후 다음 가져오기를 시작하세요.

links-common-input-file = 파일 { $index }: { $message }

links-common-status-accepted = 대기열에 저장됨

links-common-status-started = 시작 요청 접수됨

links-common-status-already-accepted = 이미 접수됨

links-common-status-rejected = 거부됨

links-common-duplicate-url = 입력 URL 문자열 일치

links-common-duplicate-destination = 저장 위치 일치

links-common-duplicate-entry = 행 { $id }

links-common-duplicate-job = 작업 { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    공개 메시지: { $message }
    복구 방법: { $action }
    { $notice }

links-common-diagnostic-abbreviated = 공개 진단은 축약되었으며 비공개 기록은 보존됩니다.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = 일괄 작업 옵션을 변경하려면 --queue를 지정하세요.

links-cli-invalid-directory = 유효하지 않은 폴더입니다.

links-cli-directory-choice = --directory 또는 --inherit-directory를 지정하세요.

links-cli-directory-required = --directory를 지정하세요.

links-cli-input-worker = 한도 내에서 입력을 읽을 수 없습니다. 접근 권한을 확인한 후 다시 시도하세요.

links-cli-edit-required = --output 또는 --url을 지정하세요.

links-cli-list-empty = 일괄 작업이 없습니다. links create를 사용하거나 TUI의 링크를 여세요.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = 일괄 작업 상태: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = 폴더: { $path }

links-cli-retired = 제거된 접수 기록: { $id } r{ $revision }. 원래 수집 내용은 보존되며 현재 작업은 없습니다.

links-cli-pending-options-only = 현재 일괄 설정은 대기 중인 항목에만 해당합니다. 작업에 이전에 적용된 설정은 알 수 없습니다.

links-cli-pending-queue = 대기 중인 행에 적용된 대기열: { $queue } / { $priority }

links-cli-origins = 정책: { $policy }, 폴더: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = 크기를 알 수 없음

links-cli-size = 확인된 크기(바이트): { $bytes }

links-cli-job = 접수된 작업: { $id }

links-cli-current = 현재 작업: { $id } r{ $revision } / { $state }

links-cli-current-options = 현재 설정: { $mode } / { $streams } / { $rate }

links-cli-current-queue = 현재 대기열: { $queue } / { $priority }

links-cli-current-unavailable = 현재 설정을 가져올 수 없습니다. 원래 수집 내용으로는 확인할 수 없습니다.

links-cli-result = 행 { $id }: { $status }

links-cli-removed = 일괄 작업을 제거했습니다. 작업과 파일은 보존됩니다: { $id }

links-cli-capture-path = 수집 당시 저장 위치: { $path }

links-cli-current-path = 현재 저장 위치: { $path }

links-cli-pending-path = 대기 중인 행의 저장 위치: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = 한 줄에 링크 하나를 입력하세요. 붙여넣기만으로 다운로드가 시작되지는 않습니다.

links-gui-package-name = 일괄 작업 이름

links-gui-existing-destination-directory = 기존 저장 폴더

links-gui-utf-8-file-path = UTF-8 파일 경로

links-gui-leave-empty-to-keep-the-private-link = 비공개 링크를 유지하려면 비워 두세요

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = 일괄 작업에는 NUL 문자가 없는 텍스트를 최대 64 KiB까지 입력할 수 있습니다. 입력을 줄여 주세요.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = 검토할 일괄 작업을 준비했습니다. 다운로드는 시작되지 않았습니다.

links-gui-review-changes-saved = 검토한 변경 사항을 저장했습니다.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = 대기 중인 항목의 설정을 저장했습니다. 접수된 작업은 기존 설정을 유지합니다.

links-gui-batch-restored-from-the-daemon = 데몬에서 일괄 작업을 복원했습니다.

links-gui-batch-removed-jobs-and-files-are-kept = 일괄 작업을 제거했습니다. 작업과 파일은 보존됩니다.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = 데몬에서 예상한 검토 내용을 반환하지 않았습니다. 일괄 작업을 다시 불러오세요.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = 가져오기 전에 현재 작업이 끝나기를 기다리거나 편집 내용을 저장 또는 취소하세요. 수집 내용은 유지됩니다.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = 링크가 있는 UTF-8 파일을 8개까지 선택하세요. 아직 읽은 파일이 없습니다.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = 백그라운드에서 파일을 읽는 중입니다. 가져오기는 텍스트만 준비하며 일괄 작업을 검토할 때 저장합니다.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = UTF-8 링크 목록 또는 Metalink 4 파일의 경로를 입력하세요.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = 가져오기 전에 일괄 작업 옵션을 확인하거나 취소하세요. 수집 내용은 유지됩니다.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = 가져오기 전에 항목 편집 내용을 저장하거나 취소하세요. 수집 내용은 유지됩니다.

links-gui-import-utf-8-link-files = UTF-8 링크 파일 가져오기

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = 파일 선택 창을 열 수 없습니다. ‘경로 입력’으로 파일을 불러오세요.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = 가져오기를 취소했습니다. 수집 내용은 편집할 수 있습니다. 시스템이 파일 읽기를 마칠 때까지 다음 가져오기를 기다리세요.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = 읽는 동안 수집 내용이 변경되었습니다. 편집 내용은 보존되었습니다. 다시 가져와서 확인하세요.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = 다른 일괄 작업을 붙이기 전에 요청을 마치거나 현재 편집 내용을 저장 또는 취소하세요. 이전 수집 내용은 유지됩니다.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = 기존 수집 내용의 대기열, 상속 설정 또는 정책이 달라 그대로 유지했습니다. 새 텍스트는 저장되지 않았습니다. 기존 내용을 검토하거나 비운 후 추가 옵션을 지정해 링크를 다시 복사하여 붙여넣으세요.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = 붙여넣은 내용을 검토할 수 있습니다. 개별 다운로드 양식은 유지됩니다.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = 합친 수집 내용이 64 KiB를 넘습니다. 이전 입력을 보존했습니다. 링크에서 텍스트를 줄이거나 바꾸세요.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = 항목에 저장하지 않은 변경 사항이 있습니다. 나가기 전에 저장하거나 취소하세요.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = 링크, 일괄 작업 이름, 기존 폴더를 입력하세요. 텍스트는 최대 64 KiB까지 입력할 수 있습니다.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = 대기 중인 항목이 없거나 일괄 작업의 식별 정보가 바뀌었습니다. 편집한 선택은 유지되며 변경 사항은 적용되지 않았습니다.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = 로컬 선택을 유지했습니다. 검토하면 데몬에 값이 확정됩니다. 다운로드는 아직 시작되지 않았습니다.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = 선택 중에 일괄 작업이 변경되었습니다. 다시 열어 검토하세요. 설정은 적용되지 않았습니다.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = 다시 설정할 대기열로 ‘일반’ 또는 다른 대기열을 선택하세요. 이전 검토 내용은 유지됩니다.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = 확인 내용이 현재 일괄 작업과 다르거나 대기 중인 항목이 없습니다. 다시 검토하세요.

links-gui-save-or-discard-the-edit-before-changing-entries = 다른 항목으로 이동하기 전에 편집 내용을 저장하거나 취소하세요.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = 구분자가 없는 파일 이름과 기존 폴더를 입력하세요. 데몬이 저장 위치를 확인합니다.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = 일괄 작업을 접수하기 전에 항목 편집 내용을 저장하거나 취소하세요.

links-gui-save-or-discard-the-edit-before-removing-the-batch = 일괄 작업을 제거하기 전에 편집 내용을 저장하거나 취소하세요.

links-gui-custom-policy-for-pending-entries = 대기 중인 항목에 적용할 사용자 지정 정책

links-gui-stream-ceiling-1-64 = 최대 스트림 수(1~64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = 전송 속도(바이트/초, 비워 두거나 0이면 개별 제한 없음)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = 사용자 지정 정책이 완성되지 않았거나 유효하지 않습니다. 확인하기 전에 입력값을 수정하세요.

links-gui-custom-policy = 사용자 지정 정책

links-gui-confirm-pending-entry-options = 대기 중인 항목의 옵션 확인

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = 다른 클라이언트에서 이 일괄 작업을 변경했습니다. 이전 설정을 유지하고 검토 내용을 다시 불러와 선택하세요. 이번 확인은 적용되지 않습니다.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = 개별 설정한 폴더를 포함해 대기 중인 모든 항목의 폴더를 교체합니다. 파일 이름은 유지되며 접수된 항목과 해당 파일도 유지됩니다.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = 모든 행의 저장 위치와 그 출처를 유지합니다. 대기 중인 항목의 대기열, 우선순위, 정책만 바뀝니다.

links-gui-no-directory-choose-again = 폴더가 없습니다. 다시 선택하세요

links-gui-keep-previous-options = 이전 설정 유지

links-gui-refresh-revision-preview-keep-fields = 입력값을 유지하고 리비전과 미리 보기 새로 고침

links-gui-import-files = 파일 가져오기…

links-gui-enter-path = 경로 입력

links-gui-append-to-capture = 수집 내용에 추가

links-gui-replace-capture = 수집 내용 바꾸기

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = UTF-8 링크 목록 또는 Metalink 4 문서 하나를 가져옵니다. 한도는 64 KiB, 128개 항목입니다.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = 읽기에 성공하면 수집된 텍스트를 교체합니다. 취소하거나 오류가 발생하면 이전 텍스트를 유지합니다.

links-gui-link-file = 링크 파일

links-gui-load-file = 파일 불러오기

links-gui-no-directory = 폴더 없음

links-gui-destination-directory = 저장 폴더

links-gui-prepare-a-batch = 일괄 작업 준비

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = 한 줄에 링크 하나씩 붙여넣으세요. 최대 128개 항목, 64 KiB입니다. 검토하면 다운로드를 시작하지 않고 초안을 저장합니다. 크기는 아직 알 수 없습니다.

links-gui-package = 일괄 작업

links-gui-batch-links-one-per-line = 일괄 작업 링크(한 줄에 하나씩)

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = 붙여넣을 텍스트가 64 KiB를 넘거나 NUL이 포함되어 있습니다. 아무것도 삽입하지 않았습니다. 텍스트를 줄여 주세요.

links-gui-review-batch = 일괄 작업 검토

links-gui-batch-queue-and-inheritance = 일괄 작업의 대기열과 상속 설정…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = 대기열, 전송 설정 또는 전체 기본값이 변경되었습니다. 미리 보기를 다시 요청하세요. 텍스트, 이름, 폴더, 재시도 키는 유지됩니다.

links-gui-saved-batches = 저장된 일괄 작업

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = 준비한 일괄 작업은 이곳에 표시되며 이 프로필의 어느 클라이언트에서나 다시 열 수 있습니다.

links-gui-reopen = 다시 열기

links-gui-record-not-observed-reload = 기록을 확인하지 못했습니다. 다시 불러오세요

links-gui-unknown-size = 크기 알 수 없음

links-gui-edit = 편집

links-gui-batch-entries = 일괄 작업 항목

links-gui-edit-selected-entry = 선택한 항목 편집

links-gui-back-to-entries = 항목으로 돌아가기

links-gui-invalid-origin-correct-this-entry-s-link = 출처가 올바르지 않습니다. 이 항목의 링크를 수정하세요.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = 문자열이 일치하지만 내용은 다를 수 있습니다. 저장 위치를 달리해 두 항목을 모두 유지할 수 있습니다. 자동으로 제외하는 항목은 없습니다.

links-gui-replace-link-optional = 링크 교체(선택 사항)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = 비공개 링크를 유지하려면 비워 두세요. 새 링크는 데몬이 검증합니다. 여기에는 현재 출처만 표시됩니다.

links-gui-save-entry-changes = 항목 변경 사항 저장

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = 저장하지 않은 변경 사항이 있습니다. 일괄 작업을 접수할 때는 저장된 검토 내용만 사용합니다.

links-gui-discard-local-edit = 로컬 편집 취소

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = 작업 기록이 제거되었습니다. 필드에는 일괄 작업에 저장된 원래 수집 내용을 표시합니다. 파일은 유지됩니다. 이 접수증은 작업을 시작하거나 복구하지 않습니다.

links-gui-view-receipt-in-library = 라이브러리에서 접수증 보기

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = 이 항목에는 이미 작업이 있습니다. 일괄 작업의 검토 내용을 변경해도 파일이 변경되거나 복제되지는 않습니다.

links-gui-open-job-in-downloads = 다운로드에서 작업 열기

links-gui-job-record = 작업 기록

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = UUID로 작업을 확인하거나 일괄 작업을 다시 불러와 현재 기록을 확인하세요. 수집 내용은 유지되며 새 다운로드는 시작되지 않습니다.

links-gui-batches-new = 일괄 작업 목록 / 새로 만들기

links-gui-save-or-discard-the-edit-before-returning-to-batches = 일괄 작업 목록으로 돌아가기 전에 편집 내용을 저장하거나 취소하세요.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = 이 옵션은 저장되었습니다. 대기열을 편집해도 일괄 작업은 바뀌지 않습니다. 다시 설정하면 대기 중인 항목에만 새 리비전이 적용됩니다.

links-gui-select-all = 모두 선택

links-gui-deselect-all = 모두 선택 해제

links-gui-remove-batch = 일괄 작업 제거…

links-gui-reconfigure-pending-queue-and-options = 대기 중인 항목의 대기열과 옵션 다시 설정…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = 다른 클라이언트에서 일괄 작업을 변경했습니다. 로컬 편집 내용은 유지됩니다. 다시 불러오면 해당 필드가 최신 검토 내용으로 교체됩니다.

links-gui-confirm-remove-this-batch = 이 일괄 작업 제거 확인

links-gui-keep-batch = 일괄 작업 유지

links-gui-save-selected-in-queue = 선택한 항목을 대기열에 저장

links-gui-add-and-start-selected = 선택한 항목 추가 및 시작

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = 저장하면 새 항목을 시작하지 않고 보관합니다. ‘추가 및 시작’은 해당 항목이 이미 접수되어 보류 중인 경우에도 시작합니다. 그 밖의 접수된 작업은 다시 시작하지 않습니다.

links-gui-links-and-batches = 링크와 일괄 작업

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = 데몬의 확인을 기다리는 중입니다. 요청이 보존되었으므로 다른 작업을 보내지 말고 기다리세요.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = 로컬에서 읽는 중입니다. 다운로드로 이동해 작업을 제어할 수 있습니다. 완료될 때까지 수집 내용은 유지됩니다.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = 시스템에서 취소한 읽기를 마무리하는 중입니다. 수집 내용은 편집할 수 있습니다. 읽기가 끝나면 다시 가져올 수 있습니다.

links-gui-cancel-read = 읽기 취소

links-gui-retry-the-same-request = 동일한 요청 다시 시도

links-gui-pending-entry-options = 대기 중인 항목의 옵션

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = 일반 · 대기 중인 항목에 명시적으로 저장한 설정입니다. 이미 접수된 작업의 과거 설정은 확인할 수 없습니다

links-gui-review-updated = 검토 내용을 새로 고쳤습니다.

links-gui-included = 포함

links-gui-excluded = 제외

links-gui-included-2 = 포함됨

links-gui-include = 포함하기

links-gui-captured-file-name = 수집한 파일 이름

links-gui-file-name = 파일 이름

links-gui-captured-directory = 수집 당시 폴더

links-gui-this-entry-s-directory = 이 항목의 폴더

links-gui-discard-edit-and-reload = 편집 취소 후 다시 불러오기

links-gui-reload-review = 검토 내용 다시 불러오기

links-gui-import-complete = { $files ->
       *[other] 파일 { $files }개를 가져왔습니다. 텍스트를 확인한 후 ‘일괄 작업 검토’를 선택하세요. 다운로드는 시작되지 않았습니다.
    }

links-gui-submission-summary = 새로 접수: { $accepted } · 시작: { $started } · 이미 접수: { $existing } · 수정 필요: { $rejected }

links-gui-no-own-cap-aggregate = 개별 제한 없음. 합산 한도는 적용됩니다

links-gui-policy-summary = { $mode } · 최대 스트림 { $streams }개 · { $rate }

links-gui-retired-receipt = 제거된 기록 · { $id } · r{ $previous } → r{ $revision } · 접수증 { $sequence }

links-gui-job-details = 작업 기록 r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = 대기 중인 항목 설정 · { $queue } · 대기 중인 항목 리비전 r{ $revision } · { $priority } · { $origin } · { $policy } · 폴더: { $directory }

links-gui-retired-provenance = { $receipt } · 수집한 링크와 저장 위치는 유지됩니다. 이전에 적용한 대기열과 정책은 확인할 수 없습니다.

links-gui-unobserved-provenance = UUID { $id } · 수집한 링크와 저장 위치는 유지됩니다. 현재 기록이 없어 적용된 대기열과 정책은 검증할 수 없습니다. UUID를 확인하거나 다시 불러오세요.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · 정책: { $policy } · 저장 위치: { $directory }

links-gui-reconfigure-title = 일괄 작업 ‘{ $name }’ r{ $revision } 다시 설정

links-gui-configure-scope = 선택 여부와 관계없이 대기 중인 { $pending }개 항목에 적용합니다. 이미 접수된 { $accepted }개 항목의 작업과 옵션은 유지됩니다.

links-gui-new-directory-value = 새 폴더: { $directory }

links-gui-apply-pending = 대기 중인 항목 { $pending }개에 적용

links-gui-inherited-directory-value = 대기열에서 상속한 디렉터리: { $directory }

links-gui-batch-counts = 항목 { $entries }개 · 수락됨 { $accepted }개

links-gui-reopen-name = 일괄 작업 { $name } 다시 열기

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = { $id }행 포함 여부 전환

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = 항목 { $id }

links-gui-captured-origin-value = 가져올 때의 출처: { $origin }

links-gui-origin-value = 출처: { $origin }

links-gui-selected-count = { $total }개 중 { $selected }개 선택 · 필요한 전체 용량 알 수 없음

links-gui-remove-title = 일괄 작업 «{ $name }» 삭제

links-gui-remove-consequence = 수락된 작업 { $accepted }개는 유지됩니다. 일괄 작업의 기록만 삭제되며 작업과 파일은 보존됩니다.

links-gui-observation-unavailable = 링크의 현재 상태를 읽지 못했습니다. 로컬에 가져온 내용은 유지됩니다. 변경 사항을 검토하거나 적용하기 전에 데몬에서 유효한 응답을 받을 때까지 기다리세요.

links-gui-observation-last-known = 마지막으로 확인한 일괄 작업과 대기열을 표시합니다. 가져온 내용과 편집 사항은 유지됩니다. 변경 사항을 적용하기 전에 데몬에서 최신 상태를 받을 때까지 기다리세요.

links-tui-the-capture-changed-loaded-text-was-not = 가져올 내용이 바뀌어 읽은 텍스트를 적용하지 않았습니다. 다시 가져오세요.

links-tui-tab-action-arrows-space-change-enter-apply = Tab 동작 | 방향키/Space 변경
    Enter 적용 | Esc 뒤로

links-tui-reading-esc-cancel-d-downloads-ctrl-c = 읽는 중. Esc 취소 | d 다운로드
    Ctrl+C 종료

links-tui-waiting-esc-downloads-ctrl-c-quit = 기다리는 중. Esc 다운로드 | Ctrl+C 종료

links-tui-f2-esc-back-up-down-scroll = F2/Esc 뒤로 · ↑↓ 스크롤

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑↓/PageUp/PageDown 스크롤
    j 작업 | Esc/Enter 뒤로

links-tui-g-confirm-pending-options-esc-enter-back = g 대기 중인 옵션 확인
    Esc/Enter 적용하지 않고 뒤로

links-tui-n-new-f-import-enter-open-d = n 새로 만들기 | f 가져오기 | Enter 열기
    d 다운로드

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter 필드 | Ctrl+G 대기열
    Ctrl+O 정책  F2 출처  Esc 일괄 작업

links-tui-tab-action-enter-line-button-esc-back = Tab 동작 | Enter 행/버튼
    Esc 뒤로 | Ctrl+U 경로 지우기

links-tui-space-mark-all-none-e-edit-v = Space 표시  */- 전체/해제  e 편집  v 옵션
    Ctrl+G 대기열  Ctrl+O 정책  f 가져오기
    h 저장  i 시작  j 작업  x 삭제  H 라이브러리

links-tui-tab-field-enter-apply-blank-url-keeps = Tab 필드 | Enter 적용 | URL이 비어 있으면 유지 | Esc 뒤로

links-tui-h-confirm-save-esc-back = h 저장 확인 | Esc 뒤로

links-tui-i-confirm-start-esc-back = i 시작 확인 | Esc 뒤로

links-tui-x-confirm-remove-batch-only-esc-back = x 일괄 작업만 삭제 확인 | Esc 뒤로

links-tui-capture-values-and-sources = 가져온 값과 출처

links-tui-last-preview-draft-changed = 마지막 미리보기입니다. 초안이 변경되었습니다.

links-tui-no-daemon-values-ctrl-g-previews = 데몬에서 받은 값이 없습니다. Ctrl+G로 미리 보세요.

links-tui-0-no-job-cap-global-host-caps = 0은 작업 자체의 제한을 해제합니다. 전체, 호스트 및 대기열 제한은 계속 적용됩니다.

links-tui-all-pending-including-edited-paths-names-kept = 편집한 경로를 포함한 모든 대기 항목이 대상입니다.
    파일 이름과 이미 수락한 항목은 유지됩니다.
    대기 항목의 디렉터리를 대기열 디렉터리로 바꿉니다.

links-tui-options-of-all-pending-entries-only-each = 모든 대기 항목의 옵션만 변경합니다.
    각 대상과 그 출처는 유지됩니다.
    수락된 항목과 작업도 유지됩니다.

links-tui-applied-queue = 적용된 대기열

links-tui-priority = 우선순위

links-tui-policy = 정책

links-tui-directory = 디렉터리

links-tui-captured-destination = 가져올 때의 저장 위치

links-tui-captured-origin = 가져올 때의 출처

links-tui-previous-applied-options-are-not-verifiable-from = 가져온 내용으로는 이전에 적용된 옵션을 확인할 수 없습니다. 현재 일괄 작업 구성은 대기 중인 항목에만 해당합니다.

links-tui-retired-acceptance = 삭제된 수락 기록

links-tui-original-capture-data-not-current-job-options = 처음 가져온 기록이며 현재 작업 옵션은 포함되지 않습니다. 이 항목은 수락된 상태로 유지되며 새 다운로드를 만들지 않습니다.

links-tui-accepted-actual-job-options-j-opens-effective = 수락된 항목의 실제 작업 옵션입니다. j로 적용 중인 작업 정책을 엽니다.

links-tui-refresh-batch-or-press-j-to-inspect = 일괄 작업을 새로 고치거나 j로 같은 UUID를 확인하세요. 이 항목은 수락된 상태로 유지됩니다.

links-tui-links-one-per-line-64kib = 링크는 한 줄에 하나씩, 최대 64 KiB

links-tui-inherited-directory-field-unused = 상속된 디렉터리(이 필드는 사용하지 않음)

links-tui-package-batch = 일괄 작업

links-tui-create-review-no-transfer = [ 검토용으로 생성 · 전송 안 함 ]

links-tui-import-files = [ 파일 가져오기… ]

links-tui-utf-8-files-up-to8-one-per = 링크 목록, Metalink 4

links-tui-reading-files-capture-is-kept = 파일을 읽는 중입니다. 가져온 내용은 유지됩니다.

links-tui-esc-cancel-read = [ Esc 읽기 취소 ]

links-tui-d-downloads-read-in-background = d 다운로드로 이동. 읽기는 백그라운드에서 계속됩니다.

links-tui-no-batches-n-new-or-paste-links = 일괄 작업이 없습니다. n으로 새로 만들거나 링크를 붙여 넣으세요.
    시작하기 전에 검토하세요.

links-tui-batch = 일괄 작업

links-tui-selected = 선택됨

links-tui-full-destination-name = 전체 저장 경로와 파일 이름

links-tui-new-url-blank-keeps = 새 URL(비워 두면 유지)

links-tui-stored-url-stays-private-change-destination-to = 저장된 URL은 비공개로 유지됩니다.
    둘 다 보관하려면 저장 위치를 바꾸세요.

links-tui-apply-revision = [ 리비전 적용 ]

links-tui-remove-batch-only = 일괄 작업만 삭제

links-tui-save-selected = 선택 항목 저장

links-tui-start-selected = 선택 항목 시작

links-tui-jobs-and-files-are-preserved = 작업과 파일은 유지됩니다.

links-tui-duplicates-are-literal-evidence-not-identity-go = 중복 표시는 문자열의 일치만 나타내며 내용이 같다는 보장은 아닙니다. 둘 다 보관하려면 돌아가서 각각 다른 저장 위치를 지정하세요. 거부 결과는 행별로 표시되며 크기는 알 수 없습니다.

links-tui-size-unknown = 크기 알 수 없음

links-tui-retired = 삭제됨

links-tui-error = 오류

links-tui-reload = 다시 불러오기

links-tui-warning = 경고

links-tui-ready = 준비됨

links-tui-retired-acceptance-original-capture = 삭제된 수락 기록 · 처음 가져온 내용

links-tui-policy-prepared = 정책을 로컬에서 준비했습니다. Ctrl+G로 대기열과 적용 범위를 검토하세요.

links-tui-pending-capture = 링크 작업의 확인을 기다리세요. 가져온 내용은 유지됩니다.

links-tui-invalid-paste = 붙여 넣은 내용이 잘못되었거나 64 KiB를 초과했습니다. 가져온 내용은 유지됩니다. 목록을 나누거나 제어 문자를 제거하세요.

links-tui-invalid-input = 입력이 잘못되었거나 너무 큽니다. 해당 필드를 수정하세요. 초안은 유지됩니다.

links-tui-no-pending-config = 설정할 대기 항목이 없습니다. 수락된 작업의 옵션은 유지됩니다.

links-tui-no-pending-options = 대기 중인 항목이 없습니다. j로 각 작업의 옵션을 엽니다.

links-tui-recipe-preview = Ctrl+G로 설정을 미리 보고 수락한 뒤 일괄 작업을 만드세요.

links-tui-incomplete-response = 일괄 작업 응답이 불완전합니다. 초안을 유지하고 다시 시도하기 전에 같은 요청을 확인하세요.

links-tui-batch-removed = 일괄 작업을 삭제했습니다. 작업과 파일은 유지됩니다.

links-tui-retry-notice = 필요하면 같은 동작을 반복하세요. 키와 리비전은 유지됩니다.

links-tui-read-cancelled = 읽기를 취소했습니다. 가져온 내용은 유지됩니다.

links-tui-technical-error = 저장 위치를 준비할 수 없습니다. 경로를 확인하세요. 초안은 유지됩니다. 기술 세부 정보(일부 생략 가능): { $detail }

links-tui-imported-count = { $files ->
        [one] 파일 { $files }개를 불러왔습니다. 만들기 전에 검토하세요. 다운로드는 시작되지 않았습니다.
       *[other] 파일 { $files }개를 불러왔습니다. 만들기 전에 검토하세요. 다운로드는 시작되지 않았습니다.
    }

links-tui-submission-counts = 수락: { $accepted } · 시작: { $started } · 거부: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = 전체 기준 리비전 r{ $revision }

links-tui-queue-stamp = 대기열 { $id } r{ $revision }

links-tui-identity = { $name }
    { $id }
    r{ $revision }

links-tui-queue-pending = { $name } r{ $revision } | 대기 { $pending }개

links-tui-entry-identity = 일괄 작업 { $id } r{ $revision } / 항목 { $entry }

links-tui-job-id = 작업: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = 대기열 스냅샷 r{ $revision }: { $policy }

links-tui-queue-creation = 만들 때의 대기열: { $name } r{ $revision }

links-tui-append-capture = [ 가져온 내용에 추가 ]

links-tui-replace-capture = [ 가져온 내용 바꾸기 ]

links-tui-back-without-reading = [ 읽지 않고 뒤로 ]

links-tui-jobs = 작업

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows }개 행 선택
    경고 { $warnings }개
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = 공개 진단 메시지:

links-tui-public-diagnostic-action = 공개 진단 조치:

links-tui-public-diagnostic-abbreviated = 공개 진단은 이미 축약되어 있습니다. 비공개 기록은 유지됩니다.

links-package-title = 패키지

links-package-none = 패키지 없음

links-package-legacy = 수락 시 기록된 패키지 없음

links-package-create = 패키지 만들기

links-package-rename = 패키지 이름 바꾸기

links-package-assign = 행 할당

links-package-remove = 빈 패키지 삭제

links-package-unconfirmed = 편집 사항 적용을 확인하지 못했습니다. 다음 동작을 결정하기 전에 일괄 작업과 패키지를 확인하세요. 편집 사항은 다시 전송되지 않습니다.

links-package-scope = { $action } · 일괄 작업 { $batch }, 리비전 { $revision } · 행: { $rows }

links-package-label = { $name }(ID { $id })

links-package-row-accepted = { $row }행 · 수락됨: { $label }

links-package-row-pending = { $row }행 · 대기 중: { $label }

links-package-heading = 일괄 작업 { $batch }의 패키지 · 리비전 { $revision }

links-package-no-origin = 작업 { $id }: 원래 일괄 작업에 대한 기록이 없습니다.

links-package-origin = 작업 { $id } · 일괄 작업 { $batch }의 { $row }행에서 수락됨 · { $label }

links-package-invalid-name = [{ $code }] 제어 문자나 앞뒤 공백 없이 UTF-8 기준 1~128바이트의 이름을 입력하세요.

links-package-capacity = [{ $code }] 이 일괄 작업에는 이미 패키지가 16개 있습니다. 새로 만들기 전에 사용하지 않는 패키지를 삭제하세요.

links-package-not-found = [{ $code }] 이 일괄 작업에 해당 패키지가 없습니다. 현재 패키지 ID를 확인하세요.

links-package-invalid-rows = [{ $code }] 이 일괄 작업에서 중복되지 않는 대기 행 ID를 1~128개 지정하세요.

links-package-entry-accepted = [{ $code }] 수락된 행은 원래 패키지를 유지합니다. 편집 대상에서 해당 행을 제외하세요.

links-package-not-empty = [{ $code }] 패키지를 삭제하기 전에 대기 중인 행을 다른 곳으로 옮기세요.

links-package-group = { $label } · 선택 { $selected }개 · 대기 { $pending }개 · 수락 { $accepted }개

links-package-space = { $unknown ->
        [0] 선택한 대기 행 · 합계 { $bytes }바이트 · 크기 미상 0개.
       *[other] 선택한 대기 행 · 확인된 크기 소계 { $bytes }바이트 · 크기 미상 { $unknown }개 · 전체 크기 알 수 없음.
    }

links-package-all-selected = 모든 패키지에서 선택한 항목: { $count }개. 그룹으로 묶어도 전송 순서는 바뀌지 않습니다.

links-package-tui-open = P 패키지

links-package-tui-keys = ←→ 그룹 · ↑↓ 행 · Space 표시 · N 만들기 · R 이름 바꾸기 · A 할당 · D 삭제 · F5 새로 고침 · Esc 뒤로

links-package-tui-name-keys = Enter 검토 · Esc 뒤로

links-package-tui-confirm-keys = Y 적용 · PgUp/PgDn 스크롤 · Esc 뒤로. 충돌이나 미확인 편집이 있으면 F5로 새로 고친 후 Enter로 새 리비전을 검토하세요.

links-package-tui-origin = F8 출처

links-package-tui-origin-keys = F5 새로 고침 · ↑↓ 스크롤 · Esc 뒤로

links-package-cli-help = 한 일괄 작업의 패키지를 확인하거나 편집합니다. 편집하려면 확인한 일괄 작업 리비전이 필요합니다.

links-package-cli-list = 지정한 일괄 작업 리비전과 정확히 일치하는 패키지와 행을 표시합니다.

links-package-cli-origin = 작업에 기록된 원래 일괄 작업을 확인합니다.

links-package-cli-name = 패키지 이름은 UTF-8 기준 1~128바이트이며 앞뒤 공백은 허용되지 않습니다.

links-package-cli-rows = 대기 중인 행 ID를 쉼표 또는 공백으로 구분해 지정합니다.

links-package-cli-revision = 확인한 일괄 작업 리비전을 사용합니다. 충돌이 발생하면 변경 내용을 검토해야 합니다.

links-package-cli-none = 지정한 행에 대해서만 패키지 할당을 해제합니다.

links-package-cli-package = 이 일괄 작업에 속한 패키지의 양수 ID입니다.

links-package-cli-reread = 패키지와 일괄 작업의 조회 결과가 서로 다른 리비전을 가리킵니다. 일괄 작업을 다시 확인하세요.

links-package-refresh = 패키지 새로 고침

links-package-back = 뒤로

links-package-confirm = 편집 확인

links-package-name = 패키지 이름

links-package-mark-row = 행 표시 또는 표시 해제

links-package-inspect-origin = 원래 일괄 작업 확인

links-package-pending = 확인 대기 중…

links-package-review = 패키지 편집 내용 검토

links-package-detail-stale = 일괄 작업이 변경되었습니다. 적용하기 전에 패키지를 새로 고치고 초안을 검토하세요.

links-package-marks = 표시한 행: { $rows }

links-package-prev = 이전 그룹

links-package-next = 다음 그룹

links-gui-drop-occupied = 현재 편집이나 대기 중인 작업을 마치거나 닫은 뒤 링크를 다시 놓으세요. 현재 위치와 가져온 내용은 유지되었습니다.

links-gui-drop-line = 놓은 링크의 { $line }번째 줄이 자격 증명 없는 유효한 HTTP(S) URL이 아니거나 8192바이트를 초과했습니다. 아무것도 추가하지 않았습니다.

links-gui-drop-invalid = 자격 증명이 없는 HTTP(S) 링크를 하나 이상 놓으세요. 아무것도 추가하지 않았습니다.

links-gui-drop-read-failed = 놓은 데이터를 읽을 수 없습니다. 초안은 유지되었습니다. 링크를 다시 놓거나 복사한 후 링크 화면에 붙여 넣으세요.

links-gui-drop-limit = 가져올 내용이 링크 128개 또는 64 KiB를 초과합니다. 목록을 줄인 후 다시 놓으세요. 아무것도 추가하지 않았습니다.

links-gui-drop-controls = 기존에 가져온 내용에 제어 문자가 있습니다. 링크를 놓기 전에 내용을 편집하세요. 아무것도 추가하지 않았습니다.

links-gui-drop-prepared = 놓은 링크를 가져온 내용에 추가했습니다. 일괄 작업을 저장하기 전에 목록을 검토하세요.

links-gui-drop-dismiss = 닫기

clipboard-title = 클립보드

clipboard-watch = 복사한 링크 감시(F9)

clipboard-suspend = 클립보드 감시 중 · 중지(F9)

clipboard-https = HTTPS만

clipboard-review = 복사한 링크를 초안에 추가

clipboard-added = 복사한 링크를 초안에 추가했습니다. 저장하기 전에 검토하세요.

clipboard-unavailable = 이 세션에서는 감시할 수 없습니다. 링크를 초안에 붙여 넣으세요.

clipboard-starting = 클립보드 연결 중…

clipboard-finish-editor = 현재 편집 또는 작업을 마친 뒤 복사한 링크를 초안에 추가하세요.

clipboard-tui-paste = F8 붙여 넣기
clipboard-tui-append = F8 추가
clipboard-tui-appended = 초안에 추가했습니다. 저장 전 검토하세요.
clipboard-tui-ssh = SSH에서는 클립보드를 쓸 수 없습니다.
clipboard-tui-reading = 클립보드 읽는 중…
clipboard-tui-paste-failed = 붙여 넣기 실패. 복사 내용을 확인하세요.
clipboard-tui-start = F9 복사한 링크 감시

clipboard-tui-unavailable = 직접 붙여 넣기 · F9 감시 재시도

clipboard-tui-starting = 클립보드 연결 중 · F9 중지

clipboard-tui-active = 클립보드 감시 중 · F9 중지

clipboard-tui-https = HTTPS, ? 및 # 제외 · Ctrl+T 필터

clipboard-tui-http = HTTP/HTTPS, ? 및 # 제외 · Ctrl+T 필터

clipboard-tui-review = Ctrl+Y 복사한 링크를 초안에 추가

clipboard-rule = 자격 증명, 쿼리, 프래그먼트가 없는 HTTP(S) 링크.

clipboard-stopping = 클립보드 감시를 중지하는 중…

clipboard-failed = 클립보드를 감시할 수 없습니다. 이 세션의 클립보드 권한을 확인한 뒤 다시 시도하거나 직접 붙여 넣으세요.

clipboard-tui-failed = 클립보드 오류 · F9 재시도 또는 붙여 넣기

clipboard-tui-permission = 권한을 확인하거나 붙여 넣기 · F9 재시도

clipboard-permission = 시스템 설정에서 Liquid가 클립보드를 읽도록 허용하거나 링크를 직접 붙여 넣으세요.

links-metalink-invalid = Metalink 4 문서에서 파일마다 경로 없는 파일 이름, 전체 파일의 SHA-256, HTTP(S) URL 1~5개가 필요합니다. ({ $code })

links-metalink-separate = 각 XML 문서는 비어 있는 입력란에 따로 가져오세요.

links-metalink-reference = Metalink SHA-256 { $hash } · 대체 URL { $count }개

links-xml-invalid = DTD가 없는 UTF-8 Metalink 4 문서 하나를 사용하세요. 한도는 64 KiB, XML 노드 4096개입니다. ({ $code })
