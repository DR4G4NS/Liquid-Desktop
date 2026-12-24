downloads-link-archive-file = 파일의 직접 링크를 붙여넣거나 링크에서 컬렉션의 파일을 선택하세요.
downloads-link-gofile = GoFile에서 파일의 직접 다운로드 링크를 복사해 여기에 붙여넣으세요.
downloads-link-onefichier = 1fichier에서 대기 또는 인증을 마친 후 다운로드 링크를 붙여넣으세요.
downloads-gui-other = 추가 옵션
downloads-link-invalid = 전체 파일 링크를 붙여넣으세요.
downloads-link-single = 암호 없이 공개된 단일 파일의 링크를 사용하세요.
downloads-link-mega-key = # 뒤의 키를 포함한 전체 MEGA 링크를 복사하세요.
downloads-link-private = 브라우저에서 링크를 열어 로그인 없이 다운로드할 수 있는지 확인하세요.
downloads-link-quota = 사이트의 다운로드 한도에 도달했습니다. 나중에 다시 시도하세요.
downloads-link-temporary = MEGA를 사용할 수 없습니다. 나중에 다시 시도하세요.
downloads-link-integrity = 파일이 MEGA 링크와 일치하지 않습니다. 링크를 확인하고 다시 다운로드하세요.
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = 다운로드

downloads-section-links = 링크

downloads-section-queues = 대기열

downloads-section-automations = 자동화

downloads-section-settings = 설정

downloads-section-library = 라이브러리

downloads-state-held = 대기열에 저장됨

downloads-state-queued = 대기 중

downloads-state-transferring = 다운로드 중

downloads-state-pausing = 일시 정지 중

downloads-state-paused = 일시 정지됨

downloads-state-cancelling = 취소 중

downloads-state-finalizing = 마무리 중

downloads-state-completed = 완료됨

downloads-state-cancelled = 취소됨

downloads-state-failed = 실패

downloads-state-interrupted = 중단됨

downloads-control-start = 시작

downloads-control-pause = 일시 정지

downloads-control-resume = 이어서 받기

downloads-control-retry = 다시 시도

downloads-control-cancel = 취소

downloads-control-renew-source = 원본 갱신

downloads-control-replace-source = 원본 교체

downloads-control-set-policy = 정책 적용

downloads-control-set-mirrors = 미러 적용

downloads-control-set-job-queue = 대기열 지정

downloads-control-apply-job-options = 옵션 적용

downloads-phase-awaiting-ack = 접수 확인 대기 중

downloads-phase-awaiting-barrier = 영구 저장 완료 대기 중

downloads-phase-indeterminate = 결과가 확정되지 않았습니다. 현재 상태를 확인하세요

downloads-phase-settled = 확인된 상태

downloads-phase-rejected = 요청이 거부되었습니다

downloads-phase-reconciled = 현재 상태를 확인했습니다. 원래 요청이 접수되었는지는 확인되지 않았습니다

downloads-mode-auto = 자동

downloads-mode-sequential = 순차

downloads-mode-manual = 수동

downloads-verification-not-requested = 외부 검증 참조값 없음

downloads-verification-pending = SHA-256 비교 대기 중

downloads-verification-matched = 제공된 참조값과 일치

downloads-verification-mismatch = 제공된 참조값과 불일치

downloads-reason-abbreviated = 표시용 측정 세부 정보를 줄였습니다. 비공개 기록은 유지됩니다

downloads-reason-sequential = 시작 단계이거나 순차 전송이므로 스트림 1개 사용

downloads-reason-measuring = 스트림을 늘리기 전에 측정 중

downloads-reason-exploring = 스트림을 늘려 시험 중입니다. 개선이 측정된 경우에만 유지합니다

downloads-reason-gain-confirmed = 스트림을 늘린 뒤 두 측정 구간에서 성능이 개선되었습니다

downloads-reason-no-gain = 스트림을 늘려도 개선이 측정되지 않아 수를 줄였습니다

downloads-reason-errors = 전송 오류로 스트림 수를 줄였습니다

downloads-reason-disk = 쓰기 및 체크포인트 완료 대기 중

downloads-reason-writer-observed = 쓰기 대기가 감지되어 지속 여부 확인 중

downloads-reason-rate = 속도 여유분 또는 서버 제한 해제를 기다리는 중

downloads-reason-resource = 공유 자원 한도에 의해 제한됨

downloads-reason-remaining = 남은 데이터가 적어 스트림을 늘리지 않습니다

downloads-reason-manual = 설정한 상한을 사용합니다. 공유 제한도 적용됩니다

downloads-reason-cooling = 다시 시험하기 전 대기 중

downloads-reason-unknown = 측정값이 부족합니다

downloads-resume-held = 대기열에 저장하고 시작을 기다리고 있습니다. 아직 서버에 접속하거나 파일을 만들지 않았습니다.

downloads-resume-candidate = 재개 후보가 있습니다. 받은 바이트를 재사용하기 전에 파일과 서버 측 버전을 확인합니다.

downloads-resume-unavailable = 재개할 체크포인트가 없습니다. 처음부터 다시 시작하려면 별도로 지시해야 합니다.

downloads-error-technical = 기술 세부 정보(일부 생략될 수 있음): { $detail }. 다시 작업하기 전에 상태를 확인하세요.

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = 알 수 없음

downloads-cli-unlimited = 무제한

downloads-cli-queue-priority = 대기열 및 우선순위

downloads-cli-applied-policy = 적용된 정책

downloads-cli-applied-directory = 적용된 디렉터리

downloads-cli-destination = 저장 위치

downloads-cli-origin = 출처

downloads-cli-durable-bytes = 디스크에 저장된 바이트

downloads-cli-generation = 세대

downloads-cli-policy = 모드: { $mode } · 스트림 수 상한: { $streams } · 작업 속도 제한: { $rate }

downloads-cli-metrics = 유효 속도: { $rate } · 활성 스트림: { $streams } · 예상 남은 시간: { $eta }

downloads-cli-engine-decision = 엔진 결정

downloads-cli-mirrors = 미러(처음부터 다시 시작, SHA-256 참조값 유지)

downloads-cli-verification = 검증

downloads-cli-reference = 지정한 SHA-256 참조값

downloads-cli-calculated = 계산한 SHA-256

downloads-cli-fingerprint-only = 로컬에서 계산한 지문입니다. 참조값과 대조하지 않았습니다.

downloads-cli-no-authenticity = 일치는 지정한 참조값과 같다는 뜻입니다. 발행자의 진위는 보증하지 않습니다.

downloads-error-conflict = 마지막 조회 후 작업이 변경되었습니다. 새 요청을 보내기 전에 세부 정보를 새로 고치고 작업 내용을 확인하세요. 코드: { $code }.

downloads-error-state = 현재 상태에서는 이 작업을 수행할 수 없습니다. 세부 정보를 새로 고치고 결과를 알 때까지 원래 요청을 유지하세요. 코드: { $code }.

downloads-error-not-found = 이 기록은 더 이상 사용할 수 없습니다. 목록을 새로 고치세요. 이 결과가 다운로드를 새로 만들거나 다시 시작하지는 않습니다. 코드: { $code }.

downloads-error-resume = 안전하게 이어서 받을 수 있는지 아직 확인할 수 없습니다. 처음부터 다시 시작할지 결정하기 전에 상태와 디스크에 저장된 범위를 확인하세요. 코드: { $code }.

downloads-error-integrity = 무결성 검사에서 차이가 발견되었습니다. 데이터를 보존하고 이어서 받거나 처음부터 다시 시작하기 전에 파일과 참조값을 확인하세요. 코드: { $code }.

downloads-error-resource-unavailable = 서버에서 파일을 찾지 못했습니다. 원래 링크를 확인한 뒤 링크 변경에서 대체 링크를 입력하세요. 코드: { $code }.

downloads-error-network = 전송을 계속할 수 없습니다. 다시 시도하기 전에 연결과 확인된 상태를 점검하세요. 화면의 진행률만으로는 디스크에 저장된 바이트 수를 확인할 수 없습니다. 코드: { $code }.

downloads-error-destination = 대상 파일이 이미 있어 덮어쓰지 않습니다. 계속하기 전에 다른 저장 위치를 선택하거나 기존 파일을 확인하세요. 코드: { $code }.

downloads-error-storage = 저장 작업의 결과를 확인할 수 없습니다. 데몬을 다시 시작해 상태를 대조하고, 이어서 받기 전에 디스크와 권한을 확인하세요. 코드: { $code }.

downloads-cli-schedule-review = 일정을 검토해야 하므로 신규 접수가 차단되었습니다. schedule get 또는 schedule disable 명령을 사용하세요. 프로필 수동 제어는 여전히 열려 있을 수 있습니다.

downloads-cli-control-view = 제어 화면 상주 작업 / 전체 기록: { $resident } / { $total } · 활성: { $active }

downloads-cli-resident-only = 이 목록에는 메모리에 상주하는 작업만 표시됩니다. 전체 카탈로그는 liquid jobs list 명령으로 확인하세요.

downloads-cli-empty = 다운로드가 없습니다. liquid add 또는 liquid tui를 사용하세요.

downloads-cli-accepted = 작업이 접수되었습니다.

downloads-cli-all = 전체

downloads-cli-catalog = 카탈로그: { $shown } / { $total } · 상태: { $filter } · 대기열: { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = 입력한 문자열 그대로 검색

downloads-cli-older = 이전 항목

downloads-cli-newer = 최근 항목

downloads-cli-help-add = 프로필 데몬에 HTTP/HTTPS 다운로드를 추가합니다.

downloads-cli-help-list = 상주 작업과 제어 상태를 표시합니다. 전체 카탈로그는 jobs list 명령으로 확인하세요.

downloads-cli-help-inspect = UUID로 작업 상세 정보와 확인된 상태를 조회합니다.

downloads-cli-help-start = 대기열에 저장한 항목의 시작을 명시적으로 요청합니다.

downloads-cli-help-pause = 일시 중지와 대기 중인 쓰기 완료를 요청합니다. 접수 확인만으로 일시 중지가 확정되지는 않습니다.

downloads-cli-help-resume = 파일과 서버 상태를 다시 검증한 뒤 재개하도록 요청합니다.

downloads-cli-help-retry = 처음부터 다시 시작하도록 명시적으로 요청합니다.

downloads-cli-help-cancel = 상태에 따라 데이터를 보존하고 작업을 취소합니다.

downloads-cli-help-jobs = 카탈로그를 페이지 단위로 보거나 특정 리비전의 다운로드에 적용할 동작을 검토합니다.

downloads-cli-help-jobs-list = 필터, 검색어, 커서를 사용해 페이지당 최대 32개 작업을 읽습니다.

downloads-tui-waiting-for-daemon-confirmation = 데몬의 확인을 기다리는 중입니다.

downloads-tui-waiting-for-the-write-barrier-no-final = 쓰기가 끝나기를 기다립니다. 아직 최종 상태는 확정되지 않았습니다.

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = 결과를 알 수 없습니다. F5로 같은 UUID를 확인하세요. 아직 동작을 반복하지 마세요.

downloads-tui-current-state-inspected-the-original-acceptance-is = 현재 상태를 확인했습니다. 원래 요청의 접수 여부는 확인할 수 없습니다.

downloads-tui-add-download = 다운로드 추가

downloads-tui-details = 세부 정보

downloads-tui-recovering-inspection-is-available-wait-before-changing = 복구 중입니다. 상세 조회는 가능합니다. 작업 변경은 기다려 주세요.

downloads-tui-waiting-for-confirmation = 확인 대기 중…

downloads-tui-pausing-saving-pending-writes = 일시 중지 처리 중: 대기 중인 쓰기를 저장하는 중…

downloads-tui-s-start = s 시작

downloads-tui-p-pause = p 일시 정지

downloads-tui-r-resume = r 이어서 받기

downloads-tui-r-restart = R 처음부터 다시 시작

downloads-tui-u-change-link = u 링크 변경

downloads-tui-o-o-policy = o/O 정책

downloads-tui-v-queue = v 대기열

downloads-tui-m-mirrors = m 미러

downloads-tui-c-cancel = c 취소

downloads-tui-the-profile-is-recovering-keep-the-draft = 프로필을 복구하는 중입니다. 초안을 보관하고 기다리세요. 기록은 계속 조회할 수 있습니다.

downloads-tui-the-record-is-retired-keep-the-draft = 이 기록은 삭제되었습니다. 초안을 보관하고 라이브러리에서 접수 기록을 확인하세요.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = 기록의 연속성을 확인할 수 없습니다. 변경을 적용하기 전에 이 UUID를 조회하세요.

downloads-tui-inspect-the-pending-action-s-result-first = 먼저 대기 중인 동작의 결과를 확인하세요.

downloads-tui-pause-the-job-to-edit-it-mirrors = 편집하려면 작업을 일시 중지하세요. 미러에는 지정된 SHA-256 참조값이 필요합니다.

downloads-tui-cancellation-is-unavailable-in-this-state = 현재 상태에서는 취소할 수 없습니다.

downloads-tui-pause-or-stop-the-job-before-changing = 링크를 변경하기 전에 작업을 일시 중지하거나 중지하세요.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = 재개할 체크포인트가 없습니다. 작업 상태가 허용하면 R 키로 처음부터 다시 시작할 수 있습니다.

downloads-tui-action-unavailable-in-this-state-wait-for = 현재 상태에서는 이 동작을 사용할 수 없습니다. 확인을 기다리거나 상세 정보를 조회하세요.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    크기를 40×14 이상으로 조정하세요.
    q: 클라이언트 닫기

downloads-tui-filter-queues = 대기열 필터

downloads-tui-apply-options = 옵션 적용

downloads-tui-queue-and-options = 대기열 및 옵션

downloads-tui-add-download-2 = 다운로드 추가

downloads-tui-help = 도움말

downloads-tui-connected = 연결됨

downloads-tui-connecting = 연결 중...

downloads-tui-cancel-this-download = 이 다운로드를 취소할까요?

downloads-tui-the-transfer-will-stop-the-partial-file = 전송이 중지됩니다. 부분 파일은 보존됩니다.

downloads-tui-c-confirm-cancellation-esc-back = c  취소 확정     Esc  뒤로

downloads-tui-restart-from-zero = 처음부터 다시 시작할까요?

downloads-tui-the-previous-partial-file-is-kept = 기존 부분 파일은 보존됩니다.

downloads-tui-r-confirm-restart-esc-back = R 다시 시작 확정  Esc 뒤로

downloads-tui-downloads-will-continue-in-the-daemon = 전송은 백그라운드에서 계속됩니다.

downloads-tui-q-enter-close-client-esc-back = q / Enter  클라이언트 닫기     Esc  뒤로

downloads-tui-f7-automations-weekly-schedule = F7          자동화: 주간 일정

downloads-tui-f6-manual-profile-control-in-downloads = F6          다운로드 화면에서 프로필 수동 제어

downloads-tui-a-add-an-http-https-download = a           HTTP/HTTPS 다운로드 추가

downloads-tui-settings-keeps-the-current-form = ,           설정(현재 양식 유지)

downloads-tui-literal-name-uuid-search-enter-applies = /           이름·UUID 문자열 검색. Enter 적용

downloads-tui-t-state-f-queue-newer-older-f5 = t 상태  f 대기열  [ 최신 쪽  ] 이전 쪽  F5 첫 페이지

downloads-tui-up-down-select-pageup-pagedown-scroll = ↑/↓         선택  PageUp/PageDown 스크롤

downloads-tui-enter-inspect-selection = Enter       선택 항목 상세 보기

downloads-tui-c-cancel-selection-with-confirmation = c           선택 항목 취소(확인 필요)

downloads-tui-s-start-a-job-saved-in-queue = s           대기열에 저장한 작업 시작

downloads-tui-p-pause-and-save-pending-writes = p           일시 중지하고 대기 중인 쓰기 저장

downloads-tui-r-resume-after-revalidation = r           재검증 후 재개

downloads-tui-r-restart-from-zero-confirm = R           처음부터 다시 시작(확인)

downloads-tui-u-change-link-and-restart-confirm = u           링크를 변경하고 다시 시작(확인)

downloads-tui-o-m-policy-mirrors = o / m       정책 / 미러

downloads-tui-g-shared-profile-limits = g           프로필 공유 제한

downloads-tui-tab-next-field-in-the-form = Tab         양식의 다음 항목

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      편집 중인 항목 지우기

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  작업을 중지하지 않고 연결 종료

downloads-tui-esc-enter-back = Esc / Enter 뒤로

downloads-tui-selected-uuid-outside-page-enter-inspects = 선택한 UUID가 이 페이지에 없습니다. Enter로 상세 정보를 확인하세요.

downloads-tui-f5-inspect-this-uuid = F5 이 UUID 조회

downloads-tui-awaiting-acknowledgement-durable-barrier = 접수 확인 또는 영구 저장 완료 대기 중

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C 클라이언트 닫기

downloads-tui-n-prepare-new-download-esc-keep-receipt = n 새 다운로드 준비
    Esc 접수 기록을 보존하고 뒤로

downloads-tui-search-type-enter-apply-esc-finish-editing = 검색: 입력  Enter 적용  Esc 편집 종료

downloads-tui-r-confirm-restart-esc-enter-back = R: 다시 시작 확정  Esc/Enter: 뒤로

downloads-tui-c-confirm-cancellation-esc-enter-back = c: 취소 확정  Esc/Enter: 뒤로

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter: 클라이언트 닫기  Esc: 뒤로

downloads-tui-esc-enter-back-2 = Esc/Enter: 뒤로

downloads-tui-f5-refresh-h-library-esc-back-q = F5 새로 고침  h 라이브러리  Backspace/Esc 뒤로  q 종료

downloads-tui-f6-profile-a-add-l-links-b = F6 프로필  a 추가  l 링크  b 대기열
    h 라이브러리  , 설정  / 검색  g  ?  q

downloads-tui-schedule-review-disable-f7-blocked = 일정: F7 검토/비활성화 | 접수 차단됨

downloads-tui-profile-status-pending-f6 = 프로필 상태 확인 대기 | F6

downloads-tui-profile-pausing-f6-barriers = 프로필 일시 중지 처리 중 | F6 | 쓰기 완료 대기

downloads-tui-profile-paused-f6-queue-waiting = 프로필 일시 중지됨 | F6 | 대기열 대기 중

downloads-tui-all = 전체

downloads-tui-unavailable = 사용 불가

downloads-tui-loading = 불러오는 중

downloads-tui-error = 오류

downloads-tui-changed-f5 = 변경됨: F5

downloads-tui-draft-search-enter-applies = 검색어 편집 중: Enter로 적용

downloads-tui-reading-the-daemon-catalog = 다운로드 불러오는 중…

downloads-tui-f5-retries-no-resident-jobs-does-not = F5 키를 눌러 새로 고치세요.

downloads-tui-no-rows-in-this-scope = 이 범위에는 항목이 없습니다.

downloads-tui-review-search-state-queue-or-press-f5 = 검색어, 상태, 대기열을 확인하거나 F5로 첫 페이지를 여세요.

downloads-tui-your-next-download-starts-here = 여기서 새 다운로드를 시작할 수 있습니다.

downloads-tui-press-a-to-enter-a-url-and = a 키를 눌러 URL과 저장할 파일을 입력하세요.

downloads-tui-the-same-queue-is-available-on-the = 데스크톱에서도 같은 대기열을 사용할 수 있습니다.

downloads-tui-record-retired-f5-refreshes = 삭제된 기록입니다. F5 새로 고침

downloads-tui-wait-review-schedule = 대기 중: 일정 검토 필요

downloads-tui-wait-profile-pause = 대기 중: 프로필 일시 중지

downloads-tui-name = 이름

downloads-tui-state-received = 상태 / 받은 크기

downloads-tui-state = 상태

downloads-tui-received-total = 받은 크기 / 전체 크기

downloads-tui-record-retired = 삭제된 기록

downloads-tui-it-contains-no-executable-job-or-file = 실행 가능한 작업이나 파일 위치가 포함되어 있지 않습니다.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h 라이브러리  F5 접수 기록 확인  Backspace/Esc 뒤로

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5로 같은 UUID를 다시 확인합니다. Esc를 누르면 선택을 유지하고 돌아갑니다.

downloads-tui-unknown = 알 수 없음

downloads-tui-saving-pending-writes-before-confirming-the-pause = 일시 중지를 확정하기 전에 대기 중인 쓰기를 저장하는 중입니다.

downloads-tui-calculated-sha-256 = 계산한 SHA-256:

downloads-tui-supplied-reference-sha-256 = 지정된 SHA-256 참조값:

downloads-tui-a-match-does-not-establish-authenticity = 참조값과 일치해도 진위가 보증되지는 않습니다.

downloads-tui-local-fingerprint-without-reference-comparison = 로컬 지문입니다. 참조값과 대조하지 않았습니다.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = 표시용 진단 정보를 줄였습니다. 비공개 기록은 유지됩니다.

downloads-tui-esc-back = Backspace/Esc: 뒤로

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = 복구 중 { $count }개

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = 받음: { $received } B · 영구 저장: { $durable } B

downloads-tui-filter-all = 전체

downloads-tui-page-newer = 최근 항목

downloads-tui-page-older = 이전 항목

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t 상태  f 대기열  [ { $newer }  ] { $older }  F5

downloads-tui-size-unknown = 알 수 없음

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = 사용자 지정

downloads-tui-origin-global = 전체 설정에서 상속

downloads-tui-origin-global-revision = 전체 설정 r{ $revision }

downloads-tui-origin-profile = 프로필 { $id } r{ $revision }

downloads-tui-origin-batch = 묶음 { $id } r{ $revision }

downloads-tui-origin-queue = 상속한 대기열 { $id } r{ $revision }

downloads-tui-origin-mixed = 항목별 설정 출처

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = 기록을 불러오는 중…

downloads-tui-record-unavailable = 이 화면에서는 기록을 볼 수 없습니다.

downloads-tui-loading-record-revision = 기록 리비전을 불러오는 중…

downloads-tui-record-observation = 마지막으로 확인한 기록 리비전

downloads-tui-metrics = { $rate } | 스트림 { $streams }개 | 남은 시간 { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = 저장 위치: { $value }

downloads-tui-detail-source = 출처: { $value }

downloads-tui-detail-received = 받음: { $value }

downloads-tui-detail-durable = 영구 저장된 바이트: { $bytes }

downloads-tui-detail-generation = 세대: { $generation }

downloads-tui-priority-low = 낮음

downloads-tui-priority-normal = 보통

downloads-tui-priority-high = 높음

downloads-tui-detail-queue = 대기열 및 우선순위: { $id } / { $priority }

downloads-tui-detail-policy-origin = 적용된 정책: { $origin }

downloads-tui-detail-directory-origin = 적용된 디렉터리: { $origin }

downloads-tui-origin-mode = 모드: { $origin }

downloads-tui-origin-streams = 스트림: { $origin }

downloads-tui-origin-rate = 속도: { $origin }

downloads-tui-detail-verification = 검증: { $value }

downloads-tui-public-technical-message = 공개용 기술 정보: { $value }

downloads-tui-public-technical-action = 공개용 기술 조치: { $value }

downloads-tui-detail-transfer-policy = 모드: { $mode } · 상한: { $ceiling }

downloads-tui-rate-unlimited = 작업별 제한 없음(공유 제한은 적용됨)

downloads-tui-detail-rate-cap = 작업 속도 제한: { $rate }

downloads-tui-detail-mirrors = 미러(처음부터 다시 시작, SHA-256 필요): { $value }

downloads-gui-all-queues = 모든 대기열

downloads-gui-alternatives = 대체 원본…

downloads-gui-applied-policy = 적용된 정책

downloads-gui-back = 뒤로

downloads-gui-cancel-confirm = 취소 확정

downloads-gui-cancel-confirm-label = 다운로드 취소 확정

downloads-gui-cancel-download = 다운로드 취소

downloads-gui-catalog-draft = 검색창에서 Enter 키를 누르면 변경 사항이 적용됩니다.

downloads-gui-catalog-pending = 다운로드 새로 고치는 중…

downloads-gui-catalog-stale = 카탈로그가 변경되었습니다. 첫 페이지부터 새로 고치세요. 검색어와 상세 정보는 유지됩니다.

downloads-gui-change-link = 링크 변경…

downloads-gui-concurrency-label = 동시 전송 수 결정

downloads-gui-connected = 연결됨

downloads-gui-connected-stale = 연결됨 · 최신 상태 아님

downloads-gui-connecting = 연결 중…

downloads-gui-control-barrier = 쓰기 완료 대기 중. 최종 상태 미확정

downloads-gui-control-indeterminate = 결과를 알 수 없습니다. 재시도하기 전에 현재 상태를 확인하세요

downloads-gui-control-reconciled = 현재 상태를 확인했습니다. 원래 요청의 접수 여부는 미확인입니다

downloads-gui-destination = 저장 위치

downloads-gui-destination-origin = 저장 위치의 설정 출처

downloads-gui-detail-elsewhere = 선택한 상세 정보는 이 페이지 밖에 있습니다. 페이지를 바꿔도 작업이 취소되거나 기록이 삭제되지 않습니다.

downloads-gui-diagnostic-abbreviated = 표시용 진단 정보를 줄였습니다. 비공개 기록은 유지됩니다.

downloads-gui-durable-label = 디스크에 영구 저장됨

downloads-gui-empty-help = 필터나 검색어를 변경하고 새로 고치거나 위에서 링크를 추가하세요.

downloads-gui-empty-title = 이 결과에 다운로드가 없습니다

downloads-gui-eta-label = 예상 남은 시간

downloads-gui-eta-unavailable = 추정할 수 없음

downloads-gui-expected-sha256 = 지정된 SHA-256 참조값

downloads-gui-field-options = 항목별 실제 적용 옵션…

downloads-gui-filter-by-queue = 대기열로 다운로드 필터링

downloads-gui-filter-by-state = 상태로 다운로드 필터링

downloads-gui-inspect-by-id = UUID로 상세 보기

downloads-gui-inspected-id = 조회한 UUID

downloads-gui-inspection-not-observed = 현재 제어 화면에서 이 UUID가 관측되지 않았습니다. 새로 고쳐 기록을 확인하세요. 보이지 않는 것만으로 삭제된 것은 아닙니다.

downloads-gui-inspection-unconfirmed = 상세 정보를 확인하지 못했습니다

downloads-gui-list-keyboard = 방향키로 행을 이동하고 Space로 다운로드 표시를 전환합니다. 각 행의 표시 버튼으로도 선택할 수 있습니다. 동작을 선택하면 내용을 검토할 수 있습니다. Enter는 개요, S는 저장된 작업 시작, P는 일시 중지, R은 재개, Shift+R은 처음부터 다시 시작하는 화면을 엽니다.

downloads-gui-loading-help = 이 프로필의 대기열과 기록을 불러오고 있습니다.

downloads-gui-loading-title = 다운로드 불러오는 중

downloads-gui-local-sha256 = 로컬 SHA-256 지문

downloads-gui-lookup-label = 기록 조회

downloads-gui-lookup-pending = 선택한 UUID를 조회 중입니다. 응답을 받을 때까지 이전 상세 정보를 유지합니다.

downloads-gui-mirrors-empty = 대체 원본이 설정되지 않았습니다

downloads-gui-mirrors-label = 대체 원본

downloads-gui-newer = 최근 항목

downloads-gui-older = 이전 항목

downloads-gui-operation-busy = 현재 동작의 결과를 확인한 뒤 다음 요청을 보내세요.

downloads-gui-options = 옵션…

downloads-gui-origin = 출처

downloads-gui-overview = 개요

downloads-gui-overview-accessible = 다운로드 개요

downloads-gui-pausing = 일시 정지 중…

downloads-gui-payload-cap-label = 페이로드 속도 제한

downloads-gui-payload-unlimited = 작업별 제한 없음

downloads-gui-queue-options = 대기열 및 우선순위…

downloads-gui-queue-priority-label = 대기열 / 우선순위

downloads-gui-queue-unavailable = 대기열을 사용할 수 없음

downloads-gui-received = 받은 데이터

downloads-gui-recovery-cancelled = 다운로드가 취소되었습니다. 처음부터 다시 시작해도 기존 임시 파일은 보존됩니다.

downloads-gui-recovery-held = 대기열에 저장했습니다. ‘시작’을 선택하기 전에는 다운로드하지 않습니다. 옵션을 수정하거나 취소할 수 있습니다.

downloads-gui-recovery-mismatch = 지문이 참조값과 일치하지 않습니다. 임시 파일은 보존되었으며 게시되지 않았습니다. 다시 다운로드하기 전에 참조값을 확인하세요.

downloads-gui-recovery-pausing = 일시 중지하기 전에 대기 중인 쓰기를 저장하고 있습니다.

downloads-gui-recovery-resumable = 저장된 데이터를 재사용할 수 있습니다. 재개 시 파일과 서버를 다시 확인한 뒤 계속합니다.

downloads-gui-recovery-unavailable = 유효한 재개 체크포인트가 없습니다. 기존 임시 파일을 보존하고 처음부터 다시 시작할 수 있습니다.

downloads-gui-refresh = 새로 고침

downloads-gui-refresh-first = 첫 페이지 새로 고침

downloads-gui-resources = 리소스

downloads-gui-resources-accessible = 프로필 제한 및 논리 저장 공간 사용량

downloads-gui-restart = 처음부터 다시 시작…

downloads-gui-restart-confirm = 재시작 확인

downloads-gui-restart-confirm-label = 처음부터 다시 시작 확정

downloads-gui-retired-label = 기록이 삭제되었습니다

downloads-gui-retired-record = 삭제된 기록

downloads-gui-retry-stale = 작업 상태가 변경되었거나 연결이 끊어졌습니다. 다시 시작하기 전에 상태를 확인하세요.

downloads-gui-search = 검색

downloads-gui-search-accessible = 이름이나 UUID로 다운로드 검색. Enter 적용

downloads-gui-sections = 섹션

downloads-gui-settings-shortcut = 설정, Ctrl+쉼표

downloads-gui-status = 상태

downloads-gui-record-inspected = 기록 조회 완료 · 리비전 { $revision }

downloads-gui-streams-label = 활성 스트림 / 상한

downloads-gui-switch-language = 언어 변경

downloads-gui-throughput-label = 유효 전송 속도

downloads-gui-transfer-mode = 전송 모드

downloads-gui-unread-help = 로컬 서비스 연결을 확인하고 목록을 새로 고치세요.

downloads-gui-unread-title = 다운로드를 표시할 수 없습니다

downloads-gui-verification-label = 대조

downloads-gui-your-downloads = 내 다운로드

downloads-gui-inspect-current = 현재 상태 확인

downloads-gui-job-operation = 작업 동작

downloads-gui-keyboard-help = Ctrl+N 추가 · Ctrl+F 검색 · ↑↓ 선택 · Enter 상세 · Ctrl+PageUp/PageDown 최신/이전 페이지 · Ctrl+R 첫 페이지 · S 시작 · P 일시 중지 · R 재개. 화면을 닫아도 다운로드는 계속됩니다.

downloads-gui-pending-configuration = 설정 확인을 기다리는 중입니다. 편집한 항목은 유지됩니다.

downloads-gui-pending-links = 링크 묶음의 확인을 기다립니다. 묶음의 항목과 이 다운로드 초안은 유지됩니다.

downloads-gui-pending-resources = 자원 설정 확인을 기다리는 중입니다. 편집한 항목은 유지됩니다.

downloads-gui-reconnect = 다시 연결

downloads-gui-reconnected-catalog = 다시 연결했습니다. 카탈로그를 새로 고치세요. 페이지와 검색어는 유지됩니다.

downloads-gui-reconnected-detail = 다시 연결했습니다. 이 UUID를 다시 조회하세요. 마지막으로 확인한 상태는 유지됩니다.

downloads-gui-actions-aria = 동작: { $name }

downloads-gui-cancel-description = 취소: { $name }. 다운로드가 중지됩니다. 부분 파일과 완료된 파일은 보존됩니다.

downloads-gui-close = 닫기

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · 기록 삭제됨 r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = 전체

downloads-gui-filter-state = 상태: { $state }

downloads-gui-inspection-error = { $detail } 다운로드를 시작하지 않고 재시도하려면 이 기록을 새로 고치세요.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = 묶음 { $id } r{ $revision }

downloads-gui-origin-custom = 사용자 지정

downloads-gui-origin-global = 전체 설정에서 상속

downloads-gui-origin-global-revision = 전체 설정 r{ $revision }

downloads-gui-origin-mixed = 항목별 설정 출처

downloads-gui-origin-profile = 프로필 { $id } r{ $revision }

downloads-gui-origin-queue = 대기열 { $id } r{ $revision }에서 상속

downloads-gui-payload-cap = { $rate }바이트/초

downloads-gui-policy-origins = 모드: { $mode } · 스트림: { $streams } · 속도: { $rate }

downloads-gui-priority-high = 높음

downloads-gui-priority-low = 낮음

downloads-gui-priority-normal = 보통

downloads-gui-problem-technical = 원래 진단 메시지 발췌(미번역): { $message } · 원래 조치: { $action }

downloads-gui-profile-summary = 프로필: { $profile } · 활성: { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / 알 수 없음

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = 대기 중인 작업 복구 중: { $pending }. 복구가 끝난 뒤 다운로드를 변경하세요.

downloads-gui-retired-detail = 삭제된 기록 · { $id } · r{ $previous } → r{ $revision } · 접수 번호 { $sequence }. 대기 중인 동작이 끝나면 라이브러리에서 접수 기록을 엽니다. 실행할 작업은 없습니다.

downloads-gui-retry-description = 다시 시작: { $name }. 처음부터 다운로드합니다. 기존 임시 파일은 별도로 보존합니다. 받은 크기: { $received } · 디스크에 영구 저장됨: { $durable }.

downloads-gui-row-retired = 기록 { $id }은 삭제되었습니다. 접수 기록을 조회하거나 카탈로그를 새로 고치세요.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = 결과: { $filter }

downloads-gui-scope-queue = 결과: { $filter } · 대기열 { $queue }

downloads-gui-scope-queue-search = 결과: { $filter } · 대기열 { $queue } · 검색: { $search }

downloads-gui-scope-search = 결과: { $filter } · 검색: { $search }

downloads-gui-search-placeholder = 이름 또는 UUID로 검색

downloads-gui-shown = 표시: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/초

downloads-units-seconds = { $seconds } 초

downloads-units-minutes = { $minutes } 분 { $seconds } 초

downloads-units-hours = { $hours } 시간 { $minutes } 분 { $seconds } 초

downloads-gui-keyboard-settings = Tab으로 전송, 프로필, 자원, 브라우저 연동을 이동합니다. Ctrl+쉼표로 설정을 엽니다.

downloads-gui-keyboard-library = Ctrl+F 검색 · ↑↓ 선택 · Enter 상세 · Esc 뒤로. 파일이나 파일 위치는 직접 선택해야 열립니다. 기록을 삭제해도 파일은 보존됩니다.

downloads-gui-keyboard-schedule = Tab으로 요일, 시간, 시간대, 동작을 이동합니다. Ctrl+Enter로 비활성 상태로 저장하고 Ctrl+Shift+P로 미리 보기를 요청합니다. F5는 입력을 유지하고 상태와 리비전을 갱신하며 Esc는 초안을 유지하고 돌아갑니다. 비활성화해도 재개되지 않습니다.

downloads-gui-keyboard-queues = Ctrl+Shift+Q 대기열 · Tab 동작 간 이동 · Esc 뒤로. 우선순위는 접수 기회를 배분하며 대역폭은 바꾸지 않습니다. 닫아도 데몬은 계속 실행됩니다.

downloads-gui-keyboard-links = Ctrl+Shift+N 링크 · Ctrl+O 파일 가져오기 · Ctrl+Enter 검토 · Space 포함 · Enter 편집 · Esc 뒤로. 가져오거나 붙여 넣어도 다운로드가 시작되지 않습니다.

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = 클라이언트 연결이 끊어졌습니다. 데몬은 작업을 유지합니다.

downloads-cli-wait-timeout = 대기 시간이 초과되었습니다. 데몬은 작업을 유지합니다.

completion-cli-about = 셸 자동 완성 스크립트를 표준 출력에 씁니다. 생성 과정에서 설치하거나 데몬을 시작하지 않습니다.

completion-cli-shell = 스크립트를 불러올 셸.

completion-cli-script-only = 자동 완성 출력은 셸 스크립트입니다. 생성하려면 --json 옵션을 생략하세요.

completion-cli-write-failed = 자동 완성 스크립트를 쓸 수 없습니다

completion-cli-no-directory-match = 일치하는 디렉터리가 없습니다

downloads-help-root = Liquid — 로컬 데몬으로 다운로드 관리

downloads-help-exits = TUI를 종료하거나 --wait 대기를 중단하면 클라이언트 연결만 끊기고 작업은 유지됩니다. 종료 코드: 0 성공, 1 실패, 2 인자, 3 사용자 조치 필요, 4 데몬/프로토콜, 5 시간 초과.

downloads-help-url = HTTP/HTTPS 원본 URL.

downloads-help-output = 저장할 파일의 경로. 기존 파일은 덮어쓰지 않습니다.

downloads-help-queue = 대기열 UUID. 생략한 항목은 값을 상속합니다.

downloads-help-queue-revision = 처음 접수할 때의 대기열 리비전. 생략하면 재시도 시 일관성을 확인하기 위해 리비전을 조회합니다.

downloads-help-filename = 상속할 디렉터리 안의 파일 이름. 경로를 입력하지 마세요.

downloads-help-sha = SHA-256 참조값(16진수 64자리). 게시 전 값이 일치해야 합니다.

downloads-help-hold = 시작하지 않고 저장합니다. 다운로드를 시작하려면 liquid start UUID 명령을 실행하세요.

downloads-help-wait = 결과를 기다립니다. 일시 중지 시 종료 코드는 3입니다. Ctrl+C는 연결만 끊습니다.

downloads-help-timeout = --wait 대기 시간은 1~31536000초입니다. 시간이 초과되어도 다운로드는 계속됩니다.

downloads-help-inherit-mode = 전송 모드를 상속합니다.

downloads-help-inherit-streams = 스트림 수 제한을 상속합니다.

downloads-help-inherit-rate = 속도 제한을 상속합니다. --rate 0 값을 지정하면 작업 자체의 제한을 해제합니다.

downloads-help-filter-scope = 목록을 필터링합니다. 작업은 변경하지 않습니다.

downloads-help-filter-missing = 사용 불가: { $id }

downloads-error-rate-scope-capacity = 속도 제한이 사용 중이거나 전송 허용량이 아직 보충 중입니다. 잠시 기다린 뒤 다시 시도하기 전에 작업 상태를 확인하세요. 코드: { $code }.

downloads-error-rate-scope-in-use = 이 작업의 다른 전송이 아직 속도 제한을 사용하고 있습니다. 해당 전송이 끝나면 상태를 새로 고치세요. 코드: { $code }.

downloads-reason-queue-wait = 스트림이 대기열의 속도 제한으로 대기 중입니다.

downloads-reason-budget-wait = 스트림이 로컬 속도 여유분을 기다리고 있습니다.

downloads-cli-signal-unavailable = 인터럽트를 수신할 수 없습니다. 데몬은 계속 실행됩니다.

downloads-selection-mark = 표시

downloads-selection-marked-row = 표시됨 · { $row }

downloads-selection-unmark = 표시 해제

downloads-selection-review = 선택 항목 검토

downloads-selection-apply = 적용

downloads-selection-clear = 선택 해제

downloads-selection-back = 보내지 않고 뒤로

downloads-selection-close = 닫기

downloads-selection-notice = 목록에 있는 리비전에만 적용됩니다. 결과는 다운로드마다 따로 나옵니다. 일시 중지가 접수되어도 디스크 쓰기가 아직 끝나지 않았을 수 있습니다.

downloads-selection-waiting = 데몬의 접수 확인을 기다리고 있습니다.

downloads-selection-unconfirmed = 결과가 확정되지 않았습니다. 다음 동작을 정하기 전에 표시한 각 UUID를 확인하세요. 이 화면을 지워도 명령이 취소되거나 반복되지 않습니다.

downloads-selection-result-title = 선택 항목 결과

downloads-selection-operation = { $action } · 요청 { $request }

downloads-selection-scope = 선택한 다운로드 { $count }개

downloads-selection-target = { $id } · 리비전 { $revision }

downloads-selection-accepted = { $target } · 접수됨: { $state }, 리비전 { $revision }

downloads-selection-invalid = [{ $code }] 서로 다른 UUID를 1~32개 선택하고 각각에 확인한 양의 리비전을 지정하세요.

downloads-selection-full = [{ $code }] 32개를 모두 선택했습니다. 다른 다운로드를 표시하기 전에 기존 표시 하나를 해제하세요.

downloads-selection-duplicate = [{ $code }] 같은 UUID가 두 번 포함됐습니다. 각 UUID는 한 번만 지정하세요.

downloads-selection-uncertain-error = [{ $code }] 결과가 미확정입니다. 다른 동작을 정하기 전에 이 UUID를 확인하세요.

downloads-selection-not-attempted = [{ $code }] 앞선 결과가 확정되지 않아 이 다운로드에는 동작을 적용하지 않았습니다.

downloads-selection-tui-hint = Space 표시   M 검토

downloads-selection-tui-review-keys = ←/→ 동작   ↑/↓ 스크롤   Enter 검토   X 지우기   Esc 뒤로

downloads-selection-tui-confirm-keys = Y 적용   Esc 뒤로

downloads-selection-tui-read-keys = ↑/↓ 스크롤   X 지우기   Esc 뒤로

downloads-selection-tui-pending-keys = ↑/↓ 스크롤   Esc 뒤로

downloads-selection-tui-offline = 연결을 새로 고치고 프로필 복구가 끝난 뒤 보내세요.

downloads-selection-tui-empty = 표시한 다운로드가 없습니다. 뒤로 가서 각 행에서 Space 키로 표시하세요.

downloads-selection-cli-help = 특정 작업 리비전에 적용할 동작을 검토합니다. --apply 옵션을 지정하기 전에는 보내지 않습니다.

downloads-selection-cli-targets = 처리 순서대로 지정한 중복 없는 UUID@REV 항목 1~32개.

downloads-selection-cli-apply = 검토한 리비전만 정확히 한 번 보냅니다. 개별 행이 실패할 수 있습니다.

downloads-selection-cli-preview = 로컬 검토 결과입니다. 보내려면 같은 인자에 --apply 옵션을 붙여 다시 실행하세요.

downloads-gui-start-title = 첫 다운로드

downloads-gui-start-caption = 여기에 링크를 끌어 놓거나 URL을 붙여넣으세요.

downloads-gui-paste = 링크 붙여넣기

downloads-gui-keys = 키보드 단축키

downloads-gui-active = 진행 중

downloads-gui-activity = 활동

downloads-gui-files = 파일

downloads-gui-origins = 소스

downloads-gui-job-options = 옵션

downloads-gui-all-actions = 작업 검색

downloads-gui-clear-search = 필터 지우기

downloads-gui-global-speed = 전체 속도

downloads-gui-protocols = 기타 프로토콜

downloads-gui-close-notice = 이 창을 닫아도 전송은 계속됩니다.
