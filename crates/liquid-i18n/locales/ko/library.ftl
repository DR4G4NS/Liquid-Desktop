## Library. Missing translations use the English catalog.

library-common-cursor-stale = 라이브러리가 바뀌었습니다. 검색어를 유지하고 첫 페이지로 돌아가세요. ({ $code })

library-common-invalid-query = 질의를 확인하세요. 검색어는 최대 256바이트이며 페이지당 기록 수는 1~32개입니다. ({ $code })

library-common-conflict = 기록이 변경되었습니다. 다른 작업을 확정하기 전에 현재 리비전을 확인하세요. ({ $code })

library-common-retired = 기록이 퇴역했습니다. 수락 기록과 파일은 유지됩니다. ({ $code })

library-common-not-found = 이 기록이 없습니다. 라이브러리를 새로 고치고 다른 UUID를 선택하세요. ({ $code })

library-common-not-retirable = 이 작업은 아직 실행하거나 복구할 수 있습니다. 워커가 없고 완료되었거나 취소된 기록만 퇴역시킬 수 있습니다. ({ $code })

library-common-not-in-library = 기록이 현재 라이브러리 필터 범위 밖에 있습니다. 현재 상태를 확인하세요. ({ $code })

library-common-invalid-path = 지원하지 않는 로컬 위치입니다. 절대 경로와 유형을 확인하세요. ({ $code })

library-common-missing = 파일 또는 디렉터리를 더 이상 사용할 수 없습니다. 원래 위치를 복원하거나 대상 경로를 확인하세요. ({ $code })

library-common-access-denied = 이 위치에 접근할 수 없습니다. 다시 작업을 요청하기 전에 권한을 확인하세요. ({ $code })

library-common-artifact-unavailable = 위치를 확인하지 못했습니다. 파일과 해당 디렉터리를 확인하세요. ({ $code })

library-common-artifact-changed = 현재 대상이 바뀌었습니다. 열기 전에 확인하세요. 내용은 검증하지 않았습니다. ({ $code })

library-common-not-published = 게시된 파일을 식별할 정보가 부족합니다. 디렉터리는 별도 작업으로 열 수 있습니다. ({ $code })

library-common-local-busy = 로컬 작업이 대기 중입니다. 반복하지 말고 결과를 기다리세요. ({ $code })

library-common-local-unavailable = 로컬 워커를 사용할 수 없습니다. 열기 요청이 이미 제출되었을 수 있습니다. 자동으로 다시 시도하지 마세요. ({ $code })

library-common-local-unsupported = 이 플랫폼의 네이티브 열기 기능은 검증되지 않았습니다. 열지 않고 검사하거나 상세 화면에 표시된 위치를 사용하세요. ({ $code })

library-common-local-rejected = 시스템이 작업을 수락하지 않았습니다. 다시 요청하기 전에 위치를 확인하세요. ({ $code })

library-common-local-service-unavailable = 이 작업에 필요한 데스크톱 서비스를 사용할 수 없습니다. 세션의 데스크톱 포털이나 파일 관리자를 확인하세요. ({ $code })

library-common-local-cancelled = 데스크톱 포털이 요청을 취소했습니다. 파일이나 디렉터리를 열려는 경우에만 다시 요청하세요. ({ $code })

library-common-local-outcome-unknown = 데스크톱의 확인 응답이 끊겼습니다. 다시 요청하기 전에 앱이 열렸는지 확인하세요. Liquid는 자동으로 다시 시도하지 않습니다. ({ $code })

library-common-public-diagnostic = { $guidance }
    공개 메시지: { $message }
    공개 작업: { $action }
    { $notice }

library-common-completed = 완료됨

library-common-history = 기록

library-common-date-not-recorded = 날짜 기록 없음

library-common-date-unavailable = 지원 범위를 벗어난 날짜

library-common-recorded-utc = { $date } UTC

library-common-open-file = 파일 열기

library-common-reveal-file = 파일 위치 표시

library-common-open-directory = 디렉터리 열기

library-common-probe = 열지 않고 검사

library-common-dispatch = 시스템에 제출

library-common-validated = 앱을 열지 않고 확인했습니다. 내용은 검증하지 않았습니다.

library-common-submitted = 시스템에 제출했습니다. 열렸는지는 확인되지 않았으며 내용은 검증하지 않았습니다.

library-common-receipt = 기록을 퇴역시켰습니다: { $id } r{ $previous } → r{ $revision }, 순번 { $sequence }

library-common-receipt-scope = 실행 가능한 작업이나 위치가 없는 작업 접수 기록입니다. 조회해도 다운로드를 시작하거나 앱을 열지 않습니다.

library-common-local-result = 로컬 작업: { $id } r{ $revision }, { $action }, { $mode }

library-cli-page = 라이브러리 r{ $revision }: { $first }~{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = 이전 기록 커서: { $cursor }

library-cli-newer = 최신 기록 커서: { $cursor }

library-cli-transport = 응답을 확인하지 못했습니다. 같은 범위를 새로 고친 뒤 다시 시도하세요. 기술 진단: { $detail }

library-cli-local-pending = 로컬 작업 결과가 확인되지 않았습니다. 시스템에 이미 제출되었을 수 있습니다. 자동으로 다시 시도하지 마세요.

library-cli-artifact-target = 관측 시점의 위치: { $id } r{ $revision }: { $path }

library-cli-help-about = 라이브러리와 기록을 조회하고 로컬 작업을 명시적으로 요청합니다.

library-cli-help-list = 완료된 파일을 표시합니다. --history 옵션은 취소, 실패, 중단된 작업도 포함합니다.

library-cli-help-inspect = 파일을 열지 않고 기록 또는 퇴역 접수 기록을 확인합니다.

library-cli-help-retire = 기록만 퇴역시킵니다. 파일과 수락 시점의 식별 정보는 유지합니다.

library-cli-help-open = 게시된 파일을 열도록 요청합니다. --probe 옵션은 검사만 합니다.

library-cli-help-locate = 게시된 파일의 위치를 보여 주도록 요청합니다. --probe 옵션은 검사만 합니다.

library-cli-help-open-directory = 파일 자체를 여는 작업과 별도로 대상 디렉터리를 열도록 요청합니다.

library-cli-help-id = 정확한 기록 UUID입니다.

library-cli-help-revision = 명시적으로 지정하는 관측된 리비전입니다. 자동으로 교체하지 않습니다.

library-cli-help-history = 취소, 실패, 중단된 기록을 포함합니다.

library-cli-help-search = 이름 또는 전체 UUID입니다. 퇴역한 UUID는 기술 접수 기록만 반환합니다.

library-cli-help-limit = 페이지 크기는 1~32개입니다.

library-cli-help-cursor = 라이브러리가 반환한 이전/최신 기록용 JSON 커서입니다. 검색어, 필터, 페이지 크기를 유지합니다.

library-cli-help-probe = 앱을 열거나 파일 내용을 검증하지 않고 검사합니다.

library-gui-finish-pending = 다른 접수 기록을 확인하기 전에 대기 중인 작업을 끝내거나 현재 확인 화면에서 기록을 유지하세요.

library-gui-reconnected = 다시 연결했습니다. 다른 작업을 수행하기 전에 라이브러리를 새로 고치세요. 검색어, 확인 내용, 위치는 유지됩니다.

library-gui-retired = 기록을 퇴역시켰습니다. 최종 파일과 부분 파일은 유지됩니다. 결과를 새로 고쳐 계속하세요.

library-gui-unknown-size = 크기 알 수 없음

library-gui-record = 라이브러리 기록

library-gui-back-results = 결과로 돌아가기

library-gui-receipt-limit = 이 접수 기록에는 작업 식별 정보가 남습니다. 실행 가능한 작업이나 파일 위치는 포함하지 않습니다. 조회해도 새 다운로드를 시작하지 않습니다.

library-gui-select-record = 기록을 선택하세요.

library-gui-unknown = 알 수 없음

library-gui-integrity-history = 게시 및 무결성 기록은 과거의 결과입니다. 현재 파일을 검사하면 식별 정보와 크기를 확인합니다. 내용을 다시 계산하거나 검증하지 않습니다.

library-gui-open-file = 파일 열기

library-gui-reveal-file = 파일 위치 표시

library-gui-probe-file = 식별 정보 및 크기 확인

library-gui-open-directory = 대상 폴더

library-gui-retire = 기록 퇴역…

library-gui-confirm-retirement = 기록 퇴역 확인

library-gui-retirement-scope = 최종 파일과 부분 파일을 유지합니다. 원래 일괄 작업 의도, 접수 기록, 수락된 키도 유지됩니다. WAL이나 이전 백업에서 안전하게 삭제하는 기능은 아닙니다.

library-gui-retire-keep-files = 파일을 유지하고 이 기록 퇴역

library-gui-keep-record = 기록 유지

library-gui-verification-none = 외부 참조값이 제공되지 않았습니다. 로컬에서 계산한 지문만으로는 진위를 입증할 수 없습니다.

library-gui-verification-pending = 기존 참조값과의 비교가 완료되지 않았습니다.

library-gui-verification-matched = 게시 시점에 제공된 참조값과 일치했습니다. 현재 내용이나 진위를 입증하지는 않습니다.

library-gui-verification-mismatch = 참조값이 일치하지 않아 검증된 최종 파일로 게시되지 않았습니다.

library-gui-file-validated-directory = 대상 폴더를 확인했습니다. 파일 내용은 검증하지 않았고 시스템에 열기 요청도 보내지 않았습니다.

library-gui-file-validated = 현재 식별 정보와 크기를 확인했습니다. 내용은 검증하지 않았고 시스템에 열기 요청도 보내지 않았습니다.

library-gui-file-submitted = 시스템이 명시적 요청을 수락했습니다. 앱이 파일을 열거나 표시했는지는 확인되지 않았습니다. 내용은 검증하지 않았습니다.

library-gui-workspace = 라이브러리

library-gui-heading = 라이브러리 및 기록

library-gui-search-label = 이름 또는 UUID로 검색(최대 256바이트)

library-gui-refresh = 새로 고침

library-gui-search-help = 이름이나 전체 UUID를 입력하고 Enter 또는 새로 고침을 누르세요. 퇴역한 UUID는 접수 기록만 표시합니다. 페이지당 최대 32개이며 기록에 없는 날짜는 표시하지 않습니다.

library-gui-query-draft = 편집한 검색어는 아직 이 결과에 적용되지 않았습니다.

library-gui-catalog-stale = 마지막으로 확인한 결과이거나 변경된 결과입니다. 첫 페이지부터 새로 고치세요. 유효한 응답을 받을 때까지 검색어와 위치는 유지됩니다.

library-gui-local-pending = 로컬 작업 결과를 기다립니다. 대기 중에는 다른 열기 요청을 보내지 않습니다.

library-gui-command-pending = 데몬의 응답을 기다립니다. 질의와 선택한 기록은 유지됩니다.

library-gui-local-slow = 시스템 응답이 지연되고 있습니다. 작업은 대기 중입니다. 다른 섹션으로 이동해도 취소되거나 반복되지 않습니다.

library-gui-results = 라이브러리 검색 결과

library-gui-empty = 일치하는 기록이 없습니다. 필터나 검색어를 변경한 뒤 새로 고치세요.

library-gui-receipt-help = 기술 접수 기록입니다. 실행 가능한 작업이나 파일 위치는 보존하지 않습니다. 다른 기록을 보려면 검색어를 바꾸세요.

library-gui-first = 첫 페이지

library-gui-previous = 이전

library-gui-next = 다음

library-gui-file-scope = 로컬 응답이 요청한 작업과 일치하지 않습니다. 열기를 자동으로 반복하지 말고 결과를 확인하세요.

library-gui-page-scope = 라이브러리 응답이 질의 및 페이지 범위와 일치하지 않습니다. 첫 페이지를 새로 고치세요. 이전 결과는 유지됩니다.

library-gui-retirement-scope-error = 접수 기록이 확정한 기록과 일치하지 않습니다. 다시 퇴역시키기로 결정하기 전에 해당 UUID를 확인하세요.

library-gui-artifact-scope = 반환된 대상이 선택한 기록과 일치하지 않습니다. 다른 로컬 작업을 수행하기 전에 라이브러리를 새로 고치세요.

library-gui-unavailable = 아직 결과를 읽지 않았습니다. 데몬에 연결한 뒤 새로 고침을 선택하세요.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = 기록 “{ $name }” 퇴역 · { $id } r{ $revision }

library-gui-history-order = 기록 순서: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = 대상 경로: { $path }

library-gui-recorded-size = 기록된 크기: { $size }

library-gui-hash-completion = 완료 시 SHA-256: { $hash }

library-gui-hash-reference = SHA-256 참조값: { $hash }

library-gui-receipt = 퇴역한 기록 · { $id } · r{ $previous } → r{ $revision } · 접수 번호 { $sequence }

library-tui-help-pending = 작업 결과 대기 중. 중복 실행 없음
    Ctrl+C/q 클라이언트 종료. OS 작업은 계속

library-tui-help-search = Enter 이름 또는 UUID 검색  Esc 입력 유지
    입력 중 h와 쉼표는 문자로 처리

library-tui-help-list = / 검색  t 필터  n 이전 기록  b 최신 기록
    Enter 상세  o 열기  f 위치  d 폴더  x 퇴역
    r 첫 페이지 갱신  Esc 뒤로  , 설정

library-tui-help-receipt = / 이름 또는 UUID 검색  r 갱신  t 필터
    ↑/↓ 스크롤  Esc 뒤로  , 설정
    작업 접수 기록. 읽기 전용

library-tui-help-inspect = ↑/↓ 스크롤  o 열기  f 위치  d 폴더
    x 퇴역  r 갱신  Esc 라이브러리  , 설정

library-tui-help-retire = x 기록 퇴역 확인
    Esc/Enter 기록 유지  ↑/↓ 스크롤

library-tui-help-local = Tab 모드/제출/뒤로  Space 모드 변경
    ↑/↓ 상세  Enter 선택  Esc 뒤로

library-tui-help-diagnostic = ↑/↓ 스크롤  v/Esc/Enter 적용하지 않고 뒤로

library-tui-diagnostic-title = 라이브러리 진단. 현재 문맥 유지

library-tui-diagnostic-open = v 현재 문맥을 유지하고 전체 진단 보기

library-tui-search-label = 이름 또는 UUID로 검색

library-tui-query = { $filter } | { $search }

library-tui-draft-search = 검색 초안: { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }~{ $last } / 기록 { $total }개{ $stale }

library-tui-refresh-required = (새로 고침 필요)

library-tui-no-records = 일치하는 기록이 없습니다. t로 필터를 변경하세요.

library-tui-loading = 라이브러리 기록을 불러오는 중…

library-tui-record-retired = 퇴역한 기록

library-tui-receipt-revisions = 리비전 r{ $previous } → r{ $revision }

library-tui-receipt-sequence = 접수 기록 순번: { $sequence }

library-tui-receipt-identity = 이 접수 기록은 수락한 작업의 식별 정보를 보존합니다.

library-tui-receipt-no-location = 실행 가능한 작업이나 파일 위치는 포함하지 않습니다.

library-tui-receipt-no-effects = 조회해도 다운로드를 시작하거나 앱을 열지 않습니다.

library-tui-receipt-other-query = 다른 기록을 보려면 이름 또는 전체 UUID로 검색하세요.

library-tui-bytes = 받은 바이트: { $received } · 전체 바이트: { $total }

library-tui-unknown = 알 수 없음

library-tui-history-order = 기록 순번 { $ordinal }, 날짜 { $date }

library-tui-historical-evidence = 게시 상태와 해시는 과거의 기록입니다.

library-tui-action-identity-check = 명시적으로 작업을 요청하면 현재 파일의 존재 여부와 식별 정보를 확인합니다.

library-tui-no-content-recheck = 파일을 열거나 검사해도 내용을 다시 검증하지 않습니다.

library-tui-local-hash = 로컬 SHA256: { $hash }

library-tui-reference-hash = 참조 SHA256: { $hash }

library-tui-unavailable = 사용 불가

library-tui-not-supplied = 제공되지 않음

library-tui-verification = 기존 검증 결과: { $verification }

library-tui-retire-title = 라이브러리 기록을 퇴역시킬까요?

library-tui-retire-file-kept = 다운로드한 파일은 유지됩니다.

library-tui-retire-keys-kept = 수락된 일괄 작업 행과 요청 식별 정보는 유지됩니다.

library-tui-retire-no-erasure = 안전한 삭제가 아닙니다. 이전 백업이나 WAL에 기록이 남을 수 있습니다.

library-tui-retire-confirm = [ x 이 기록 퇴역 ]

library-tui-retire-back = Esc/Enter를 누르면 기록을 유지합니다.

library-tui-local-identity = 파일 작업 시 기존에 기록한 식별 정보를 대조합니다.

library-tui-local-unverified = 현재 내용은 검증하지 않습니다.

library-tui-local-mode = 모드: { $mode }

library-tui-probe-submit = [ 검사만 수행. 앱을 열지 않음 ]

library-tui-dispatch-submit = [ 시스템에 제출 ]

library-tui-local-back = [ 기록을 유지하고 뒤로 ]

library-tui-probe-result = 앱을 열지 않고 확인했습니다. 현재 내용은 검증하지 않았습니다.

library-tui-dispatch-result = 시스템에 제출했습니다. 열렸는지는 확인되지 않았으며 현재 내용은 검증하지 않았습니다.

library-tui-local-delayed = 로컬 작업이 지연되고 있습니다. 이미 제출되었을 수 있으니 반복하지 말고 기다리세요.

library-tui-retired-notice = 기록을 퇴역시켰습니다: { $id } r{ $revision }. 파일은 유지됩니다. 첫 페이지를 새로 고치세요.

library-tui-page-mismatch = 라이브러리 페이지 응답이 예상과 다릅니다. 첫 페이지를 새로 고치세요

library-tui-retirement-mismatch = 퇴역 접수 기록이 예상과 다릅니다. 현재 범위를 유지하고 다시 시도하기 전에 확인하세요

library-tui-target-mismatch = 파일 대상이 예상과 다릅니다. 라이브러리 기록을 새로 고치세요

library-tui-local-mismatch = 로컬 작업 결과가 예상과 다릅니다. 다른 작업을 하기 전에 확인하세요

library-tui-no-published-file = 기존 식별 정보로 확인할 수 있는 게시된 파일이 없습니다. 대상 폴더는 별도 작업(d)으로 열 수 있습니다.

library-tui-search-limit = 검색어는 제어 문자 없이 256바이트 이내로 입력하세요

library-tui-cannot-retire = 워커가 없고 완료되었거나 취소된 기록만 퇴역시킬 수 있습니다. 복구 가능한 작업은 먼저 취소하세요.

library-tui-technical = 작업을 완료하지 못했습니다. 현재 범위를 유지하고 확인한 후 다시 시도하세요. 기술 정보(일부 생략될 수 있음): { $detail }

library-cli-cursor-too-long = 커서가 1024바이트를 초과합니다. 라이브러리가 반환한 JSON 커서를 사용하세요.

library-cli-cursor-invalid = 라이브러리가 반환한 JSON 커서를 사용하고 검색어, 필터, 페이지 크기를 유지하세요.

library-common-diagnostic-scroll = ↑/↓ 스크롤 | F5 같은 UUID 확인 | Esc 뒤로

library-gui-archive-empty = 완료된 다운로드가 여기에 표시됩니다.

library-gui-history-empty = 아직 다운로드 기록이 없습니다.
