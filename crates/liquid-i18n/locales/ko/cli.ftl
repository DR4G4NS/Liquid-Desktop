## Cli. Missing translations use the English catalog.

cli-cmd-profiles = 새로 접수하는 작업에 사용할 전송 프로필을 관리합니다.

cli-cmd-profiles-list = 저장한 전송 프로필 목록을 표시합니다.

cli-cmd-profiles-inspect = 전송 프로필의 각 항목과 리비전을 표시합니다.

cli-cmd-profiles-create = 다시 사용할 수 있는 전송 프로필을 만듭니다.

cli-cmd-profiles-edit = 프로필에서 지정한 항목을 수정합니다. 이미 접수한 작업의 옵션은 유지됩니다.

cli-cmd-profiles-remove = 지정한 UUID와 리비전에 해당하는 프로필을 삭제합니다.

cli-cmd-transfer-defaults = 작업이 상속할 전송 기본값을 확인하고 변경합니다.

cli-cmd-transfer-defaults-get = 현재 전송 기본값과 리비전을 표시합니다.

cli-cmd-transfer-defaults-set = 지정한 전송 기본값을 갱신합니다.

cli-cmd-options = 중지된 작업의 옵션을 미리 보거나 적용하거나 초기화합니다.

cli-cmd-options-preview = 작업을 변경하지 않고 실제로 적용되는 옵션과 그 설정 출처를 확인합니다.

cli-cmd-options-apply = 확인한 리비전의 작업에 변경 사항을 적용합니다.

cli-cmd-options-reset = 현재 프로필에서 지정한 항목을 다시 적용합니다. 항목을 모두 생략하면 작업을 변경하지 않습니다.

cli-cmd-links = 링크 묶음을 준비하고 검토한 뒤 접수합니다.

cli-cmd-links-create = 다운로드를 시작하지 않고 링크 묶음을 준비해 저장합니다. UTF-8 파일을 최대 8개까지 읽습니다. 표준 입력을 사용하려면 - 를 지정하세요.

cli-cmd-links-list = 이 프로필에 저장한 링크 묶음 목록을 표시합니다.

cli-cmd-links-inspect = 항목, 선택 상태, 중복 판정 근거, 민감한 정보를 가린 처리 결과를 확인합니다.

cli-cmd-links-queue = 대기 중인 행의 대기열과 옵션을 변경합니다. 이미 접수된 행의 작업은 유지됩니다.

cli-cmd-links-edit = 저장 위치를 수정하거나 이전 URL을 노출하지 않고 새 URL을 지정합니다.

cli-cmd-links-select = ID로 행을 선택하거나 선택 해제합니다. 확인한 묶음 전체에 적용하려면 --all 옵션을 지정하세요.

cli-cmd-links-submit = 선택한 행을 접수합니다. 저장만 하려면 --hold, 전송을 시작하려면 --start 옵션을 지정하세요.

cli-cmd-links-remove = 묶음의 메타데이터를 삭제합니다. 묶음에 속한 작업과 파일은 보존합니다.

cli-cmd-replace-source = 전송 원본을 바꾸고 처음부터 다시 시작합니다. 부분 파일과 대조용 SHA-256 값은 보존합니다.

cli-cmd-renew-source = 같은 내용의 리소스임을 다시 검증한 경우에만 갱신된 링크로 전송을 재개합니다.

cli-cmd-policy = 중지되었거나 대기열에 있는 작업의 정책에서 지정한 항목을 수정합니다.

cli-cmd-mirrors = 대체 전송 원본 목록을 최대 4개까지 새로 지정합니다. URL을 모두 생략하면 목록을 비웁니다.

cli-cmd-limits = 프로필에서 공유하는 제한을 확인하고 변경합니다.

cli-cmd-limits-show = 프로필의 자원 제한과 속도 제한을 표시합니다.

cli-cmd-limits-set = 지정한 제한을 적용합니다. 생략한 항목은 유지합니다.

cli-cmd-storage = 종류별 논리 저장 용량 한도를 확인하거나 변경합니다.

cli-cmd-storage-quotas = 프로필 메타데이터의 한도와 예약 용량을 관리합니다.

cli-cmd-storage-quotas-show = 논리 용량 한도, 사용한 바이트 수, 예약 용량을 표시합니다.

cli-cmd-storage-quotas-set = 바이트 단위의 논리 용량 한도를 갱신합니다. 한도를 낮춰도 기존 예약 용량은 유지됩니다.

cli-cmd-events = 저장된 변경 사항을 NDJSON으로 지켜보고 커서가 만료되면 다시 동기화합니다.

cli-cmd-daemon-stop = 이 프로필의 데몬에 정상 종료를 요청합니다.

cli-cmd-tui = 다운로드, 링크, 대기열, 라이브러리, 설정, 자동화를 조작할 수 있는 대화형 터미널을 엽니다.

cli-arg-id = 확인하거나 변경할 레코드의 UUID.

cli-arg-batch = 검토한 링크 묶음의 UUID.

cli-arg-revision = 확인한 레코드의 리비전. 충돌이 발생하면 현재 리비전을 다시 조회하세요.

cli-arg-name = 클라이언트에 표시할 이름.

cli-arg-directory = 새로 접수하는 작업의 저장 디렉터리.

cli-arg-queue = 대상 대기열의 UUID.

cli-arg-links-create-inherit-directory = 묶음을 준비하는 시점에 대기열의 저장 디렉터리를 사용하고 상속할 옵션을 확정합니다.

cli-arg-links-queue-inherit-directory = 수정한 행을 포함해 대기 중인 모든 행의 디렉터리를 바꿉니다. 파일 이름은 유지합니다.

cli-arg-inputs = 링크가 들어 있는 UTF-8 파일 경로. 표준 입력에서 읽으려면 - 하나만 지정하세요.

cli-arg-output = 저장할 파일의 경로.

cli-arg-url = 리소스의 HTTP 또는 HTTPS URL.

cli-arg-urls = 같은 콘텐츠를 제공하는지 검증할 수 있는 전송 원본의 URL. 최대 4개.

cli-arg-inherit-name = 상속한 디렉터리에 이 파일 이름으로 저장합니다.

cli-arg-options-reset-mode = 현재 프로필의 전송 모드를 다시 적용합니다.

cli-arg-options-reset-streams = 현재 프로필의 스트림 수 제한을 다시 적용합니다.

cli-arg-options-reset-rate = 현재 프로필의 속도 설정을 다시 적용합니다.

cli-arg-transfer-defaults-set-no-directory = 프로필의 기본 디렉터리 설정을 지웁니다.

cli-arg-jobs-control-action = 선택한 항목에 대해 검토하거나 적용할 동작.

cli-arg-jobs-list-state = 작업 상태로 필터링합니다.

cli-arg-jobs-list-search = 이름이나 UUID를 검색할 문자열. 입력한 그대로 검색하며 최대 256바이트입니다.

cli-arg-jobs-list-queue = 대기열 UUID로 필터링합니다. 생략하면 모든 대기열을 포함합니다.

cli-arg-jobs-list-limit = 페이지당 최대 레코드 수. 1~32 사이의 값입니다.

cli-arg-jobs-list-cursor = 이전 페이지에서 받은 JSON 커서. 필터, 검색어, 대기열과 페이지 크기를 그대로 유지하세요.

cli-arg-row = 묶음 안의 행 ID.

cli-arg-links-select-value = 행을 선택하려면 yes, 선택을 해제하려면 no 값을 지정하세요.

cli-arg-links-select-rows = 확인한 행의 ID를 쉼표로 구분해 지정합니다.

cli-arg-links-select-all = 확인한 모든 행에 선택 상태를 적용합니다.

cli-arg-links-submit-hold = 전송을 시작하지 않고 선택한 작업을 저장합니다.

cli-arg-links-submit-start = 접수한 작업의 전송을 시작합니다.

cli-arg-active-jobs = 프로필에서 동시에 실행할 수 있는 작업 수. 1~64이며 초깃값은 4입니다.

cli-arg-global-streams = 이 프로필에서 동시에 사용할 수 있는 최대 스트림 수.

cli-arg-host-streams = 호스트별로 동시에 사용할 수 있는 최대 스트림 수.

cli-arg-volume-writers = 볼륨별로 동시에 데이터를 기록할 수 있는 작업자 수의 상한.

cli-arg-global-rate = 전체 데이터 전송 속도 제한(바이트/초). 0을 지정하면 해제합니다.

cli-arg-host-rate = 호스트별 데이터 전송 속도 제한(바이트/초). 0을 지정하면 해제합니다.

cli-arg-job-json-bytes = 직렬화된 작업에 할당할 최대 용량(바이트).

cli-arg-metadata-bytes = 보조 메타데이터에 할당할 최대 용량(바이트).

cli-arg-ledger-bytes = 저장이 완료된 범위를 기록하는 원장에 할당할 최대 용량(바이트).

cli-arg-event-bytes = 보관할 이벤트에 할당할 최대 용량(바이트).

cli-arg-events-after = 마지막으로 처리한 이벤트의 순서 번호.

cli-arg-events-format = 이벤트 출력 형식. ndjson 형식을 지정합니다.

cli-arg-events-once = 한 번 읽고 종료합니다.

cli-arg-tui-ascii = ASCII 문자와 레이블을 사용합니다.

cli-arg-tui-screen-reader = 스크린 리더로 탐색할 때 기본 화면이 바뀔 때마다 전체 화면을 다시 그립니다.

cli-shell-usage = 사용법:

cli-shell-commands = 명령

cli-shell-arguments = 인자

cli-shell-options = 옵션

cli-shell-help = 도움말을 표시합니다.

cli-shell-version = 버전을 표시합니다.

cli-shell-help-command = 지정한 명령의 도움말을 표시합니다.

cli-shell-default = [기본값: { $values }]

cli-shell-choices = [사용 가능한 값: { $values }]

cli-cmd-browser-plan = 이 프로필의 호스트 등록 내용을 미리 봅니다.

cli-cmd-browser-apply = 미리 보기에 표시된 다이제스트와 정확히 일치할 때 호스트를 등록합니다.

cli-cmd-browser-review-removal = 이 프로필에서 제거할 설치본의 식별 정보를 확인합니다.

cli-cmd-browser-remove = 확인한 UUID와 일치하는 사용자별 설치본을 제거합니다.

cli-arg-intake = 브라우저 다운로드에 사용할 기존 디렉터리의 절대 경로.

cli-arg-browser-apply-plan = 이 설정으로 browser plan 명령을 실행했을 때 반환된 SHA-256 다이제스트.

cli-arg-installation-id = 이 프로필에서 browser review-removal 명령을 실행했을 때 반환된 UUID.

cli-input-preview-inherit = 필드를 상속할 때 미리 보려면 options apply/reset을 사용하세요.
cli-input-choose-destination = 대상 경로를 직접 지정하거나 상속할 이름을 선택하세요.
cli-input-queue-required = 필드를 상속하려면 --queue를 지정하세요.
cli-input-output-required = --output을 지정하세요.
cli-input-runtime = 클라이언트 실행 환경을 시작할 수 없습니다.
cli-input-destination-file = 대상 파일을 지정하세요.
cli-input-current-directory = 현재 디렉터리를 확인할 수 없습니다.
cli-input-hash = SHA-256 값이 잘못되었습니다.
cli-input-resource-unavailable = 리소스를 사용할 수 없습니다.
cli-input-changed-resource = HTTP 리소스 또는 예상 SHA-256 값이 변경되었습니다. 확인된 리소스를 다시 검토하세요.
cli-input-changed-preview = 미리보기가 변경되었습니다. 새 검색 결과를 확인하세요.
cli-input-selection-index = 잘못된 선택입니다. 1부터 시작하는 양의 정수 번호를 사용하세요.
cli-input-duplicate-index = 선택이 중복되었습니다. 각 번호를 한 번씩만 지정하세요.
cli-input-unknown-index = 알 수 없는 번호입니다. 현재 미리보기에 있는 번호를 선택하세요.

cli-parse-unknown-option = 알 수 없는 인수입니다.

cli-parse-unknown-command = 알 수 없는 하위 명령입니다.

cli-parse-command-required = 하위 명령을 선택하세요.

cli-parse-required = 필수 인수를 지정하세요.

cli-parse-conflict = 이 인수들은 함께 사용할 수 없습니다.

cli-parse-value = 이 인수에 지정한 값과 항목 수를 확인하세요.

cli-parse-suggestion = { $option }을(를) 사용하려고 하셨나요?

cli-parse-help = 이 명령에 --help를 붙이면 옵션과 허용되는 값을 확인할 수 있습니다.

cli-cmd-appearance = 프로필의 목록 밀도와 종료 확인 설정을 조회하거나 변경합니다.
cli-arg-appearance-compact = 데스크톱과 터미널에서 목록을 간결하게 표시합니다.
cli-arg-appearance-confirm-exit = 전송 중에 닫을 때 확인.
cli-appearance-conflict = 다른 클라이언트에서 설정을 변경했습니다. 현재 값을 확인한 후 다시 저장하세요.
cli-appearance-toggle = Tab 선택   Enter / Space 변경
