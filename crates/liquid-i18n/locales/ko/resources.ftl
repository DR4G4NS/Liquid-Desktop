## Resources. Missing translations use the English catalog.

resources-common-conflict = 다른 클라이언트가 자원 설정을 변경했습니다. 저장하기 전에 현재 값과 비교하고 리비전을 갱신하세요. 초안은 유지됩니다. 코드: { $code }

resources-common-invalid-limits = 작업 수, 스트림 수, 볼륨별 쓰기 작업자 수는 1~64이며 속도는 최대 1 TiB/s 또는 개별 제한 없음입니다. 저장하기 전에 값을 수정하세요. 코드: { $code }

resources-common-invalid-quotas = 논리 용량 한도는 각각 65536바이트~1 TiB입니다. 한도를 낮춰도 기존 예약 용량과 파일은 보존됩니다. 코드: { $code }

resources-common-quota-exceeded = 논리 용량 한도로 인해 작업할 수 없습니다. 사용량과 예약 용량을 확인하고 한도를 높이거나, 파일은 보존하고 기록을 직접 삭제하세요. 코드: { $code }

resources-common-revision = 리비전: { $value }

resources-common-active = 활성 작업: { $value }

resources-common-global-streams = 전체 스트림 수: { $value }

resources-common-host-streams = 호스트별 스트림 수: { $value }

resources-common-writers = 볼륨별 쓰기 작업자 수: { $value }

resources-common-global-rate = 전체 속도: { $value }

resources-common-host-rate = 호스트별 속도: { $value }

resources-common-quota-revision = 할당량 리비전: { $value }

resources-common-job-json = 작업 JSON: { $value } B

resources-common-metadata = 메타데이터: { $value } B

resources-common-ledger = 원장: { $value } B

resources-common-events = 이벤트: { $value } B

resources-home-title = 프로필 설정

resources-home-scope = 데스크톱과 터미널이 공유하는 설정입니다. 화면을 이동해도 초안은 유지되고 저장하면 변경 사항이 적용됩니다.

resources-home-draft = 저장된 초안: { $name }

resources-home-resume = 편집 재개

resources-home-discard = 이 로컬 편집 내용 버리기

resources-home-transfer = 전송

resources-home-defaults = 전체 기본값 r{ $revision } · { $mode } · 최대 스트림 { $streams }개

resources-home-transfer-scope = 새 다운로드의 정책과 디렉터리입니다. 이미 접수한 다운로드와 묶음은 기존 옵션을 유지합니다.

resources-home-edit-defaults = 전체 기본값 편집

resources-home-profiles = 전송 프로필

resources-home-profiles-summary = 저장된 프로필: { $count }개. 대기열에서 항목별로 상속해 다시 사용할 수 있는 전송 설정입니다.

resources-home-manage-profiles = 프로필 관리

resources-home-resources = 리소스

resources-home-limits = 제한 r{ $revision } · 활성 작업 { $jobs } · 전체 스트림 { $streams } · 볼륨별 쓰기 작업자 { $writers }

resources-home-resources-scope = 작업, 스트림, 쓰기 작업자 및 속도 제한과 논리 저장 공간 사용량을 확인합니다. 활성 작업 상한을 낮춰도 실행 중인 다운로드는 계속되고 다음 작업이 대기합니다.

resources-home-open-resources = 공유 자원 보기

resources-tui-options-per-field = 항목별 옵션

resources-tui-profile-limits = 프로필 제한

resources-tui-mirrors = 미러

resources-tui-transfer-policy = 전송 정책

resources-tui-mode-keep-inherit-value = 모드 keep/inherit/값

resources-tui-streams-keep-inherit-1-64 = 스트림 수 keep/inherit/1..64

resources-tui-rate-keep-inherit-0 = 속도 keep/inherit/0 이상

resources-tui-mode-inherit-value = 모드 inherit/값

resources-tui-streams-inherit-1-64 = 스트림 수 inherit/1..64

resources-tui-rate-inherit-0 = 속도 inherit/0 이상

resources-tui-empty = 비어 있음

resources-tui-supplied = 지정됨

resources-tui-waiting-for-confirmation = 확인 대기 중…

resources-tui-prepare-ctrl-g-previews = [ 준비 · Ctrl+G 미리 보기 ]

resources-tui-apply-list-empty-clears = [ 목록 적용 · 빈칸이면 지우기 ]

resources-tui-apply = [ 적용 ]

resources-tui-refresh-revision-keep-fields = [ 리비전 갱신, 입력 유지 ]

resources-tui-discard-edits-reload-observed = [ 편집 버리고 확인된 값 다시 불러오기 ]

resources-tui-up-down-tab-choose-enter-open = ↑/↓/Tab 선택  Enter 열기

resources-tui-transfer-defaults = 전송 기본값

resources-tui-new-downloads-accepted-jobs-keep-their-options = 새 다운로드에 적용됩니다. 이미 접수한 작업은 기존 옵션을 유지합니다.

resources-tui-transfer-profiles = 전송 프로필

resources-tui-reusable-recipes-selected-by-queues = 대기열에서 선택해 재사용할 수 있는 전송 설정입니다.

resources-tui-resources = 리소스

resources-tui-shared-limits-and-observed-logical-usage = 공유 제한 및 관측된 논리 사용량.

resources-tui-shared-daemon-settings = 데몬 공유 설정

resources-tui-individual-metadata-limits = 개별 메타데이터 제한

resources-tui-incompatible-limits-use-the-same-version = 제한 설정이 호환되지 않습니다. 같은 버전을 사용하세요.

resources-tui-per-item-technical-limits-read-only-here = 항목별 기술적 제한입니다. 이 화면에서는 읽기만 가능합니다.

resources-tui-global-byte-quotas-and-reservations-apply-per = 전체 바이트 한도와 예약 용량은 이 제한과 별도로 풀마다 적용됩니다.

resources-tui-storage-quotas = 저장 용량 한도

resources-tui-quota-revision = 할당량 리비전

resources-tui-over-quota = | 한도 초과

resources-tui-used-reserved-committed-quota-in-logical-bytes = 논리 바이트 단위로 사용량 + 예약량 = 확보된 용량 / 한도입니다.

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = 한도를 낮춰도 예약 용량과 진행 중인 다운로드는 보존됩니다. 새 작업 접수나 용량 증가는 대기하거나 거부될 수 있습니다.

resources-tui-new-acceptance-pre-reserves-up-to-540672 = 새 접수 시 JSON용 최대 540672 B와 메타데이터용 최대 65536 B를 미리 예약합니다. 한도가 작으면 접수가 차단될 수 있습니다.

resources-tui-events-are-pruned-by-bytes-and-a = 이벤트는 바이트 수와 최근 1024개 범위에 따라 정리되며 영구 예약 용량은 없습니다.

resources-tui-retire-records-to-free-metadata-or-raise = 기록을 삭제해 메타데이터 공간을 확보하거나 한도를 높이세요. Liquid는 파일을 자동으로 삭제하지 않습니다.

resources-tui-observed-logical-use = 관측된 논리 사용량

resources-tui-current-observation = 현재 관측값

resources-tui-last-observation-refresh = 마지막 관측값 · 새로 고침 필요

resources-tui-no-observation-connect-to-the-daemon = 관측값 없음 · 데몬에 연결하세요

resources-tui-invalid-counters-refresh-the-connection = 카운터가 유효하지 않습니다. 연결을 새로 고치세요

resources-tui-accounting-revision = 사용량 집계 리비전

resources-tui-other-metadata = 기타 메타데이터

resources-tui-retained-jobs = 보관 중인 작업

resources-tui-anchors = 앵커

resources-tui-accepted-requests = 접수된 요청

resources-tui-retired-jobs = 삭제된 작업

resources-tui-ledger-blocks = 원장 블록 수

resources-tui-ledger-generations = 원장 세대 수

resources-tui-event-count = 이벤트 수

resources-tui-text-utf-8-integer-8-logical-b = TEXT는 UTF-8, INTEGER는 논리 용량 8 B.

resources-tui-observed-logical-counts-quotas-and-reservations-are = 관측된 논리 집계입니다. 한도와 예약 용량은 풀마다 적용됩니다.

resources-tui-not-disk-size-db-wal-indexes-backups = 디스크 크기, DB/WAL, 인덱스, 백업 및 RSS는 포함되지 않습니다.

resources-tui-downloaded-file-payload-bytes-are-outside-these = 다운로드한 파일의 본문 바이트는 집계에 포함되지 않습니다.

resources-tui-revision-refreshed-four-fields-kept = 리비전을 갱신했습니다. 네 항목의 입력값은 유지됩니다.

resources-tui-wait-for-resource-confirmation-fields-are-kept = 자원 설정 확인을 기다리세요. 입력값은 유지됩니다.

resources-tui-refresh-the-daemon-observation-before-applying = 적용하기 전에 데몬 관측값을 새로 고치세요.

resources-tui-quotas-changed-compare-and-refresh-the-revision = 한도가 변경되었습니다. 값을 비교하고 리비전을 갱신하세요. 초안은 유지됩니다.

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = 풀마다 65536~1099511627776바이트 범위의 정수를 입력하세요.

resources-tui-refresh-revision = [ 리비전 갱신 ]

resources-tui-discard-edit = [ 편집 버리기 ]

resources-tui-compare-baseline-current-edited = [ 기준값/현재 값/편집 값 비교 ]

resources-tui-lowering-preserves-credit-no-file-deletion = 한도를 낮춰도 예약 용량을 유지하며 파일을 삭제하지 않습니다.

resources-tui-events-b = 이벤트(B)

resources-tui-field-mode = 모드

resources-tui-field-stream-ceiling = 스트림 수 제한

resources-tui-field-bytes-per-second = 바이트/초(0: 무제한)

resources-tui-field-link-1 = 링크 1

resources-tui-field-link-2 = 링크 2

resources-tui-field-link-3 = 링크 3

resources-tui-field-link-4 = 링크 4

resources-tui-field-active-jobs = 활성 작업

resources-tui-field-global-streams = 전체 스트림 수

resources-tui-field-host-streams = 호스트별 스트림 수

resources-tui-field-volume-writers = 볼륨별 쓰기 작업자 수

resources-tui-field-global-rate = 전체 바이트/초(0: 무제한)

resources-tui-field-host-rate = 호스트별 바이트/초(0: 무제한)

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = 현재 값: { $value }

resources-tui-edited-value = 편집 값: { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = 해당 없음

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = HTTP URL

resources-tui-metadata-strong-etag = 강한 ETag

resources-tui-metadata-execution-base = 실행 기준 JSON

resources-tui-metadata-legacy-record = 이전 형식의 비공개 기록

resources-tui-metadata-transition-growth = 상태 전환에 따른 증가량

resources-tui-metadata-private-page = 비공개 페이지

resources-tui-metadata-public-job = 공개용 작업 DTO

resources-tui-metadata-diagnostic-text = 진단 텍스트

resources-tui-metadata-diagnostic-code = 진단 코드

resources-tui-metadata-metric-reason = 측정 사유

resources-tui-pool-job-json = 작업 JSON

resources-tui-pool-metadata = 메타데이터

resources-tui-pool-ledger = 원장

resources-tui-pool-events = 이벤트

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = 활성 예약: { $active } · 접수 대기: { $pending }

resources-tui-legacy-reservations-count = 이전 형식의 전환: { $transitions }, 이전 형식의 작업 의도 예약: { $intents }

resources-tui-quota-caption = 할당량, 초안 r{ $revision } / { $observed }
    F2 사용량 | F3 제한

resources-tui-quota-baseline-current = 편집 시작 시: { $base } | 현재: { $current }

resources-tui-quota-job-json = 작업 JSON (B)

resources-tui-quota-metadata = 메타데이터 (B)

resources-tui-quota-ledger = 원장 (B)

resources-tui-quotas-saved = 저장소 할당량을 저장했습니다.

resources-tui-unexpected-quota-ack = 저장소 할당량 응답이 예상과 다릅니다. 리비전을 새로 고치고 확인한 후 다시 적용하세요. 초안은 유지됩니다.

resources-gui-accepted-requests-2 = 수락한 요청

resources-gui-active-jobs-1-64 = 실행 중인 작업 수(1~64)

resources-gui-apply-quotas = 할당량 적용

resources-gui-back-keep-draft = 초안을 유지하고 뒤로

resources-gui-back-keep-drafts = 초안을 모두 유지하고 뒤로

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Enter로 할당량을 적용합니다. Tab으로 입력란 네 개와 비교 항목, 작업 사이를 이동합니다. Esc를 누르면 두 초안이 유지됩니다.

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Enter로 리소스 설정을 저장합니다. Tab으로 입력란 여섯 개와 작업 사이를 이동합니다. Esc를 누르면 초안이 유지됩니다.

resources-gui-diagnostic-code = 진단 코드

resources-gui-diagnostic-text = 진단 메시지

resources-gui-discard-edit = 편집 내용 버리기

resources-gui-discard-edit-load-current-values = 편집 내용을 버리고 현재 값 불러오기

resources-gui-download-limits = 다운로드 제한

resources-gui-edit-discarded-all-six-fields-now-show-the-current = 편집 내용을 버렸습니다. 입력란 여섯 개에 현재 제한을 표시합니다. 변경 사항은 적용되지 않았습니다.

resources-gui-events-b = 이벤트 (B)

resources-gui-execution-base-json = 실행 기준 JSON

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = 논리 바이트 할당량 네 개를 각각 65536 B~1 TiB로 지정합니다. 할당량을 줄여도 예약 용량과 진행 중인 다운로드는 유지됩니다. 새 요청이나 추가 용량은 대기하거나 거부될 수 있습니다. 기록을 퇴역시키면 파일을 지우지 않고 메타데이터 공간을 확보합니다. 새 요청은 JSON 최대 540672 B와 메타데이터 최대 65536 B를 미리 예약하므로 할당량이 작으면 수락되지 않을 수 있습니다. 이벤트는 바이트 수와 최근 1024개 범위에 맞춰 정리하며 용량을 영구 예약하지 않습니다. 이 값은 디스크의 실제 여유 공간이나 RSS를 나타내지 않습니다.

resources-gui-global-speed-bytes-s-empty-or-0-for-no = 전체 속도(바이트/초, 빈칸 또는 0이면 무제한)

resources-gui-global-streams-1-64 = 전체 스트림 수(1~64)

resources-gui-http-url = HTTP URL

resources-gui-individual-metadata-limits = 개별 메타데이터 제한

resources-gui-job-anchors-2 = 작업 앵커

resources-gui-job-and-anchor-json = 작업 및 앵커 JSON

resources-gui-ledger-blocks = 원장 블록

resources-gui-ledger-generations = 원장 세대

resources-gui-legacy-private-record = 이전 형식의 비공개 기록

resources-gui-limits-changed-in-another-client-compare-current-values-and = 다른 클라이언트에서 제한을 변경했습니다. 현재 값과 비교하고 리비전을 새로 고치세요. 초안은 유지됩니다.

resources-gui-limits-saved-for-all-downloads-in-this-profile = 이 프로필의 모든 다운로드에 적용할 제한을 저장했습니다.

resources-gui-live-limits-for-all-downloads-in-this-profile-when = 이 프로필의 모든 다운로드에 적용되는 현재 제한입니다. 동시 작업 수를 줄이면 진행 중인 다운로드는 계속되고 다음 작업은 대기합니다. 속도는 파일 바이트 수를 기준으로 하며 TLS/TCP 트래픽은 제외합니다.

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = 프로필의 논리 바이트는 TEXT의 원래 UTF-8 바이트 수와 NULL이 아닌 각 INTEGER당 8바이트를 합산합니다. JSON에는 퇴역한 앵커가, 원장에는 보존 중인 이전 세대가 포함됩니다. 합계는 SQLite의 실제 저장 공간, 인덱스, WAL, 백업, 다운로드한 파일이나 메모리/RSS를 측정하지 않습니다. 논리 할당량과 예약은 풀마다 적용됩니다. 저장소 할당량을 참조하세요.

resources-gui-logical-profile-storage-usage = 프로필 논리 저장소 사용량

resources-gui-logical-total = 논리 합계

resources-gui-metric-reason = 측정값 사유

resources-gui-n-a = 해당 없음

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = 아직 데몬 관측값이 없습니다. 프로필에 연결하여 저장소 사용량을 읽으세요.

resources-gui-no-own-cap = 개별 제한 없음

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = 아직 유효한 저장소 관측값이 없습니다. 데몬에 다시 조회합니다.

resources-gui-other-metadata = 기타 메타데이터

resources-gui-private-page = 비공개 페이지

resources-gui-public-job-dto = 공개 작업 DTO

resources-gui-quotas-changed-in-another-client-compare-current-values-and = 다른 클라이언트에서 할당량을 변경했습니다. 현재 값과 비교하고 리비전을 새로 고치세요. 입력한 값은 유지됩니다.

resources-gui-read-only-individual-technical-limits-for-this-version-these = 이 버전에서 개별적으로 적용하는 읽기 전용 기술적 제한입니다. 저장소 풀 네 개의 전체 할당량과 예약은 저장소 할당량에서 보고 편집할 수 있습니다.

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = 다시 연결했습니다. 현재 할당량을 확인하고 리비전을 새로 고친 뒤 다시 시도하세요. 입력한 값은 유지됩니다.

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = 다시 연결했습니다. 현재 값을 확인하고 리비전을 새로 고친 뒤 다시 저장하세요. 입력한 값은 유지됩니다.

resources-gui-refresh-revision-keep-fields = 입력한 값을 유지하고 리비전 새로 고침

resources-gui-resources = 리소스

resources-gui-resume-ledger = 재개 원장

resources-gui-retained-events = 보존 중인 이벤트

resources-gui-retained-records-2 = 보존 중인 기록

resources-gui-retired-records = 퇴역한 기록

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = 리비전을 새로 고쳤습니다. 입력한 값은 유지되고 변경 사항은 아직 적용되지 않았습니다. 확인한 후 저장하세요.

resources-gui-revision-refreshed-four-fields-are-kept = 리비전을 새로 고쳤습니다. 입력란 네 개의 값은 유지됩니다.

resources-gui-shared-resources = 공유 리소스

resources-gui-speed-per-host-bytes-s-empty-or-0-for = 호스트별 속도(바이트/초, 빈칸 또는 0이면 무제한)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = 저장소 관측값이 일치하지 않아 표시할 수 없습니다. 프로필에 다시 연결해 값을 읽으세요.

resources-gui-storage-quotas = 저장소 할당량

resources-gui-storage-quotas-saved-for-this-profile = 이 프로필의 저장소 할당량을 저장했습니다.

resources-gui-storage-usage = 저장소 사용량

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = 저장소 사용량은 읽기 전용입니다. Tab으로 각 창과 뒤로 버튼 사이를 이동합니다. Esc를 누르면 제한 초안이 유지됩니다.

resources-gui-streams-per-host-1-64 = 호스트별 스트림 수(1~64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = 리비전이 변경되었습니다. 입력한 값은 유지됩니다. 리비전을 새로 고쳐도 초안은 적용되지 않습니다.

resources-gui-transition-growth = 상태 전환에 따른 증가량

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = 풀마다 65536~1099511627776바이트 범위의 정수를 입력하세요.

resources-gui-used-reserved-committed-quota-logical-bytes = 사용량 + 예약 = 확보량 / 할당량(논리 바이트)

resources-gui-view-download-limits-keep-fields = 입력한 값을 유지하고 다운로드 제한 보기

resources-gui-view-logical-storage-usage-keep-fields = 입력한 값을 유지하고 논리 저장소 사용량 보기

resources-gui-view-storage-quotas-keep-both-drafts = 두 초안을 유지하고 저장소 할당량 보기

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = 리소스 설정 확인을 기다립니다. 각 창을 볼 수 있습니다. 두 초안은 유지됩니다.

resources-gui-writers-per-volume-1-64 = 볼륨별 동시 쓰기 수(1~64)

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } B · 할당량 초과

resources-gui-count-capacity = 현재 개수 제한: 보존 중인 기록 { $records }개, 작업 앵커 { $anchors }개, 수락한 요청 { $requests }개. 앵커에는 퇴역한 기록이 포함됩니다. 데스크톱과 터미널은 프로필별로 이 제한을 공유합니다.

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = 현재 r{ $revision }: { $summary }

resources-gui-draft-revision-value = 초안 리비전 r{ $revision }

resources-gui-invalid-limits-help = 작업 수, 스트림 수, 볼륨별 동시 쓰기 수는 1~64의 정수로 지정하세요. 속도는 최대 1 TiB/초까지 바이트/초 단위의 정수로 입력하세요. 빈칸 또는 0이면 속도 제한이 해제됩니다.

resources-gui-job-json = 작업 JSON

resources-gui-job-json-bytes = 작업 JSON (B)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = 마지막으로 확인한 제한 r{ $revision }: { $summary }

resources-gui-ledger-bytes = 원장 (B)

resources-gui-limits-reply-mismatch = 응답이 제출한 리비전 또는 값 여섯 개와 일치하지 않습니다. 적용 여부를 확인할 수 없습니다. 초안을 유지하고 현재 값을 확인하세요.

resources-gui-limits-summary = 실행 중: { $active } · 전체 스트림: { $global } · 호스트별 스트림: { $host } · 볼륨별 동시 쓰기: { $writers } · 전체 속도(바이트/초): { $global-rate } · 호스트별 속도(바이트/초): { $host-rate }

resources-gui-metadata-bytes = 메타데이터 (B)

resources-gui-observation-failed = 데몬 상태를 새로 고치지 못했습니다: { $error }. 마지막 관측값을 유지하고 다시 조회합니다. 제한 초안은 유지됩니다.

resources-gui-quota-comparison = 편집 시작 시: { $baseline } · 현재: { $current }

resources-gui-quota-reply-mismatch = 응답이 제출한 리비전 또는 할당량 네 개와 일치하지 않습니다. 적용 여부를 확인할 수 없습니다. 초안을 유지하고 현재 할당량을 확인하세요.

resources-gui-quota-revisions = 할당량 초안 r{ $draft } · 관측값 { $current }

resources-gui-reservation-counts = 활성 예약: { $active } · 수락 대기: { $pending } · 이전 형식의 전환: { $transitions } · 이전 형식의 작업 의도 예약: { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = 리소스 설정 저장

resources-gui-storage-status-current = 저장소 관측값 r{ $revision } · 데몬 상태로 갱신했습니다.

resources-gui-storage-status-offline = 저장소 관측값 r{ $revision } · 오프라인 상태입니다. 마지막 관측값이 오래되었을 수 있습니다.

resources-gui-storage-status-stale = 저장소 관측값 r{ $revision } · 현재 상태를 확인할 수 없습니다. 마지막 관측값이 오래되었을 수 있습니다.

resources-gui-strong-etag = 강한 ETag

resources-gui-waiting-for-confirmation = 확인 대기 중…

resources-home-observation-current = 데몬의 현재 관측값입니다. 아래 요약은 모두 같은 시점의 관측값입니다.

resources-home-observation-last-known = 마지막으로 확인한 유효한 관측값입니다. 갱신되지 않아 오래되었을 수 있습니다. 초안은 유지됩니다.

resources-home-observation-unavailable = 아직 유효한 데몬 관측값이 없습니다. 프로필에 연결하여 설정 요약을 읽으세요.

resources-home-observation-value-unavailable = 유효한 관측값 없음

pc-gui-group = 이 프로필의 모든 다운로드 제어

pc-gui-schedule-review = 일정을 확인해야 합니다. 새 작업 시작이 차단됩니다. 일정을 검토하거나 비활성화하세요. 실행 중인 작업은 현재 상태를 유지합니다.

pc-gui-review-schedule = 일정 검토

pc-gui-pause-label = 이 프로필을 일시 정지하고 남은 쓰기 완료 대기

pc-gui-continue-label = 이 프로필에서 일시 정지한 작업만 계속

pc-gui-refresh = 상태 새로 고침

pc-gui-scope = 적용 범위

pc-gui-scope-detail = 일시 정지는 새 실행을 막고 실행 중인 작업의 쓰기 배리어를 기다립니다. 계속해도 대기열에 저장된 작업과 개별 일시 정지는 유지됩니다. 안전하게 재개할 수 없는 다운로드는 다시 시작하지 않습니다.

pc-gui-unknown-guidance = 새로 고쳐 같은 요청을 확인하세요. 추적을 버려도 데몬 작업은 계속됩니다.

pc-gui-discard = 추적 버리기

pc-gui-unobserved = 프로필: 관측 대기 중

pc-gui-profile-state = 프로필: { $phase }

pc-gui-last-known = { $status } · 마지막으로 확인한 상태

pc-gui-receipt = { $action }: { $phase } · 요청 { $request } · 예상 리비전 { $revision }

pc-gui-cohort = 리비전 { $revision } · 포함 { $included } · 대기 { $pending } · 일시 정지 { $paused } · 건너뜀 { $skipped } · 계속 { $continued }

appearance-title = 화면 설정
appearance-compact = 간결한 목록
appearance-confirm-exit = 전송 중에 닫을 때 확인
appearance-on = 켜짐
appearance-off = 꺼짐
appearance-saving = 저장 중…
appearance-failed = 저장하지 못했습니다. 서비스 연결을 확인하고 다시 시도하세요.
appearance-close-remember = 기억하고 닫기
appearance-close-title = Liquid를 닫을까요?
appearance-close-info = 백그라운드에서 전송이 계속됩니다. 이 프로필을 다시 열어 확인하세요.
appearance-close-now = 클라이언트 닫기
appearance-stay = 돌아가기
appearance-hint = 이 프로필에서는 데스크톱과 터미널이 설정을 공유합니다.

activity-title = 진행 중인 전송
activity-open = 항목을 열어 작업을 확인하세요.
activity-tools = F10으로 도구 열기
activity-count = { $group } · { $count }
activity-recent = 최근 전송
activity-history-error = 전송 기록 일부를 불러올 수 없습니다.
activity-all = 모두 보기
activity-technical = 기술 정보
activity-selected-files = 선택한 파일
