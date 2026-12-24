## Workflows. Missing translations use the English catalog.

tools-workflows-op-rules = 설정된 규칙

tools-workflows-op-rule = 규칙 상세 보기

tools-workflows-op-preview-extract = 압축 해제 규칙 준비

tools-workflows-op-preview-command = 다운로드 후 실행할 명령 준비

tools-workflows-op-preview = 처리 단계 편집 및 미리 보기

tools-workflows-op-save = 검토한 규칙 확정

tools-workflows-op-apply = 게시된 파일에 적용

tools-workflows-op-runs = 처리 단계 실행 기록

tools-workflows-op-inspect = 실행 상세 보기

tools-workflows-op-password = 압축 파일 암호 입력

tools-workflows-op-decide = 이 단계의 결과 확정

tools-workflows-field-rule = 규칙 ID(영문자, 숫자, 하이픈)

tools-workflows-field-revision = 확인한 리비전(새로 만들려면 0)

tools-workflows-field-enabled = 확정할 때 규칙 활성화

tools-workflows-field-suffix = 파일 이름의 접미사 또는 *

tools-workflows-field-origin = 정확히 일치하는 출처(예: https://example.org)

tools-workflows-field-directory = 정확히 일치하는 원본 디렉터리

tools-workflows-field-queue = 대기열 UUID(디렉터리, 출처, 대기열 중 하나 지정)

tools-workflows-field-sample = 테스트할 게시 파일의 UUID(선택 사항)

tools-workflows-field-extract-to = 압축을 풀 파일을 담을 기존 상위 폴더

tools-workflows-field-parts = 분할 파일 수(.001부터)

tools-workflows-field-max-files = 압축을 풀 최대 항목 수

tools-workflows-field-max-bytes = 압축 해제 후 최대 바이트 수

tools-workflows-field-program = 신뢰하는 실행 파일(절대 경로)

tools-workflows-field-arguments = JSON 인자 목록. file, name, sha256, extracted는 중괄호로 묶으세요

tools-workflows-field-timeout = 명령 제한 시간(초)

tools-workflows-field-destination = 업로드 대상 UUID(선택 사항)

tools-workflows-field-object-key = 원격 객체 키

tools-workflows-field-webhook = 마지막에 알릴 웹훅 UUID(선택 사항)

tools-workflows-field-review = 미리 보기 다이제스트

tools-workflows-field-artifact = 게시된 파일 UUID

tools-workflows-field-before = 이전 페이지의 커서(선택 사항)

tools-workflows-field-run = 실행 UUID

tools-workflows-field-password = 한 번만 사용할 암호

tools-workflows-field-decision = 실행 결과 처리 방법

tools-workflows-state-queued = 대기 중

tools-workflows-state-running = 처리 중

tools-workflows-state-parts = 분할 파일의 게시 대기 중

tools-workflows-state-password = 압축 파일 암호가 필요합니다

tools-workflows-state-delivery = 대상의 확인 대기 중

tools-workflows-state-failed = 단계가 실패했습니다. 다운로드한 파일은 보존됩니다.

tools-workflows-state-unknown = 결과를 알 수 없습니다. 재시도하기 전에 어떤 동작이 수행됐는지 확인하세요.

tools-workflows-state-completed = 모든 단계 완료

tools-workflows-state-aborted = 사용자가 단계를 중지함

tools-workflows-phase-extract = 압축 해제

tools-workflows-phase-command = 명령 실행

tools-workflows-phase-upload = 파일 업로드

tools-workflows-phase-notify = 알림

tools-workflows-on = 활성 규칙

tools-workflows-off = 비활성 규칙

tools-workflows-no-rules = 아직 규칙이 없습니다. 규칙을 준비하고 수행할 동작을 검토하세요.

tools-workflows-no-runs = 실행 기록이 없습니다

tools-workflows-match = 예시 파일이 이 규칙의 적용 범위에 해당합니다.

tools-workflows-miss = 예시 파일이 이 규칙의 적용 범위를 벗어납니다.

tools-workflows-edit = 이 규칙 편집

tools-workflows-more = 이전 실행 보기

tools-workflows-refresh = 상태 새로 고침

tools-workflows-retry = 이 단계 재시도

tools-workflows-accept = 수행 결과를 확인하고 수락

tools-workflows-abort = 남은 단계 중지

tools-workflows-line-rule = 규칙 · { $value }

tools-workflows-line-revision = 리비전 · { $value }

tools-workflows-line-suffix = 파일 접미사 · { $value }

tools-workflows-line-origin = 출처 · { $value }

tools-workflows-line-dir = 원본 디렉터리 · { $value }

tools-workflows-line-queue = 대기열 · { $value }

tools-workflows-line-target = 압축 해제 폴더 · { $value }

tools-workflows-line-parts = 분할 파일 수 · { $value }

tools-workflows-line-files = 최대 항목 수 · { $value }

tools-workflows-line-bytes = 최대 바이트 수 · { $value }

tools-workflows-line-program = 실행 파일 · { $value }

tools-workflows-line-args = 인자 · { $value }

tools-workflows-line-time = 제한 시간(초) · { $value }

tools-workflows-line-pin = 실행 파일의 SHA-256 · { $value }

tools-workflows-line-destination = 업로드 대상 · { $value }

tools-workflows-line-key = 원격 객체 · { $value }

tools-workflows-line-hook = 웹훅 · { $value }

tools-workflows-line-stages = 실행 순서 · { $value }

tools-workflows-line-review = 미리 보기 다이제스트 · { $value }

tools-workflows-line-run = 실행 · { $value }

tools-workflows-line-artifact = 파일 · { $value }

tools-workflows-line-stage = 단계 · { $value }

tools-workflows-line-code = 사유 · { $value }

tools-workflows-op-prune = 종료된 워크플로 기록 정리

tools-workflows-field-keep-days = 보관 일수. 이 기간보다 오래된 대기 중 게시물에는 자동화를 적용하지 않습니다

tools-workflows-line-pruned-runs = 정리한 종료 실행 기록 · { $value }

tools-workflows-line-pruned-artifacts = 정리한 파일 참조 · { $value }

tools-workflows-line-cutoff = 자동화 적용 기준 시각(유닉스 밀리초) · { $value }

tools-workflows-op-artifacts = 게시된 파일

tools-workflows-no-artifacts = 게시된 파일이 없습니다

tools-workflows-line-source = 게시된 파일 · { $value }

tools-workflows-line-sha = SHA-256 · { $value }

tools-workflows-preview-sample = 미리 보기에 사용 · { $value }

tools-workflows-apply-sample = 적용 대상 · { $value }

tools-workflows-select-artifact = 게시된 파일 선택
