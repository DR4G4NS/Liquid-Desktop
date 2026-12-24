## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = 업로드 대상

tools-uploads-op-add-destination = 업로드 대상 설정

tools-uploads-op-remove-destination = 업로드 대상 삭제

tools-uploads-op-start = 로컬 파일 업로드

tools-uploads-op-jobs = 업로드 단계

tools-uploads-op-status = 업로드 상세 보기

tools-uploads-op-pause = 업로드 일시 중지

tools-uploads-op-resume = 업로드 재개

tools-uploads-op-abort = 취소하고 원격 임시 데이터 정리

tools-uploads-op-confirm-remote = 결과를 알 수 없는 MOVE 작업을 검증한 뒤 반영

tools-uploads-op-retire = 파일은 보존하고 기록 삭제

tools-uploads-op-publish-link = 임시 공유 복사본 만들기

tools-uploads-op-links = 공유 링크

tools-uploads-op-reveal-link = 소지자에게 접근 권한을 주는 링크 표시

tools-uploads-op-revoke-link = 링크를 취소하고 공유 복사본 삭제

tools-uploads-field-request-id = 요청 ID(선택 사항)

tools-uploads-field-label = 업로드 대상 이름

tools-uploads-field-backend = 저장소 프로토콜

tools-uploads-field-base = 기존 S3 버킷 또는 WebDAV 컬렉션의 URL

tools-uploads-field-account = 해당 출처에서 인증된 계정의 UUID

tools-uploads-field-username = WebDAV 사용자 이름 또는 S3 액세스 키 ID

tools-uploads-field-region = S3 리전(S3만 해당)

tools-uploads-field-allow-links = 취소 가능한 S3 링크 허용

tools-uploads-field-source = 로컬 파일

tools-uploads-field-key = 상대 객체 키

tools-uploads-field-sha256 = 예상 SHA-256(선택 사항)

tools-uploads-field-id = 식별자

tools-uploads-field-destination = 업로드 대상 ID

tools-uploads-field-expires-seconds = 유효 기간(60~86400초)

tools-uploads-no-items = 기록이 없습니다

tools-uploads-total = 원본 바이트 수

tools-uploads-checkpoint = 재개 가능한 바이트 수

tools-uploads-verified = 원격에서 다시 읽어 SHA-256 검증 완료

tools-uploads-original-kept = 로컬 파일을 보존했습니다

tools-uploads-state = 상태

tools-uploads-expiry = 만료 시각(유닉스 시간, UTC 초)

tools-uploads-copy-url = 비공개 접근 URL

tools-uploads-upload = 업로드

tools-uploads-queued = 대기 중

tools-uploads-running = 실행 중

tools-uploads-paused = 일시 정지됨

tools-uploads-interrupted = 중단됨

tools-uploads-failed = 실패

tools-uploads-abort-pending = 정리 대기 중

tools-uploads-cancelled = 취소됨

tools-uploads-complete = 완료됨

tools-uploads-active = 활성

tools-uploads-revoking = 취소 처리 중

tools-uploads-revoked = 취소됨

tools-uploads-preparing = 준비 중

tools-uploads-expired = 만료됨

tools-uploads-recovery-ambiguous = 원격 객체 키를 확인하세요. WebDAV MOVE 응답을 받지 못했다면 게시된 객체를 다시 읽어 결과를 확인하세요. S3 업로드 ID를 잃어버렸다면 미완료 업로드를 확인하세요.

tools-uploads-recovery-auth = 이 출처에 대해 계정을 인증하고 읽기 및 쓰기 권한을 확인하세요.

tools-uploads-recovery-busy = 단계를 확인하고 자원을 사용할 수 있을 때 재개하세요.

tools-uploads-recovery-changed = 원본 또는 원격에서 다시 읽은 내용이 변경되었습니다. 양쪽 복사본과 예상 SHA-256 값을 확인하세요.

tools-uploads-recovery-cleanup = 백엔드의 임시 객체 또는 멀티파트 세션을 확인하세요. 백엔드에서 삭제한 후 다시 취소해 정리가 완료되었는지 확인하세요.

tools-uploads-recovery-conflict = 기존 객체와 연결된 단계를 확인하세요. 두 파일을 모두 보존하려면 다른 키를 사용하세요.

tools-uploads-recovery-config = 엔드포인트, 계정, 상대 객체 키, 리전과 SHA-256 참조값을 확인하세요.

tools-uploads-recovery-limit = 계속하기 전에 2 GiB 이하의 원본을 선택하거나 완료된 기록을 삭제하세요.

tools-uploads-recovery-links = 취소 가능한 링크를 사용하려면 검증된 업로드와 이 기능을 허용한 비공개 S3 대상이 필요합니다. 복사, 읽기, 삭제 권한도 있어야 합니다.

tools-uploads-recovery-expiry = 링크가 비활성 상태이거나 만료되었습니다. 다시 접근을 허용하려면 새 링크를 만드세요.

tools-uploads-recovery-local = 원본이 절대 경로로 지정된 읽을 수 있는 일반 파일인지 확인하세요.

tools-uploads-recovery-missing = 프로필의 업로드 대상, 단계 및 링크를 새로 고치세요.

tools-uploads-recovery-network = 서버를 확인하고 마지막으로 영구 저장된 수신 확인 지점부터 같은 단계를 재개하세요.

tools-uploads-recovery-quota = 크기, 용량 한도 또는 요청 빈도 때문에 대상에서 거부했습니다. 공간을 확보하거나 잠시 기다린 뒤 재개하세요.

tools-uploads-recovery-storage = 프로필은 보존하고 로컬 여유 공간, 권한과 데이터베이스 버전을 확인하세요.

tools-uploads-recovery-redirect = 백엔드의 최종 URL을 사용하고 해당 출처를 인증한 뒤 재개하세요.
