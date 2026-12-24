## Schedule. Missing translations use the English catalog.

schedule-enabled = 활성

schedule-disabled = 비활성

schedule-not-set = 설정되지 않음

schedule-yes = 예

schedule-no = 아니요

schedule-day-mon = 월요일

schedule-day-tue = 화요일

schedule-day-wed = 수요일

schedule-day-thu = 목요일

schedule-day-fri = 금요일

schedule-day-sat = 토요일

schedule-day-sun = 일요일

schedule-result-idle = 대기 중인 작업 없음

schedule-result-saved = 비활성 상태로 저장됨

schedule-result-disabled = 비활성

schedule-result-removed = 삭제됨

schedule-result-paused = 자동 일시 정지 완료

schedule-result-continued = 자동 계속 완료

schedule-result-skipped-manual = 수동 일시 정지 유지

schedule-result-waiting-barrier = 남은 쓰기 완료 대기

schedule-result-deferred-quota = 할당량 부족으로 계속 대기

schedule-result-manual-override = 다음 전환 시각까지 수동 제어

schedule-result-clock-behind = 시계가 마지막으로 확인된 전환 시각보다 뒤처짐

schedule-result-needs-review = 새 다운로드를 접수하기 전에 검토 필요

schedule-month-jan = 1월

schedule-month-feb = 2월

schedule-month-mar = 3월

schedule-month-apr = 4월

schedule-month-may = 5월

schedule-month-jun = 6월

schedule-month-jul = 7월

schedule-month-aug = 8월

schedule-month-sep = 9월

schedule-month-oct = 10월

schedule-month-nov = 11월

schedule-month-dec = 12월

schedule-date = { $year }년 { $month } { $day }일 { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset }, UTC { $utc })

schedule-date-unavailable = 날짜를 확인할 수 없음

schedule-problem-conflict = 다른 클라이언트가 일정을 변경했습니다. 상태를 새로 고치고 해당 리비전을 명시적으로 채택한 후 다시 제출하세요. 코드: { $code }.

schedule-problem-stale = 이 미리보기가 오래되었습니다. 새로 고치고 적용 효과를 검토한 뒤 활성화하세요. 코드: { $code }.

schedule-problem-indeterminate = 결과를 확인하지 못했습니다. 요청 식별자를 유지하고 상태를 조회하세요. 확인 없이 작업을 반복하지 마세요. 코드: { $code }.

schedule-problem-owner-limit = 이 일시 정지의 대상 작업 수가 제어 가능한 개수를 초과합니다. 실행 중인 작업을 줄이고 다시 검토하세요. 코드: { $code }.

schedule-problem-not-configured = 저장된 일정이 없습니다. 먼저 비활성 상태로 시간대를 저장하고 미리보기를 확인한 후 활성화하세요. 코드: { $code }.

schedule-problem-quota = 이 작업에 필요한 메타데이터 할당 여유량이 부족합니다. 리소스를 확인하거나 불필요한 기록을 퇴역시킨 뒤 상태를 새로 고치세요. 코드: { $code }.

schedule-problem-origin = 이 식별자는 자동 제어용입니다. 새 수동 작업에는 새 식별자를 사용하세요. 코드: { $code }.

schedule-problem-input = 일정 입력이 유효하지 않습니다. 초안을 유지하고 요일, 서로 다른 시작·종료 시각, IANA 시간대를 확인하세요. 코드: { $code }.

schedule-problem-calendar = 지원하는 달력 범위에서 시간대를 계산하지 못했습니다. 날짜와 시간대를 확인하고 새 미리보기를 요청하세요. 코드: { $code }.

schedule-problem-invalid-view = 받은 상태가 유효하지 않습니다. 마지막으로 유효한 화면을 유지했습니다. 작업 전에 새로 고치세요. 코드: { $code }.

schedule-problem-zone = 데몬이 고정한 데이터에 이 IANA 시간대가 없습니다. 정확한 이름을 확인하고 미리보기를 다시 요청하세요. 코드: { $code }.

schedule-problem-technical = 전용 번역이 없는 기술 오류입니다({ $code }). 작업 진단을 확인하고 상태를 새로 고친 뒤 다시 시도하세요.

schedule-gui-activation-requirements = 먼저 이 사양을 비활성 상태로 저장하세요. 활성화하려면 동일한 사양, 최신 미리보기, 조회한 일정 및 프로필 리비전이 필요합니다.

schedule-gui-back = 일정으로 돌아가기

schedule-gui-disable = 일정 비활성화

schedule-gui-disabled-description = 일정을 저장하고 비활성화했습니다.

schedule-gui-discard-tracking = 로컬 추적 버리기

schedule-gui-draft-only = 저장된 일정이 없습니다. 이 입력값은 로컬 초안입니다.

schedule-gui-edge-close = 시간대 종료

schedule-gui-edge-open = 시간대 시작

schedule-gui-editor-policy = 프로필에는 주간 시간대 하나를 설정합니다. 존재하지 않는 현지 시각이면 해당 시간대 전체를 건너뛰고, 반복되는 시각이면 먼저 오는 시각을 사용합니다. 절전 후에는 가장 최근 전환만 반영합니다.

schedule-gui-enable = 일정 활성화

schedule-gui-enabled-description = 데몬에서 일정을 활성화했습니다.

schedule-gui-end-label = 종료 · HH:MM

schedule-gui-field-days-error = 시작 요일을 하나 이상 선택하세요.

schedule-gui-field-end-error = 종료는 시작과 다른 HH:MM으로 입력하세요. 더 이른 시각이면 다음 날에 끝납니다.

schedule-gui-field-start-error = 시작은 00:00~23:59 사이의 HH:MM으로 입력하세요.

schedule-gui-field-zone-error = 시간대는 America/Mexico_City 같은 IANA 이름을 ASCII 64바이트 이내로 입력하세요.

schedule-gui-last-known = 마지막으로 확인한 상태입니다. 작업 전에 데몬 상태를 새로 고치세요.

schedule-gui-notice-confirmed = 작업 접수 기록을 확인했습니다. 일정 결과를 확인하세요. 일시 정지는 쓰기 완료를 기다리고 있을 수 있습니다.

schedule-gui-notice-discarded = 로컬 추적을 버렸습니다. 데몬 작업은 취소하거나 반복하지 않았습니다.

schedule-gui-notice-refreshed = 상태와 리비전을 새로 고쳤습니다. 초안은 유지됩니다.

schedule-gui-operation-scope = 저장하면 비활성화됩니다. 비활성화하거나 삭제해도 프로필을 재개하지 않습니다. 보류와 개별 일시 정지는 유지됩니다. 클라이언트를 닫아도 데몬은 계속 작동하지만 컴퓨터를 깨우거나 데몬이 중지된 동안 실행되지는 않습니다.

schedule-gui-overnight = 선택한 시작 요일의 다음 날에 끝납니다.

schedule-gui-owns-pause = 이 일정이 일시 정지를 획득했습니다. 복구 가능한 대상 그룹만 계속할 수 있습니다.

schedule-gui-preview-action = 미리보기 · 변경 없음

schedule-gui-preview-closed-effect = 지금 활성화하면 새 시작을 차단하고 프로필이 열려 있을 경우 전송 일시 정지를 요청합니다. 수동 일시 정지는 유지되며 쓰기와 게시가 끝나야 합니다.

schedule-gui-preview-expired = 미리보기가 만료되었거나 상태가 바뀌었습니다. 새로 고친 뒤 활성화하세요.

schedule-gui-preview-open-effect = 지금 활성화하면 이 일정이 획득한 일시 정지만 계속할 수 있습니다. 수동 일시 정지는 재개하지 않습니다.

schedule-gui-preview-pending = 데몬이 일정을 반환하면 미리보기가 표시됩니다. 조회만 해서는 일정이 활성화되지 않습니다.

schedule-gui-preview-title = 일정 미리보기

schedule-gui-refresh-preview = 미리보기 새로 고침

schedule-gui-refresh-state = 상태 및 리비전 새로 고침 · F5

schedule-gui-remove = 일정 삭제

schedule-gui-save = 비활성 상태로 저장

schedule-gui-stale-revision = 다른 클라이언트가 일정을 변경했습니다. 리비전을 새로 고치세요. 편집 내용은 유지됩니다.

schedule-gui-start-days = 시작 요일

schedule-gui-start-label = 시작 · HH:MM

schedule-gui-title = 프로필 주간 일정

schedule-gui-unknown-help = 같은 요청의 접수 기록을 읽습니다. 추적을 버려도 데몬 작업은 취소되거나 반복되지 않습니다.

schedule-gui-unobserved = 아직 일정을 조회하지 않았습니다.

schedule-gui-waiting-response = 응답을 기다립니다. 초안은 유지됩니다.

schedule-gui-zone-label = IANA 시간대 · 명시적 지정

schedule-gui-field-aria = { $label }, 예: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = 기술 정보(일부 생략될 수 있음): { $details }

schedule-gui-manual-until = { $until }까지 수동 제어

schedule-gui-last-transition = 마지막으로 기록한 전환: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC 및 오프셋 명시 · 계산 시각 { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: 선택됨

schedule-gui-day-unselected = { $day }: 선택 안 함

schedule-gui-omitted = 대상 기간에 존재하지 않는 현지 시각으로 인해 생략한 시간대: { $count }개.

schedule-gui-phase-awaiting-ack = 응답 대기 중

schedule-gui-phase-awaiting-barrier = 영구 저장 배리어 대기 중

schedule-gui-phase-settled = 확인된 상태

schedule-gui-phase-rejected = 요청 거부됨

schedule-gui-phase-indeterminate = 결과가 확인되지 않았습니다. 현재 상태를 확인하세요

schedule-gui-phase-reconciled = 상태를 조회했습니다. 원래 요청의 수락을 입증하지는 않습니다

schedule-gui-error-preview-changed = 일정 또는 프로필이 바뀌었습니다. 상태와 미리보기를 새로 고치세요. 초안은 유지됩니다.

schedule-gui-error-read-timed-out = 제한된 조회가 끝났습니다. 직접 새로 고치세요. 초안은 유지됩니다.

schedule-tui-refreshed-conflict = 편집 내용은 유지됩니다. 리비전을 비교하고 새 작업 의도를 만들기 전에 현재 리비전 사용을 선택한 뒤 다시 미리보세요.

schedule-tui-refreshed = 상태를 새로 고쳤습니다. 로컬 편집 내용은 유지됩니다.

schedule-tui-read-expired = 조회 기한이 끝났습니다. F5로 다시 조회할 수 있습니다. 초안과 대기 중인 작업 의도는 유지됩니다.

schedule-tui-preview-unconfirmed = 미리보기를 확인하지 못했습니다. 편집 내용을 유지하고 다시 요청하세요.

schedule-tui-preview-mismatch = 편집 내용이 변경되었거나 응답이 요청과 일치하지 않습니다. 다시 미리보세요.

schedule-tui-conflict-guidance = F5를 누르면 편집 내용이 유지됩니다. 리비전을 비교하고 현재 리비전 사용을 선택한 뒤 다시 저장하세요.

schedule-tui-receipt-confirmed = 접수 기록을 확인했습니다. 저장, 비활성화, 삭제로 프로필이 재개되지는 않습니다.

schedule-tui-preview-blocked = 다른 미리보기를 요청하기 전에 새로 고쳐 대기 중인 작업 결과를 대조하세요.

schedule-tui-complete-editor = 먼저 비활성 상태로 시간대를 저장하거나 편집을 완료하세요.

schedule-tui-profile-observation-required = 유효한 프로필 제어 관측값이 필요합니다.

schedule-tui-requesting-preview = 데몬에 미리보기를 요청합니다. 저장하거나 활성화하지 않습니다.

schedule-tui-mutation-blocked = 대기 중인 접수 기록을 새로 고치거나 확인하세요. 작업 의도는 다시 제출하지 않습니다.

schedule-tui-enable-stale = 저장한 시간대를 활성화하려면 최신 미리보기와 변경되지 않은 프로필 리비전이 필요합니다. 다시 미리보세요.

schedule-tui-paste-invalid = 이 입력란의 제한 내에서 한 줄만 붙여 넣으세요.

schedule-tui-discard-prefix = 로컬 작업 의도를 버렸습니다:

schedule-tui-discard-effect = 데몬 작업은 반복하거나 취소하지 않았습니다.

schedule-tui-rebased = 기준 상태를 새로 고쳤습니다. 입력한 값은 유지됩니다. 저장하기 전에 확인하세요.

schedule-tui-field-limit = 입력란 제한에 도달했습니다. 입력은 잘리지 않았습니다.

schedule-tui-action-edit = 주간 시간대 편집

schedule-tui-action-preview-saved = 저장한 시간대 미리보기

schedule-tui-action-disable = 비활성화(재개하지 않음)

schedule-tui-action-review-enable = 활성화 검토

schedule-tui-action-remove = 설정 삭제

schedule-tui-action-refresh = 상태/접수 기록 새로 고침

schedule-tui-action-back = 뒤로

schedule-tui-action-create = 로컬 초안 작성/이어서 편집

schedule-tui-action-enable = 현재 시간대 활성화

schedule-tui-action-preview-back = 편집 내용을 유지하고 뒤로

schedule-tui-action-preview-refresh = 미리보기 새로 고침

schedule-tui-action-remove-confirm = 삭제(프로필 상태 유지)

schedule-tui-action-remove-keep = 설정 유지

schedule-tui-action-discard-tracking = 로컬 작업 의도 버리기

schedule-tui-request-preview = 미리보기를 요청하세요.

schedule-tui-remove-explanation = 이 일정을 삭제해도 접수를 열거나 작업 또는 파일을 변경하지 않습니다.

schedule-tui-unavailable = 일정을 사용할 수 없습니다. F5로 상태를 조회하세요.

schedule-tui-stale = 마지막 관측값입니다. 변경 전에 새로 고치세요.

schedule-tui-reading = 상태/접수 기록 조회 중…

schedule-tui-preview-computing = 데몬이 미리보기를 계산하는 중…

schedule-tui-cannot-enable = 활성화할 수 없습니다. 이 시간대를 저장하거나 미리보기와 CAS를 새로 고치세요.

schedule-tui-help-days = ←/→ 요일  Space 전환  Tab 입력란
    Esc 유지  F5 상태

schedule-tui-help-edit = Tab 입력란/작업  Enter 선택
    Esc 유지  F5 상태  Ctrl+U 지우기

schedule-tui-help-actions = Tab 작업  Enter 선택  Esc 뒤로
    F5 상태  PageUp/PageDown 정보

schedule-tui-editing = 편집 중

schedule-tui-current = 현재

schedule-tui-policies = 저장하면 비활성화하고 재개하지 않습니다. 없는 시각은 건너뛰고, 중복은 먼저 오는 시각, 누락은 최신 전환만 반영합니다.

schedule-cli-overnight = 다음 날 종료

schedule-cli-empty = 이 프로필에 주간 시간대 하나를 만듭니다.

schedule-cli-admission-blocked = 일정으로 접수가 차단되었습니다. 검토하거나 비활성화하세요. 수동 프로필 제어는 열린 상태일 수 있습니다.

schedule-cli-preview-readonly = 미리보기만 표시합니다. 활성화하거나 저장하지 않습니다.

schedule-cli-preview-current-open = 현재: 이 일정에서 일시 정지한 경우에만 계속할 수 있습니다.

schedule-cli-preview-current-close = 현재: 배리어를 포함한 프로필 일시 정지를 요청합니다.

schedule-cli-preview-policies = 없는 시각: 시간대 건너뜀 | 중복: 먼저 오는 시각 | 실행 누락: 최신 전환 반영

schedule-cli-unknown-guidance = 반복하기 전에 schedule get 명령을 확인하세요. 정확한 nonce, 리비전, 매개변수를 유지하세요.

schedule-tui-day-mon = 월

schedule-tui-day-tue = 화

schedule-tui-day-wed = 수

schedule-tui-day-thu = 목

schedule-tui-day-fri = 금

schedule-tui-day-sat = 토

schedule-tui-day-sun = 일

schedule-tui-days-required = 요일을 하나 이상 선택하세요

schedule-tui-distinct-times = 시작과 종료 시각은 달라야 합니다

schedule-tui-read-first = F5로 일정을 조회하세요

schedule-tui-technical-error = 기술 정보(일부 생략될 수 있음): { $detail }

schedule-tui-discarded = 로컬 작업 의도를 버렸습니다: { $request }. 데몬 작업은 반복하거나 취소하지 않았습니다.

schedule-tui-edit-revisions = 편집 중 r{ $revision } | 현재 r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = 요일

schedule-tui-field-start = 시작

schedule-tui-field-end = 종료

schedule-tui-field-zone = IANA 시간대

schedule-tui-field-preview = 미리보기

schedule-tui-field-save = 비활성 상태로 저장

schedule-tui-field-use-revision = 현재 리비전 사용

schedule-tui-field-discard-edit = 편집 내용을 버리고 저장된 값 불러오기

schedule-tui-field-back = 편집 내용을 유지하고 뒤로

schedule-tui-phase-awaiting-ack = 접수 기록 대기 중

schedule-tui-phase-awaiting-barrier = 배리어 대기 중

schedule-tui-phase-indeterminate = 결과 미확인

schedule-tui-phase-settled = 확인됨

schedule-tui-phase-rejected = 거부됨

schedule-tui-phase-reconciled = 상태 조회됨

schedule-cli-state-header = 일정 r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = 마지막 결과: { $result }

schedule-cli-state-override = 수동 설정 만료: { $time }

schedule-cli-state-transition = 마지막 전환: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = 접수 기록: { $request } / { $digest }

schedule-cli-preview-computed = 계산 시각: { $time } | tzdb { $version }

schedule-cli-preview-open = 허용 | { $time }

schedule-cli-preview-close = 일시 정지 | { $time }

schedule-cli-preview-omitted = 생략한 시간대: { $count }

schedule-cli-preview-stamp = 스탬프: { $stamp }

schedule-cli-error-days = ISO 요일 이름 mon,tue,wed,thu,fri,sat,sun을 쉼표로 구분해 입력하세요

schedule-cli-error-repeat-day = 요일이 중복되었습니다

schedule-cli-error-empty-days = 요일을 하나 이상 선택하세요

schedule-cli-error-stamp = 스탬프는 소문자 64자리 16진수여야 합니다

schedule-cli-transport-error = 일정 데몬을 확인하지 못했습니다. 기술 정보: { $detail }

schedule-cli-unknown-detail = 확인되지 않은 결과: { $detail }

schedule-cli-unknown-intent = 이 작업 의도를 유지하세요: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = 프로필 주간 일정입니다. 미리보기와 활성화는 명시적으로 수행합니다.

schedule-cli-help-policies = 저장하면 비활성화됩니다. 비활성화하거나 삭제해도 프로필은 계속되지 않습니다. Gap=SkipWindow, Fold=Earlier, Misfire=ReconcileLatest.

schedule-cli-help-get = 설정, 수동 재정의, 마지막 결과를 읽습니다. 작업은 실행하지 않습니다.

schedule-cli-help-preview = 전환을 최대 4개까지 미리봅니다. 저장하거나 활성화하지 않습니다.

schedule-cli-help-save = 항상 비활성 상태로 저장하며 프로필 일시 정지는 유지합니다.

schedule-cli-help-enable = 데몬 미리보기와 프로필 CAS로 활성화합니다. 보류 작업을 시작하거나 실패한 작업을 다시 시도하지 않습니다.

schedule-cli-help-disable = 이후 자동 작업을 비활성화합니다. 일시 정지된 프로필을 재개하지 않습니다.

schedule-cli-help-remove = 설정을 삭제합니다. 작업, 파일, 현재 일시 정지는 유지합니다.

schedule-cli-help-days = 시작 요일: mon,tue,wed,thu,fri,sat,sun. 월요일은 비트 0입니다.

schedule-cli-help-start = 현지 시작 시각을 24시간제 HH:MM으로 지정합니다.

schedule-cli-help-end = 시작과 다른 종료 시각을 HH:MM으로 지정합니다. 더 이른 시각은 다음 날을 뜻합니다.

schedule-cli-help-zone = America/Mexico_City 같은 정확한 IANA 시간대입니다. 데몬이 규칙을 검증합니다.

schedule-cli-help-request = 작업 의도의 UUID입니다. 대조할 때 원래 리비전과 매개변수를 유지하세요.

schedule-cli-help-revision = 조회한 일정 리비전입니다. 생략하면 한 번만 읽습니다.

schedule-cli-help-profile-revision = 원래 미리보기 스탬프에 연결된 프로필 제어 리비전입니다.

schedule-cli-help-preview-stamp = 정확한 미리보기 스탬프입니다. 이 옵션들을 생략하면 상태를 읽고 새 미리보기를 요청합니다.

schedule-cli-help-limit = 전환 수(1~4)입니다.

schedule-cli-help-json = 버전이 지정된 JSON 출력입니다. 진행률은 표준 출력에 쓰지 않습니다.

schedule-cli-help-no-color = 색상을 비활성화합니다. NO_COLOR 설정도 따릅니다.

schedule-cli-help-lang = 표시 메시지의 언어.

schedule-cli-help-profile = 공유 로컬 데몬 프로필입니다.

pc-phase-running = 접수 열림

pc-phase-pausing = 일시 정지 중: 배리어 대기

pc-phase-paused = 프로필 일시 정지됨

pc-action-pause = 프로필 일시 정지

pc-action-continue = 프로필 계속

pc-conflict = 프로필이 변경되었습니다. 다른 요청을 보내기 전에 상태를 새로 고치세요. 코드: { $code }.

pc-barriers = 남은 쓰기가 끝날 때까지 기다렸다가 프로필을 새로 고치세요. 코드: { $code }.

pc-indeterminate = 다른 작업을 하기 전에 같은 요청의 접수 기록을 읽으세요. 코드: { $code }.

pc-invalid = 프로필 상태가 유효하지 않습니다. 마지막 관측값을 새로 고치세요. 코드: { $code }.
