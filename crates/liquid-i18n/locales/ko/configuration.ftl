## Configuration. Missing translations use the English catalog.

configuration-common-conflict = 설정이 변경되었습니다. 리비전을 새로 고치고 미리보기를 다시 요청한 후 적용하세요. 초안은 유지됩니다. 코드: { $code }

configuration-common-preview-required = 적용하기 전에 같은 작업 의도의 미리보기를 데몬에 요청하고 내용을 확인하세요. 코드: { $code }

configuration-common-profile-unavailable = 프로필을 더 이상 사용할 수 없습니다. 초안을 유지하고 현재 프로필 목록을 확인한 뒤 다른 프로필을 선택하세요. 코드: { $code }

configuration-common-profile-in-use = 이 프로필을 사용하는 대기열이 있습니다. 삭제하기 전에 해당 대기열에 다른 설정 조합을 선택하세요. 코드: { $code }

configuration-common-profile-capacity = 프로필 또는 기록 개수 제한에 도달했습니다. 새 작업 의도를 생성하기 전에 보존 중인 기록을 확인하세요. 코드: { $code }

configuration-common-invalid-profile = 이름은 제어 문자 없이 1~128바이트로 입력하고 항목마다 유효한 옵션을 지정하세요. 코드: { $code }

configuration-common-directory = 디렉터리는 512바이트 이내이며 존재하는 절대 경로여야 합니다. 대상 경로를 상속하려면 선택한 상속 경로 중에 디렉터리가 있어야 합니다. 코드: { $code }

configuration-common-no-parent = 전체 기본값에는 상위 수준이 없습니다. 값을 명시적으로 지정하세요. 프로필과 대기열은 상속할 수 있습니다. 코드: { $code }

configuration-common-job-busy = 옵션을 변경하기 전에 작업을 일시 정지하고 쓰기 배리어를 기다리세요. 코드: { $code }

configuration-common-destination-started = 이 전송에는 이미 대상 경로가 있습니다. 그대로 유지하거나 다른 파일로 다운로드할 새 작업 의도를 만드세요. 코드: { $code }

configuration-cli-directory = 디렉터리: { $value } ({ $origin })

configuration-cli-input = { $message } 인수를 확인하고 다시 시도하세요. 코드: { $code }

configuration-cli-invalid-directory = 유효하지 않은 디렉터리

configuration-cli-invalid-destination = 유효하지 않은 대상 경로

configuration-cli-profile-unavailable = 전송 프로필 사용 불가

configuration-cli-no-parent = 전체 기본값에는 상위 수준이 없습니다

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = 다른 초안이 유지되어 이름과 식별 정보를 표시합니다. 프로필을 열기 전에 저장하거나 명시적으로 버리세요.

configuration-gui-apply-mismatch = 응답이 적용 대상 작업 및 리비전과 일치하지 않습니다. 적용을 확인할 수 없습니다. 초안을 유지하고 이 UUID를 확인하세요.

configuration-gui-apply-this-preview = 이 미리보기 적용

configuration-gui-back = 뒤로

configuration-gui-back-keep-edit = 편집 내용을 유지하고 뒤로

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = 사용자 지정 항목과 디렉터리 절대 경로를 확인하세요. 상속과 개별 제한 또는 디렉터리 없음을 명시하는 것은 다릅니다.

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = 설정을 저장했습니다. 작업 및 일괄 작업에 이미 적용된 옵션은 유지됩니다.

configuration-gui-confirm-removal = 삭제 확인

configuration-gui-continue-editing = 편집 계속

configuration-gui-daemon-preview = 데몬 미리보기

configuration-gui-discard-local-edit = 로컬 편집 내용 버리기

configuration-gui-draft-changed-request-a-new-preview = 초안이 바뀌었습니다. 새 미리보기를 요청하세요.

configuration-gui-draft-defaults = 전체 전송 기본값 r{ $revision }

configuration-gui-draft-profile = 전송 프로필 «{ $name }» · { $identity }

configuration-gui-edit-profile = 프로필 편집

configuration-gui-edit-transfer-profile = 전송 프로필 편집

configuration-gui-effective-job-options = 작업에 실제 적용되는 옵션

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = 다른 설정을 열기 전에 현재 양식을 완료하거나 뒤로 이동하세요. 입력한 값은 유지됩니다.

configuration-gui-global-transfer-defaults = 전체 전송 기본값

configuration-gui-invalid-options = 스트림 수는 1~64, 속도는 최대 1 TiB/초까지 바이트/초 단위의 정수로 입력하세요. 빈칸이나 0은 개별 상한을 명시적으로 해제합니다. 상속을 선택하면 상위 수준의 값을 사용합니다.

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = 작업이 바뀌었습니다. 초안은 유지됩니다. 적용하기 전에 이 UUID의 리비전을 새로 고치세요.

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = 유지

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = 유지는 값과 출처를 보존하고, 초기화는 현재 상속 경로의 값을 사용하며, 사용자 지정은 예외를 만듭니다. 먼저 데몬 미리보기를 확인한 후 적용하세요.

configuration-gui-new = 신규

configuration-gui-new-profile = 새 프로필

configuration-gui-no-own-cap = 개별 제한 없음

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = 리비전과 출처를 기록하고 옵션을 적용했습니다. 실행을 다시 시작하지 않았습니다.

configuration-gui-preview-effective-options = 실제 적용 옵션 미리보기

configuration-gui-preview-mismatch = 미리보기가 선택한 UUID 및 리비전과 일치하지 않습니다. 입력한 값을 유지하고 새 미리보기를 요청하세요.

configuration-gui-preview-policy = { $mode } · 스트림 최대 { $streams }개 · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = 프로필을 더 이상 사용할 수 없습니다. 입력한 값은 유지되며 변경 사항은 적용되지 않았습니다.

configuration-gui-profile-mode = { $mode } · 스트림 최대 { $streams }개

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = 프로필

configuration-gui-proposed-destination = 제안된 대상 경로: { $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = 이 UUID의 리비전을 읽는 중입니다. 편집 내용은 유지됩니다.

configuration-gui-refresh-revision-and-base-keep-fields = 입력한 값을 유지하고 리비전과 기본 설정 새로 고침

configuration-gui-remove-confirmation = 프로필 «{ $name }» r{ $revision }을 삭제합니다. 대기열이 사용 중이면 거부됩니다. 파일과 작업은 유지됩니다.

configuration-gui-remove-profile-2 = 프로필 삭제…

configuration-gui-reply-mismatch = 응답이 이 설정 작업과 일치하지 않습니다. 초안을 유지하고 다시 시도하기 전에 리비전을 확인하세요.

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = 리비전과 기본 설정을 새로 고쳤습니다. 이름, 유지/상속/사용자 지정 선택 및 값은 유지됩니다. 저장하거나 새 미리보기를 요청하기 전에 확인하세요.

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = 리비전을 확인했습니다. 유지/상속/사용자 지정 선택 및 값은 유지됩니다. 다시 미리본 후 적용하세요.

configuration-gui-save-configuration = 설정 저장

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = 확정된 응답 없이 조회가 끝났습니다. 이 UUID를 다시 조회하세요. 입력한 값은 유지되며 변경 사항은 적용되지 않았습니다.

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = 조회 후 더 최신 변경이 발생했습니다. 입력한 값은 유지됩니다. 적용하기 전에 이 UUID를 다시 조회하세요.

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = 데몬 프로필 안의 전송 설정 조합입니다. 프로세스나 계정을 만들지 않습니다. 설정 조합이나 전체 기본값을 변경해도 이미 수락한 작업 또는 일괄 작업의 설정은 바뀌지 않습니다.

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = 이 UUID는 퇴역했습니다. 초안은 유지되지만 이 옵션을 적용할 수 있는 실행 가능 작업이 없습니다.

configuration-gui-transfer-profile-name = 전송 프로필 이름

configuration-gui-transfer-profiles = 전송 프로필

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = 이름은 제어 문자 없이 1~128바이트로 입력하고 각 항목에 유효한 값을 지정하세요.

configuration-gui-waiting-for-confirmation-the-form-is-kept = 확인 대기 중입니다. 양식 내용은 유지됩니다.

configuration-tui-n-new-e-edit-v-sources-x = n 새로 만들기  e 편집  v 출처  x 삭제
    Esc 설정  q 종료

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab 저장/갱신/버리기  Enter 선택
    Esc 유지하고 설정으로 돌아가기

configuration-tui-x-confirm-removal-esc-keep = x 삭제 확인  Esc 유지

configuration-tui-up-down-scroll-esc-back = ↑/↓ 스크롤  Esc 뒤로

configuration-tui-n-new-e-edit-v-sources-x-2 = n 새로 만들기  e 편집  v 출처  x 삭제
    d 기본값  Esc 대기열  q 종료

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab 입력란/저장/리비전  Enter 적용
    inherit=상속, 0=무제한  Esc 뒤로

configuration-tui-x-confirm-removal-esc-back = x 삭제 확인  Esc 뒤로

configuration-tui-transfer-profiles = 전송 프로필

configuration-tui-transfer-defaults = 전송 기본값

configuration-tui-transfer-profile = 전송 프로필

configuration-tui-save = [ 저장 ]

configuration-tui-refresh-revision-keep-fields = [ 입력한 값을 유지하고 리비전 새로 고침 ]

configuration-tui-discard-edits-reload-observed = [ 편집 내용을 버리고 관측값 다시 읽기 ]

configuration-tui-discard-edit-return-to-list = [ 편집 내용을 버리고 목록으로 돌아가기 ]

configuration-tui-a-apply-preview-esc-edit-up-down = a 미리보기 적용  Esc 편집
    ↑/↓ 스크롤

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab 입력란/미리보기/리비전  Enter 선택
    keep=적용값  inherit=설정 조합  Esc 뒤로

configuration-tui-apply-selected-fields-only = 선택한 항목만 적용:

configuration-tui-input-invalid = 입력이 너무 길거나 제어 문자가 포함되어 있습니다. 초안을 유지하고 해당 항목을 수정하세요.

configuration-tui-fields-invalid = inherit 또는 모드/스트림 수 1..64/속도 0 이상을 지정하세요. 디렉터리는 inherit, none, 절대 경로 중 하나입니다. 입력을 수정하세요.

configuration-tui-defaults-cannot-inherit = 전체 전송 기본값은 상속할 수 없습니다. 모드, 스트림 수, 속도, 디렉터리를 명시적으로 지정하세요.

configuration-tui-profile-invalid = 이름은 1~128바이트로 입력하고 각 항목에 유효한 값을 지정하세요. 초안은 유지됩니다.

configuration-tui-preview-identity = 미리보기 식별 정보가 예상과 다릅니다. 새로 고친 뒤 다시 미리보세요.

configuration-tui-refresh-timeout = 기록 새로 고침 시간이 초과되었습니다. 변경안을 유지하고 이 UUID를 다시 조회하세요.

configuration-tui-retired = 기록이 퇴역했습니다. 변경안을 유지하고 라이브러리에서 접수 기록을 확인하세요. 적용은 비활성화되었습니다.

configuration-tui-refresh-identity = 조회한 기록이 캡처한 UUID 또는 리비전과 일치하지 않습니다. 변경안을 유지하고 다시 조회하세요.

configuration-tui-acceptance-unproven = 현재 상태를 조회했습니다. 원래 요청의 수락 여부는 확인되지 않았습니다. 다시 미리본 뒤 적용하세요.

configuration-tui-patch-invalid = keep, inherit 또는 값을 지정하세요. 디렉터리는 keep, inherit:name, 절대 경로 중 하나입니다. 입력을 수정하세요.

configuration-tui-inspection-technical = 기록을 읽지 못했습니다. 초안을 유지하고 이 UUID를 다시 조회하세요. 기술 정보(일부 생략될 수 있음): { $detail }

configuration-tui-caps-stay = 0 = 작업별 상한 없음. 전체, 호스트, 대기열 제한은 유지됩니다.

configuration-tui-job-options-scope = 디렉터리: 0세대, 산출물 없음. 상한 유지.

configuration-tui-default-mode = 모드

configuration-tui-default-streams = 스트림 수

configuration-tui-default-rate = 작업별 속도(0=개별 제한 없음)

configuration-tui-default-directory = 디렉터리 none/path

configuration-tui-profile-name = 이름

configuration-tui-profile-mode = 모드 inherit/auto/sequential/manual

configuration-tui-profile-streams = 스트림 수 inherit/1..64

configuration-tui-profile-rate = 속도 inherit/0..

configuration-tui-profile-directory = 디렉터리 inherit/none/path

configuration-tui-patch-mode = 모드 keep/inherit/value

configuration-tui-patch-streams = 스트림 수 keep/inherit/1..64

configuration-tui-patch-rate = 속도 keep/inherit/0..

configuration-tui-patch-directory = 디렉터리 keep/inherit:name/path

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = 디렉터리: { $directory }

configuration-tui-no-directory = 없음

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    설정 조합만 해당합니다. 이를 사용하는 대기열을 먼저 재할당하세요.

configuration-tui-preview-fields = [ 선택한 항목 미리보기 ]

configuration-tui-preview-destination = 대상 경로: { $destination }

configuration-tui-waiting = 확인 대기 중…

pc-term-status = { $phase } / r{ $revision } / 에포크 { $epoch }

pc-term-cohort = 대상 그룹: { $total }, 대기: { $pending }, 일시 정지: { $paused }

pc-term-settled = 계속: { $continued }, 건너뜀: { $skipped }

pc-term-intent = 작업 의도: { $action } { $id }

pc-term-refreshed = 상태를 새로 고쳤습니다.

pc-term-confirmed = 작업을 확인했습니다. 건너뛴 작업은 개별적으로 재개하기 전에 확인하세요.

pc-term-indeterminate = 결과가 확인되지 않았습니다. F5로 해당 접수 기록을 읽습니다. 작업 의도는 다시 제출하지 않습니다.

pc-term-await-barrier = 일시 정지 중: 쓰기 및 게시 배리어를 기다립니다.

pc-term-await-receipt = 데몬의 접수 기록을 기다립니다.

pc-term-discarded = 추적을 버렸습니다. 데몬 작업은 반복하거나 취소하지 않았습니다. 다른 작업을 하기 전에 상태를 확인하세요.

pc-term-refresh-first = 프로필을 변경하기 전에 대기 중인 결과를 확인하고 새로 고치세요.

pc-term-wait-barrier = 계속하기 전에 배리어가 완료될 때까지 기다리세요.

pc-term-wait-ack = 데몬의 접수 기록을 기다립니다. 배리어 완료는 아직 확인되지 않았습니다.

pc-term-title = Liquid | 프로필 제어

pc-term-unavailable = 상태를 확인할 수 없습니다. 새로 고치세요.

pc-term-schedule-review = 일정을 확인해야 합니다. 새 접수가 차단됩니다. Esc 다음 F7을 눌러 확인하거나 비활성화하세요. 수동 프로필 제어는 열린 상태일 수 있습니다.

pc-term-stale = 마지막 관측값입니다. 작업 전에 새로 고치세요.

pc-term-held = 보류 및 개별 일시 정지 설정은 유지됩니다.

pc-term-may-skip = 계속할 때 조치가 필요한 작업은 건너뛸 수 있습니다.

pc-term-pause = 프로필 전송 일시 정지

pc-term-continue = 대상 그룹 및 접수 계속

pc-term-refresh = 새로 고침 및 상태 대조

pc-term-discard = 확인되지 않은 작업 의도 버리기

pc-term-footer = Tab/방향키 작업  Enter 적용  F5 갱신
    Esc 뒤로  PageUp/PageDown 정보

pc-term-help = 프로필 전체의 전송을 일시 정지하고 복구 가능한 대상 그룹을 계속합니다.

pc-term-help-show = 접수, 배리어, 마지막 프로필 작업의 결과를 표시합니다.

pc-term-help-pause = 진행 중인 전송을 일시 정지하고 새 시작을 막습니다. 보류 상태인 작업은 유지됩니다.

pc-term-help-continue = 접수를 열고 일시 정지한 대상 그룹 중 복구 가능한 작업만 재개합니다.

pc-term-help-request-id = 이 작업 의도의 UUID입니다. 응답이 끊기면 --revision 값도 유지하세요.

pc-term-help-revision = 조회한 프로필 제어 리비전입니다. 생략하면 한 번만 읽습니다.

pc-term-unexpected = 프로필 제어 응답이 예상과 다릅니다. 작업 전에 새로 고치세요.

pc-term-reconcile = profile-control show 명령을 확인하고 다음 인수를 유지하세요:

pc-term-unconfirmed = 프로필 작업이 확인되지 않았습니다.

pc-term-keep-paused = 수동 일시 정지 유지

pc-term-keep-paused-scope = 이 일시 정지는 수동으로 전환됩니다. 다음 일정 시간대가 시작되어도 전송은 일시 정지 상태로 유지됩니다.

browser-settings-title = 브라우저 연동

browser-settings-description = 호스트 설치 상태 및 연결된 프로필

browser-gui-keyboard = Tab으로 동작 간 이동 · F5로 새로 고침 · Esc로 설정으로 돌아가기

browser-tui-help = F5 새로 고침 · ↑/↓ 스크롤 · Esc 뒤로

browser-cli-help-status = 데몬을 시작하지 않고 로컬 호스트의 설치 상태를 확인합니다.

browser-status-loading = 설치 상태를 확인하는 중…

browser-status-idle = 로컬 설치 상태를 확인하려면 ‘새로 고침’을 선택하세요.

browser-status-refresh = 새로 고침

browser-phase-unsupported = 이 플랫폼에서는 호스트 진단을 사용할 수 없습니다.

browser-phase-absent = 이 사용자 계정에는 Liquid 호스트가 설치되어 있지 않습니다.

browser-phase-partial = 호스트 설치가 완료되지 않았습니다.

browser-phase-installed = 호스트 설치 파일을 검증했습니다.

browser-phase-conflict = 호스트 설치 경로에 충돌하는 파일이 있습니다.

browser-phase-removing = 호스트 제거가 아직 완료되지 않았습니다.

browser-role-executable = 호스트 실행 파일

browser-role-chromium = Chromium 매니페스트

browser-role-firefox = Firefox 매니페스트

browser-role-binding = 프로필 연결

browser-state-missing = 찾을 수 없음

browser-state-owned = 검증됨

browser-state-foreign = 이 설치본에 속하지 않음

browser-state-modified = 수정됨

browser-artifact-line = { $role } · { $state }

browser-profile-matches = 호스트가 현재 프로필에 연결되어 있습니다.

browser-profile-differs = 호스트가 다른 프로필에 연결되어 있습니다.

browser-environment-matches = 호스트가 현재 데이터 디렉터리를 사용합니다.

browser-environment-differs = 호스트가 다른 데이터 디렉터리를 사용합니다.

browser-next-absent = liquid-native-install plan 명령으로 경로와 권한을 확인하세요.

browser-next-partial = 설치 ID로 복구하기 전에 liquid-native-install doctor 명령을 실행하세요.

browser-next-installed = 연결된 브라우저에서 확장 프로그램을 열어 연결을 테스트하세요.

browser-next-conflict = liquid-native-install doctor 명령을 실행해 충돌하는 파일을 찾으세요.

browser-next-removing = liquid-native-install doctor 명령을 실행한 뒤 원래 설치 ID를 사용해 제거를 완료하세요.

browser-error-busy = 작업이 진행 중입니다. 완료되면 새로 고치세요.

browser-error-profile = 유효한 Liquid 프로필을 선택하세요.

browser-error-installation = 설치 기록을 검증할 수 없습니다. liquid-native-install doctor 명령으로 확인하세요.

browser-error-permission = 설치 경로에 대한 접근이 거부되었습니다. 사용자 권한을 확인하세요.

browser-error-unavailable = 로컬 진단을 사용할 수 없습니다. 다시 새로 고치세요.

browser-status-last = 마지막 확인에 성공한 시각

browser-settings-local-group = 로컬 설정

browser-setup-plan = 설치 내용 검토

browser-setup-apply = 설치 확정

browser-setup-review-removal = 제거 내용 검토

browser-setup-remove = 제거 확정

browser-setup-intake = 브라우저에서 받은 링크의 저장 디렉터리

browser-setup-cancel = 버리기

browser-setup-unsupported = Liquid에서 호스트를 등록하려면 이 플랫폼을 지원하는 설치 도구가 필요합니다.

browser-setup-invalid-profile = 등록을 준비하기 전에 유효한 프로필을 선택하세요.

browser-setup-invalid-directory = 기존 디렉터리의 절대 경로를 지정하세요.

browser-setup-host-missing = Liquid 실행 파일과 같은 디렉터리에 liquid-native-host 실행 파일을 설치한 뒤 설치 내용을 다시 검토하세요.

browser-setup-busy = 등록 작업이 진행 중입니다. 완료될 때까지 기다린 뒤 상태를 새로 고치세요.

browser-setup-changed = 프로필, 파일, 호스트 진단 결과를 확인하세요. 확정하기 전에 새 미리 보기를 검토하세요.

browser-setup-unavailable = 사용자별 등록 정보에 접근할 수 없습니다. 권한을 확인하고 상태를 새로 고치세요.

browser-setup-receive = { $profile } 프로필에서 링크를 받아 { $path } 경로를 사용합니다.

browser-setup-targets = Liquid가 이 사용자 계정에 등록할 파일

browser-setup-path = { $path }

browser-setup-review-apply = 확정하면 표시된 경로에 호스트와 매니페스트 2개를 등록합니다.

browser-setup-plan-id = 등록 계획의 다이제스트: { $id }

browser-setup-review-remove = 확정하면 설치본 { $id }에서 관리하는 파일 4개를 제거합니다. 작업과 다운로드는 유지됩니다.

browser-setup-installed = 호스트를 등록했습니다. 브라우저에서 확장 프로그램을 열어 연결을 확인하세요.

browser-setup-removed = 이 사용자 계정의 호스트 등록을 해제했습니다.
