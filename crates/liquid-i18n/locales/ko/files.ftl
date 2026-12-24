## Files. Missing translations use the English catalog.

tools-files-list = 파일 전송

tools-files-start = FTP, FTPS 또는 SFTP로 파일 다운로드

tools-files-status = 작업 상세 보기

tools-files-pause = 일시 중지하고 부분 파일의 대기 중인 쓰기 완료

tools-files-resume = 확인된 체크포인트에서 재개

tools-files-restart = 부분 파일을 처음부터 다시 받기

tools-files-retire = 파일은 보존하고 기록 삭제

tools-files-capabilities = 사용 가능한 프로토콜 확인

tools-files-username = 서버 사용자 이름(익명 FTP는 비워 둠)

tools-files-pin = SSH 서버 SHA-256 지문

tools-files-key = 로컬 SSH 개인 키(선택 사항)

tools-files-ca = 신뢰할 FTPS CA(선택 사항)

tools-files-tls = FTPS 모드(implicit 또는 explicit)

tools-files-max = 이 파일의 최대 바이트 수

tools-files-job = { $id } · { $protocol } · { $state } · { $bytes }바이트 확인됨

tools-files-queued = 대기 중

tools-files-running = 전송 중

tools-files-paused = 일시 정지됨

tools-files-interrupted = 중단됨

tools-files-failed = 조치 필요

tools-files-ready = 게시 대기 중

tools-files-completed = 완료됨

tools-files-empty = 이 프로필에는 파일 전송이 없습니다.

tools-files-platform-available = 안전한 파일 게시 사용 가능

tools-files-platform-pending = 이 플랫폼에서의 파일 게시 기능은 검증 대기 중입니다

tools-files-verified = 참조값과 대조해 SHA-256 검증 완료

tools-files-calculated = 로컬에서 SHA-256 계산 완료

tools-files-retired = 기록을 삭제했습니다

tools-files-partial = 디스크에 부분 파일을 보존했습니다

tools-files-fix-input = 프로토콜, 절대 경로, TLS 모드, 인증 항목을 확인하세요.

tools-files-fix-host-pin-required = SSH 서버 관리자에게 받은 호스트 키의 SHA-256 지문을 입력하세요.

tools-files-fix-login-required = 사용자 이름과 인증된 계정 또는 로컬 개인 키를 지정하세요.

tools-files-fix-cleartext-credentials = 루프백 외부로 암호를 전송하려면 FTPS 또는 SFTP를 사용하세요.

tools-files-fix-explicit-port = ftps:// URL에 AUTH TLS 포트를 지정하세요. 일반적으로 21입니다.

tools-files-fix-backend-unavailable = 시스템의 curl 버전과 기능 목록에서 지원하는 프로토콜을 확인하세요.

tools-files-fix-platform = 파일 핸들을 통한 게시는 이 플랫폼에서 검증해야 합니다.

tools-files-fix-peer-identity = 독립된 경로로 CA, TLS 호스트 이름 또는 SSH 호스트 키 지문을 확인하세요.

tools-files-fix-tls = FTPS 포트, implicit/explicit 모드, 인증서 체인을 확인하세요.

tools-files-fix-authentication = 재시도하기 전에 사용자 이름, 계정 또는 개인 키를 확인하세요.

tools-files-fix-not-found = 원격 파일 경로와 원격 사용자의 권한을 확인하세요.

tools-files-fix-resume-unsupported = 서버가 지정한 오프셋을 거부했습니다. 부분 파일을 확인하고 처음부터 다시 시작하세요.

tools-files-fix-identity-changed = 부분 파일 또는 원본이 변경되었습니다. 다시 시작하기 전에 체크섬을 확인하세요.

tools-files-fix-restart-required = 부분 파일을 확인하고 처음부터 다시 시작해 전체 파일을 받으세요.

tools-files-fix-sha256-mismatch = 받은 파일이 SHA-256 참조값과 일치하지 않습니다. 다시 시작하기 전에 원본과 다이제스트를 확인하세요.

tools-files-fix-output-exists = 기존 파일을 보존하거나 이동하세요. 재개하면 데이터를 다시 전송하지 않고 게시를 재시도합니다.

tools-files-fix-publication-ready = 재개하면 디스크에 준비된 파일을 게시합니다.

tools-files-fix-limit = 이 프로필의 바이트 한도와 세션 수, 작업 수를 확인하세요.

tools-files-fix-storage = 여유 공간, 권한, 프로필 저널의 무결성을 확인하세요.

tools-files-fix-profile-version = 이 버전의 프로필 저널을 열려면 Liquid를 업데이트하세요.

tools-files-fix-rate-changed = 속도 제한이 변경되었습니다. 새 제한으로 재개하세요. 참조 체크섬이 없는 작업은 처음부터 다시 시작하세요.

tools-files-fix-id-conflict = 다른 매개변수로 요청하려면 새 요청 ID를 사용하세요.

tools-files-fix-active = 작업 기록을 삭제하기 전에 이 세션을 일시 중지하세요.

tools-files-fix-job-missing = 이 프로필의 파일 전송 목록을 확인하세요.

tools-files-fix-paused = 작업의 체크포인트를 확인하고 준비되면 재개하세요.

tools-files-fix-transport = 체크포인트에서 재개하기 전에 연결과 서버를 확인하세요.
