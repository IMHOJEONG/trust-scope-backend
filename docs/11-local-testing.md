# 로컬 테스트 가이드

이 문서는 TrustScope scanner backend를 로컬에서 직접 실행하고 확인하는 가장 빠른 방법을 정리합니다.

## 1. 가장 먼저 실행할 것

프로젝트 루트에서 아래 순서로 확인하면 됩니다.

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
cargo fmt --check
cargo check
cargo test
```

의미는 다음과 같습니다.

- `cargo fmt --check`: 포맷이 맞는지 확인합니다.
- `cargo check`: 컴파일이 되는지 빠르게 확인합니다.
- `cargo test`: 현재 구현된 단위 테스트와 통합 성격의 검증을 실행합니다.

## 2. 서버를 로컬에서 띄우는 방법

### 가장 단순한 개발 실행

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
cargo run
```

기본 주소는 아래와 같습니다.

- `http://127.0.0.1:4001`

### 인증과 rate limiting까지 같이 확인하는 실행 예시

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
API_AUTH_ENABLED=true \
SCANNER_API_TOKEN=local-dev-token \
ALLOWED_ORIGINS=http://localhost:3000 \
RATE_LIMIT_ENABLED=true \
RATE_LIMIT_REQUESTS=3 \
RATE_LIMIT_WINDOW_SECS=60 \
cargo run
```

이 실행 예시는 아래를 함께 검증하기 좋습니다.

- 인증 토큰이 없으면 401이 나오는지
- 올바른 토큰이면 요청이 통과하는지
- 짧은 횟수 제한으로 429가 잘 발생하는지

## 3. 자동 스모크 테스트 스크립트

반복 확인이 편하도록 아래 스크립트를 추가했습니다.

- `scripts/local-smoke-test.sh`

### 실행 전 준비

터미널 1개에서 서버를 먼저 띄웁니다.

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
API_AUTH_ENABLED=true \
SCANNER_API_TOKEN=local-dev-token \
ALLOWED_ORIGINS=http://localhost:3000 \
RATE_LIMIT_ENABLED=true \
RATE_LIMIT_REQUESTS=3 \
RATE_LIMIT_WINDOW_SECS=60 \
cargo run
```

다른 터미널에서 스모크 테스트를 실행합니다.

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
RATE_LIMIT_REQUESTS=3 ./scripts/local-smoke-test.sh
```

### 스크립트가 확인하는 항목

1. `GET /health`가 `200`인지
2. 토큰 없이 `POST /api/v1/scans` 호출 시 `401`인지
3. 토큰 포함 호출 시 `200`인지
4. 요청을 반복했을 때 `429 Too Many Requests`가 발생하는지

### 스크립트에서 바꿀 수 있는 환경 변수

```bash
BASE_URL=http://127.0.0.1:4001
SCAN_URL=https://example.com
ORIGIN=http://localhost:3000
API_TOKEN=local-dev-token
EXPECT_AUTH_FAILURE=true
EXPECT_RATE_LIMIT=true
EXPECT_SCAN_STATUS=200
RATE_LIMIT_REQUESTS=3
```

예를 들어 포트를 바꿨다면 이렇게 실행하면 됩니다.

```bash
BASE_URL=http://127.0.0.1:5000 RATE_LIMIT_REQUESTS=3 ./scripts/local-smoke-test.sh
```

주의할 점도 있습니다.

- `SCAN_URL`은 공개적으로 접근 가능한 `http` 또는 `https` 주소여야 합니다.
- `localhost`, 사설 IP, 메타데이터 IP 같은 주소는 현재 검증 정책상 의도적으로 차단됩니다.
- 현재 실행 환경처럼 외부 네트워크가 막혀 있으면 인증된 scan 요청이 `200`이 아니라 `502` 등으로 끝날 수 있습니다. 이 경우 `EXPECT_SCAN_STATUS=502`처럼 기대 상태 코드를 맞춰서 미들웨어 흐름만 검증할 수 있습니다.

## 4. curl로 수동 확인하는 방법

### health 확인

```bash
curl http://127.0.0.1:4001/health
```

### 인증 없이 scan 호출

```bash
curl -i -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -H 'Origin: http://localhost:3000' \
  --data '{"url":"https://example.com"}'
```

예상 결과:

- `API_AUTH_ENABLED=true`이면 `401`
- `API_AUTH_ENABLED=false`이면 `200` 또는 요청 데이터 기준의 다른 검증 응답

### 인증 포함 scan 호출

```bash
curl -i -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer local-dev-token' \
  -H 'Origin: http://localhost:3000' \
  --data '{"url":"https://example.com"}'
```

## 5. `rate_limit.rs` 컴파일 오류가 보일 때

현재 기준으로는 실제 crate 컴파일은 통과합니다.

```bash
cd /Users/coder/Desktop/project/trust-scope-backend
cargo check
```

만약 VSCode에서만 `rate_limit.rs` 오류가 남아 있다면 아래 순서로 확인하면 됩니다.

### 가장 흔한 원인

- VSCode가 `trust-scope-backend`가 아니라 다른 폴더를 workspace root로 보고 있는 경우
- `rust-analyzer`가 이전 진단 캐시를 들고 있는 경우
- 프론트엔드 레포와 백엔드 레포를 같이 열어둬서 Cargo workspace 인식이 꼬인 경우

### 확인 순서

1. VSCode에서 실제로 연 폴더가 `/Users/coder/Desktop/project/trust-scope-backend`인지 확인합니다.
2. 터미널에서 `cargo check`가 통과하는지 먼저 확인합니다.
3. 명령 팔레트에서 `Rust Analyzer: Restart Server`를 실행합니다.
4. 그래도 남으면 VSCode 창을 다시 로드합니다.
5. 마지막으로 `cargo clean && cargo check`를 실행해서 빌드 캐시를 비웁니다.

## 6. 지금 단계에서 추천하는 로컬 검증 순서

처음에는 아래 순서가 가장 안전합니다.

1. `cargo test`
2. `cargo run`
3. `curl /health`
4. 토큰 없이 `POST /api/v1/scans`
5. 토큰 포함 `POST /api/v1/scans`
6. `scripts/local-smoke-test.sh`로 반복 검증

이 순서가 좋은 이유는, 문제를 찾을 때 범위를 빠르게 줄일 수 있기 때문입니다.

- 테스트 실패면 코드 레벨 문제
- 서버 기동 실패면 설정 문제
- health 실패면 앱 부팅 문제
- scan 실패면 인증, 검증, 스캐너 로직 문제
- rate limit 실패면 미들웨어 정책 문제
