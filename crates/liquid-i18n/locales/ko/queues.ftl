## Queues. Missing translations use the English catalog.

queues-common-conflict = 선택 후 데이터가 바뀌었습니다. 초안을 유지하고 리비전이나 미리보기를 새로 고친 뒤 다시 확인하세요. ({ $code })

queues-common-unavailable = 이 대기열을 더 이상 사용할 수 없습니다. 목록을 새로 고치고 다른 대기열을 선택하세요. 작업과 파일은 유지됩니다. ({ $code })

queues-common-protected = General 대기열은 삭제할 수 없습니다. 편집하거나 다른 대기열을 만드세요. ({ $code })

queues-common-in-use = 작업 또는 대기 중인 행이 이 대기열을 사용합니다. 삭제하기 전에 작업을 옮기거나 대기 중인 일괄 작업의 대기열을 변경하세요. 파일은 유지됩니다. ({ $code })

queues-common-capacity = 활성 대기열이 한도인 32개에 도달했습니다. 사용하지 않는 대기열을 삭제하세요. General은 유지됩니다. ({ $code })

queues-common-history-capacity = 보존할 대기열 작업 의도가 한도인 4096개에 도달했습니다. 다른 프로필을 사용하세요. 기존 키는 유지됩니다. ({ $code })

queues-common-invalid = 이름이 1~128바이트인지, 작업 제한이 1~64인지, 디렉터리가 절대 경로인지 확인하세요. ({ $code })

queues-common-directory = 수락하기 전에 대상 디렉터리나 상속 설정을 확인하세요. ({ $code })

queues-common-intention-conflict = 이 키는 다른 매개변수에 해당합니다. 이전 작업 의도를 확인하거나 새 작업을 명시적으로 준비하세요. ({ $code })

queues-common-ambiguous = 전체 설정과 항목별 사용자 지정 설정이 함께 지정되었습니다. 한 가지 형식으로 옵션을 지정하세요. ({ $code })

queues-common-public-diagnostic = { $guidance }
    공개 메시지: { $message }
    복구 작업: { $action }
    { $notice }

queues-common-summary = { $id } r{ $revision } { $name } · 실행 중 { $active }/{ $limit } · 대기 { $waiting } · 보류 { $held } · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = 접수 우선순위: { $priority }, 동시 실행 작업 수 제한: { $limit }

queues-common-directory-intent = 새 요청을 수락할 때 사용할 디렉터리: { $directory }

queues-common-profile = 전송 기본 설정: { $profile }

queues-common-global-base = 전체

queues-common-inherit = 상속됨. 미리보기에서 실제 적용값을 확인하세요

queues-common-policy-intent = 작업별 설정 조합: { $mode } / 스트림 { $streams }개 / { $rate }

queues-common-consequences = 우선순위와 동시 실행 수로 접수를 제어합니다. 설정 조합의 속도는 작업별로 적용됩니다. 이 대기열의 HTTP 다운로드는 진행 중인 다운로드까지 포함해 대기열 상한을 공유합니다. 상한을 바꿔도 개별 설정 조합은 유지됩니다.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = 인수를 확인하고 다시 시도하세요.

queues-cli-invalid-directory = 유효하지 않은 디렉터리입니다.

queues-cli-unavailable = 대기열을 사용할 수 없습니다.

queues-cli-effective = 새 요청을 수락할 때 적용할 정책: { $mode } / 스트림 { $streams }개 / { $rate }

queues-cli-removed = 대기열을 삭제했습니다. 작업과 파일은 유지됩니다: { $id }

queues-cli-help-about = 이 프로필의 대기열입니다. 모든 클라이언트가 같은 데몬을 사용합니다.

queues-cli-help-list = 대기열과 관측 시점의 개수를 표시합니다.

queues-cli-help-inspect = 구성값과 실제 적용값을 변경 없이 확인합니다.

queues-cli-help-create = 다시 제출할 수 있는 작업 의도로 대기열을 만듭니다. 작업을 시작하지 않습니다.

queues-cli-help-edit = 리비전을 명시해 설정을 편집합니다.

queues-cli-help-remove = 작업이나 대기 중인 행이 없는 대기열을 삭제합니다. 파일은 유지됩니다.

queues-cli-help-assign = 중지된 작업의 대기열 또는 우선순위를 변경합니다. 대상 경로는 유지됩니다.

queues-cli-help-id = 지정한 작업 또는 대기열의 정규 형식 UUID입니다.

queues-cli-help-name = 대기열 이름입니다. UTF-8 기준 1~128바이트입니다.

queues-cli-help-revision = 조회한 대기열 또는 작업의 리비전입니다. 충돌 시 초안을 유지합니다.

queues-cli-help-queue-revision = 조회한 대상 대기열 리비전입니다.

queues-cli-help-priority = 접수 우선순위는 low, normal, high 중 하나입니다. 대역폭을 할당하지 않습니다.

queues-cli-help-active = 동시 실행 작업 수 제한은 1~64입니다. 이미 실행 권한을 가진 작업은 중단하지 않습니다.

queues-cli-help-directory = 새 요청을 수락할 때 사용할 디렉터리입니다. 이미 수락한 파일을 옮기지 않습니다.

queues-cli-help-profile = 기본 설정으로 사용할 전송 프로필의 UUID입니다.

queues-cli-help-key = 이 생성 작업 의도의 UUID입니다. 다시 제출할 때 매개변수를 유지하세요.

queues-cli-help-no-directory = 디렉터리를 상속하지 않고 명시적으로 없음으로 지정합니다.

queues-cli-help-inherit-directory = 기본 설정의 디렉터리를 다시 상속합니다.

queues-cli-help-global = 프로필 연결을 해제하고 전체 기본 설정을 사용합니다.

queues-cli-help-inherit-policy = 정책 항목을 상속합니다. 할당할 때 정책을 다시 적용하고 대상 경로는 유지합니다.

queues-cli-help-mode = 정규 모드 값은 auto, sequential, manual입니다. 전송되는 값은 바뀌지 않습니다.

queues-cli-help-streams = 작업별 스트림 제한은 1~64입니다. auto 모드는 효과적인 동시 실행 수를 측정합니다.

queues-cli-help-rate = 작업별 바이트/초입니다. 0이면 개별 제한을 해제하고 상위 제한은 유지합니다.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = 작업에 대기열과 우선순위를 적용했습니다. 대상 경로는 유지됩니다.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = 현재 상태를 조회했지만 원래 요청의 결과는 확인되지 않았습니다. 다시 적용하기 전에 대기열과 우선순위를 확인하세요.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = 다시 연결했습니다. 선택은 유지됩니다. 원래 요청의 결과는 확인되지 않았습니다. 다시 적용하기 전에 현재 작업 상태를 확인하세요.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = 다시 연결했습니다. 초안은 유지됩니다. 대기열을 확인하고 다시 저장하여 상태를 일치시키세요.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = UUID의 리비전을 확인했습니다. 선택한 대기열과 우선순위는 유지됩니다. 적용하기 전에 확인하세요.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = 조회 후 작업이 바뀌었거나 아직 실행 중입니다. 선택은 유지됩니다. 상태가 안정되면 이 UUID를 다시 조회한 뒤 적용하세요.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = 이 UUID는 퇴역했습니다. 선택은 유지되지만 적용할 수 있는 실행 가능 작업이 없습니다.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = 확정된 응답 없이 조회가 끝났습니다. 이 UUID를 다시 조회하세요. 대기열과 우선순위는 유지되며 변경 사항은 적용되지 않았습니다.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = 미리보기에 디렉터리가 없습니다. 대상 경로를 직접 선택하거나 상속할 수 있는 디렉터리를 설정하세요.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = 미리보기가 이 선택과 일치하지 않습니다. 다시 요청하세요. 초안은 유지됩니다.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = 대기열을 저장했습니다. 기존 작업의 대상 경로와 적용된 정책은 유지됩니다.

queues-gui-queue-removed-no-files-were-deleted = 대기열을 삭제했습니다. 파일은 유지됩니다.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = 이름은 1~128바이트, 디렉터리는 최대 4096바이트의 절대 경로, 동시 작업 수는 1~64로 입력하세요. 사용자 지정 정책은 스트림 수 1~64와 초당 정수 바이트 수로 지정합니다.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = 대기열을 더 이상 사용할 수 없습니다. 입력한 값은 유지되며 변경 사항은 적용되지 않았습니다.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = 리비전과 기본 설정을 새로 고쳤습니다. 편집한 이름, 우선순위, 상한, 설정 조합, 재정의 값은 유지됩니다. 저장하면 현재 리비전에 적용됩니다.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = 이 UUID의 리비전을 읽는 중입니다. 대기열과 우선순위는 유지됩니다.

queues-gui-edit-queue-and-inheritance = 대기열 및 상속 설정 편집

queues-gui-name = 이름

queues-gui-active-job-ceiling-1-64 = 동시 실행 작업 수 제한(1~64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = 우선순위와 상한은 이후 접수에 적용되며 실행 중인 작업을 중단하지 않습니다. 디렉터리와 정책은 새 요청을 수락하거나 명시적으로 다시 적용할 때만 반영됩니다.

queues-gui-reusable-transfer-profile = 재사용할 수 있는 전송 프로필

queues-gui-no-recipe-global-base = 설정 조합 없음: 전체 기본 설정

queues-gui-save-queue = 대기열 저장

queues-gui-back = 뒤로

queues-gui-refresh-revision-and-base-keep-fields = 입력한 값을 유지하고 리비전과 기본 설정 새로 고침

queues-gui-admission-priority = 접수 우선순위

queues-gui-queues = 대기열

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = 이 데몬 프로필에 속한 그룹입니다. 전체 제한도 적용됩니다. 캡처한 항목은 적용된 옵션을 유지하며 나중에 대기열을 편집해도 다시 해석되지 않습니다.

queues-gui-waiting-for-daemon-confirmation-draft-kept = 데몬의 확인을 기다립니다. 초안은 유지됩니다.

queues-gui-remove-queue = 대기열 삭제

queues-gui-confirm-removal = 삭제 확인

queues-gui-queue-changed-review-it-again-before-removal = 대기열이 변경되었습니다. 삭제하기 전에 다시 확인하세요.

queues-gui-new-queue = 새 대기열

queues-gui-back-to-links = 링크로 돌아가기

queues-gui-back-to-downloads = 다운로드로 돌아가기

queues-gui-transfer-profiles = 전송 프로필…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = 개별 제한 없음. 합산 상한은 적용됨

queues-gui-no-default-directory = 기본 디렉터리 없음

queues-gui-edit-queue = 대기열 편집

queues-gui-apply-to-job = 작업에 적용

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = 작업 리비전이 변경되었거나 확인되지 않았습니다. 적용하기 전에 이 UUID를 다시 조회하세요. 선택은 유지됩니다.

queues-gui-refresh-job-revision-keep-selection = 선택을 유지하고 작업 리비전 새로 고침

queues-gui-replace-directories-of-all-pending-entries = 대기 중인 모든 항목의 디렉터리 바꾸기

queues-gui-keep-every-pending-destination = 대기 중인 모든 항목의 대상 경로 유지

queues-gui-destination-inherit-queue-directory = 대상 경로: 대기열 디렉터리 상속

queues-gui-destination-custom-path = 대상 경로: 사용자 지정 경로

queues-gui-review-selection-in-links = 링크에서 선택 확인

queues-gui-use-when-adding = 추가 시 사용

queues-gui-general-with-explicit-options = General 대기열 및 명시적 옵션

queues-gui-row = { $name } · 실행 중 { $active } · 대기 { $waiting } · 보류 { $held }

queues-gui-details = { $name } r{ $revision } · 동시 작업 제한: { $active } · 대기열 우선순위: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · 스트림 최대 { $streams }개

queues-gui-rate = 작업별 설정 조합의 실제 적용 속도: { $rate }

queues-gui-directory-value = 디렉터리: { $directory }

queues-gui-remove-confirmation = 대기열 «{ $name }» r{ $revision }을 삭제합니다. 참조하는 작업이 없어야 합니다. 파일은 유지됩니다.

queues-gui-assignment-scope = 작업 «{ $name }»에 적용합니다. 다음 전송부터 새 대기열의 공유 상한이 적용됩니다. 정책, 설정 출처, 대상 경로는 유지됩니다.

queues-gui-observation-unavailable = 현재 대기열 값을 읽지 못했습니다. 로컬 편집 내용은 유지됩니다. 유효한 데몬 관측값을 받은 후 변경 사항을 적용하세요.

queues-gui-observation-last-known = 마지막으로 확인한 대기열과 설정 조합을 표시합니다. 로컬 편집 내용은 유지됩니다. 데몬에서 현재 값을 받은 후 변경 사항을 적용하세요.

queues-tui-input-too-long-or-contains-controls = 입력이 너무 길거나 제어 문자가 포함되어 있습니다

queues-tui-revision-refreshed-visible-fields-are-kept-save = 리비전을 새로 고쳤습니다. 편집 내용은 유지됩니다. 확인 후 저장하면 적용됩니다.

queues-tui-check-name-low-normal-high-priority-jobs1 = 이름, 우선순위 low/normal/high, 동시 작업 수 1~64, 디렉터리, 설정 조합 inherit/custom을 확인하세요. 사용자 지정 시 유효한 모드, 스트림 수, 속도가 필요합니다.

queues-tui-n-new-e-edit-v-sources-p = n 새로 만들기  e 편집  v 출처  p 프로필
    x 삭제  Ctrl+D 기본값  d 다운로드

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab 입력란/저장/리비전  Enter 적용
    Esc 뒤로  Ctrl+U 지우기

queues-tui-x-confirm-removal-esc-enter-back = x 삭제 확인  Esc/Enter 뒤로

queues-tui-up-down-scroll-esc-back = ↑/↓ 스크롤  Esc 뒤로

queues-tui-daemon-supplied-no-field-sources-refresh = 데몬에서 항목별 출처를 제공하지 않았습니다. 새로 고치세요.

queues-tui-admission-priority-not-bandwidth = 접수 우선순위입니다. 대역폭 할당에는 영향을 주지 않습니다.

queues-tui-waiting = 대기

queues-tui-waiting-for-daemon-queues = 데몬 대기열을 기다리는 중…

queues-tui-remove-configuration-only-reassign-jobs-first-if = 설정만 삭제합니다. 작업이 남아 있으면 먼저 다른 대기열로 옮기세요. General은 유지됩니다.

queues-tui-profile-unavailable = 프로필 사용 불가

queues-tui-selected-profile = 선택한 프로필

queues-tui-arrows-cycle-none-uses-global-defaults = 방향키로 전환합니다. 선택하지 않으면 전체 기본값을 사용합니다.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = 우선순위/상한: 이후 접수.
    디렉터리/정책: 새 요청 수락 시.
    실행 중인 작업은 계속. inherit는 설정 조합 상속.

queues-tui-waiting-for-confirmation = 확인 대기 중…

queues-tui-queue = 대기열

queues-tui-unavailable = 사용 불가

queues-tui-priority = 우선순위

queues-tui-policy = 정책

queues-tui-inherit-queue-values = 대기열 값 상속

queues-tui-use-form-policy = 양식 정책 사용

queues-tui-keep-applied-policy = 적용된 정책 유지

queues-tui-directories = 디렉터리

queues-tui-replace-all-pending-directories = 대기 중인 모든 디렉터리 바꾸기

queues-tui-keep-every-pending-destination = 대기 중인 모든 항목의 대상 경로 유지

queues-tui-destination = 저장 위치

queues-tui-field-name-in-inherited-directory = 입력란 = 상속한 디렉터리 안의 이름

queues-tui-explicit-form-path = 양식에 명시한 경로

queues-tui-destination-and-file-are-preserved = 대상 경로와 파일 유지

queues-tui-accept-preview = [ 미리보기 수락 ]

queues-tui-apply = [ 적용 ]

queues-tui-preview = [ 미리보기 ]

queues-tui-refresh-revisions-keep-options = [ 옵션을 유지하고 리비전 새로 고침 ]

queues-tui-explicit-general-no-inheritance = [ General 명시, 상속 안 함 ]

queues-tui-pending-options-confirm-afterward = 대기 중인 옵션입니다. 나중에 확인하세요.

queues-tui-local-capture-choosing-queue-does-not-create = 로컬 캡처입니다. 대기열을 선택해도 생성하지 않습니다.

queues-tui-new-download-choosing-queue-does-not-add = 새 다운로드입니다. 대기열을 선택해도 추가되지 않습니다.

queues-tui-preview-to-see-resolved-values-and-sources = 미리보기에서 결정된 값과 출처를 확인하세요.

queues-tui-custom = 사용자 지정

queues-tui-every-pending-destination-is-kept = 대기 중인 모든 항목의 대상 경로를 유지합니다

queues-tui-no-inheritable-directory = 상속할 수 있는 디렉터리 없음

queues-tui-enter-accept-v-sources-per-field = Enter 수락  v 항목별 출처

queues-tui-esc-then-o-preview-apply-reset = Esc 다음 O: 적용/초기화 미리보기

queues-tui-arrows-space-changes-tab-selects-action = 방향키/Space 변경  Tab 작업 선택

queues-tui-confirmed = 접수 기록을 확인했습니다.

queues-tui-observation-required = 유효한 현재 관측값이 없습니다. 초안을 유지하고 데몬 목록을 받은 뒤 리비전을 새로 고치세요.

queues-tui-catalog-current = 데몬의 현재 목록입니다.

queues-tui-catalog-last-known = 마지막으로 확인한 목록입니다. 리비전은 갱신되지 않았습니다.

queues-tui-catalog-unavailable = 목록을 사용할 수 없습니다. 데몬 응답을 기다리세요.

queues-tui-list-row = { $name }  { $active }/{ $limit }  대기 { $waiting }

queues-tui-global = 전체

queues-tui-field-name = 이름

queues-tui-field-priority = 우선순위 low/normal/high

queues-tui-field-active = 실행 중인 작업 수 1..64

queues-tui-field-directory = 디렉터리 inherit/none/path

queues-tui-field-policy = 정책 inherit/custom

queues-tui-field-mode = 모드 inherit/auto/sequential/manual

queues-tui-field-streams = 스트림 수 inherit/1..64

queues-tui-field-rate = 작업별 속도 inherit/0=개별 제한 없음

queues-tui-field-profile = 프로필 none/UUID(방향키)

queues-tui-save = [ 저장 ]

queues-tui-refresh-revision = [ 입력한 값을 유지하고 리비전 새로 고침 ]

queues-tui-refresh-timeout = 기록 새로 고침 시간이 초과되었습니다. 선택을 유지하고 이 UUID를 다시 조회하세요.

queues-tui-record-retired = 기록이 퇴역했습니다. 편집한 선택을 유지하고 라이브러리에서 접수 기록을 확인하세요. 할당은 비활성화되었습니다.

queues-tui-refresh-mismatch = 조회한 기록이 캡처한 UUID 또는 리비전과 일치하지 않습니다. 선택을 유지하고 다시 조회하세요.

queues-tui-original-unproven = 현재 상태를 조회했습니다. 원래 요청이 수락되었는지는 확인되지 않았습니다. 다시 적용하기 전에 확인하세요.

queues-tui-preview-mismatch = 미리보기 식별 정보가 예상과 다릅니다. 새로 고친 뒤 다시 미리보세요.

queues-tui-technical-error = 작업을 완료하지 못했습니다. 편집 내용을 유지하고 상태를 확인한 뒤 다시 시도하세요. 기술 정보(일부 생략될 수 있음): { $detail }

queues-tui-diagnostic-title = 작업 진단. 초안 유지

queues-tui-diagnostic-help = ↑/↓ 스크롤  v/Esc/Enter 적용하지 않고 뒤로

queues-tui-diagnostic-open = v 편집 내용을 유지하고 전체 진단 보기

queues-common-aggregate = 대기열 공유 속도: { $rate }

queues-common-no-queue-cap = 대기열 제한 없음

queues-common-rate-entry-error = 대기열 제한은 0~1099511627776 B/초의 정수로 입력하세요. 0이면 공유 상한을 해제합니다.

queues-common-invalid-rate = 대기열 공유 속도가 유효하지 않습니다. 1~1099511627776 B/초로 입력하거나 제한을 해제하세요. ({ $code })

queues-common-rate-field = 대기열 상한(B/초, 0 = 없음)

queues-common-rate-scope = 이 대기열에서 실행 중인 모든 HTTP 다운로드가 이 상한을 공유합니다. 다른 제한도 적용됩니다.

queues-cli-help-aggregate-rate = 이 대기열의 HTTP 페이로드 공유 상한(바이트/초)입니다. 0으로 해제합니다. 실행 중인 전송과 이후 전송에 적용됩니다.
