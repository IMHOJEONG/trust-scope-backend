# TrustScope Rust 백엔드 스캐폴드 가이드

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 `services/trust-scope-scanner`에 만든 Rust 백엔드 스캐폴드를 초보자 기준으로 설명합니다.

단순히 "파일을 만들었다" 수준이 아니라, 아래 질문에 답하는 문서로 작성합니다.

- 왜 코드를 이렇게 구성했는가
- 왜 이 라이브러리를 썼는가
- 구조를 어떻게 읽어야 하는가
- 어디서 코드를 재사용하는가
- Rust 백엔드를 만들 때 무엇을 알아야 하는가

## 이번에 만든 결과물

생성 경로:

- `services/trust-scope-scanner`

핵심 파일:

- `Cargo.toml`
- `README.md`
- `.env.example`
- `src/main.rs`
- `src/app.rs`
- `src/config.rs`
- `src/error.rs`
- `src/api/*`
- `src/domain/*`
- `src/scanner/*`

## 이 스캐폴드가 하는 일

현재 이 서비스는 아래 기능을 수행합니다.

### 1. 서버 기동

- Axum 기반 HTTP 서버 실행

### 2. 헬스 체크

- `GET /health`

### 3. 기본 스캔 API

- `POST /api/v1/scans`

요청 예시:

```json
{
  "url": "https://example.com"
}
```

응답 예시:

- 대상 host/ip
- findings
- raw headers
- metrics
- audit entries

즉, 프론트의 `Security Scanner` 화면이 기대하는 데이터 모양을 Rust 서비스가 만들 수 있게 뼈대를 잡아둔 상태입니다.

## 왜 이 구조로 나눴는가

이번 구조는 "초보자도 따라가기 쉬운 최소 분리"를 목표로 했습니다.

```txt
src/
  api/
  domain/
  scanner/
  app.rs
  config.rs
  error.rs
  main.rs
```

### `main.rs`

역할:

- 프로그램 시작점
- 로깅 초기화
- 설정 읽기
- 서버 바인딩

왜 분리했는가:

- Rust에서는 `main.rs`가 너무 커지기 쉽습니다.
- 그래서 `main.rs`는 "시작만 담당"하게 두는 것이 좋습니다.

### `app.rs`

역할:

- Router 생성
- 공통 상태 `AppState` 구성
- middleware 부착

왜 분리했는가:

- 실제 앱 조립은 `main.rs`와 분리하는 편이 읽기 쉽습니다.
- 나중에 테스트할 때도 router 생성 함수만 따로 호출하기 쉽습니다.

### `config.rs`

역할:

- 환경변수 읽기
- 포트, 타임아웃, User-Agent 기본값 관리

왜 분리했는가:

- 설정은 코드 로직과 관심사가 다릅니다.
- 초반부터 한 파일에 묶어두면 나중에 env가 늘 때 관리가 어려워집니다.

### `error.rs`

역할:

- 앱 공통 에러 타입 정의
- HTTP 응답으로 변환

왜 분리했는가:

- 백엔드는 에러 흐름이 중요합니다.
- 매 handler마다 status code를 직접 만들기 시작하면 코드가 금방 지저분해집니다.

### `api/`

역할:

- HTTP route와 handler 모음

현재 포함:

- `health.rs`
- `scans.rs`

왜 분리했는가:

- URL 때문에 존재하는 코드는 `api/`에 두는 것이 자연스럽습니다.
- 나중에 `jobs.rs`, `reports.rs` 같은 식으로 확장하기 좋습니다.

### `domain/`

역할:

- 요청/응답 타입 정의

왜 분리했는가:

- "HTTP handler 코드"와 "데이터 구조"를 섞으면 파일이 빨리 커집니다.
- 특히 프론트와 맞춰야 하는 응답 shape는 독립적으로 읽히는 편이 좋습니다.

### `scanner/`

역할:

- 실제 스캔 로직
- 재사용 가능한 보안 규칙

현재 포함:

- `service.rs`
- `rules.rs`

왜 분리했는가:

- 스캔 동작 자체는 HTTP route와 별개 관심사입니다.
- 나중에 CLI, queue worker, background job에서도 같은 스캔 로직을 재사용할 수 있습니다.

## 왜 이 라이브러리를 사용했는가

## 1. `axum`

용도:

- HTTP 서버와 라우팅

선택 이유:

- Rust 웹 입문용으로 구조가 비교적 깔끔합니다.
- handler 함수가 읽기 쉽고, 상태 주입 방식도 단순합니다.
- Tokio와 잘 붙습니다.

초보자 관점 장점:

- "함수 기반 route"라서 mental model이 단순함
- `State`, `Json` 추출기가 직관적임

## 2. `tokio`

용도:

- async runtime
- TCP listener
- DNS lookup

선택 이유:

- 지금 서비스는 네트워크 요청 중심입니다.
- Rust에서 async 네트워크 서버를 만들 때 사실상 표준에 가깝습니다.

초보자 포인트:

- `async fn`이 실제로 실행되려면 runtime이 필요합니다.
- 그 runtime 역할을 Tokio가 합니다.

## 3. `reqwest`

용도:

- 대상 URL에 HTTP 요청

선택 이유:

- Rust에서 가장 널리 쓰이는 HTTP 클라이언트 중 하나입니다.
- 사용성이 좋고, JSON/TLS 설정도 편합니다.

왜 `rustls-tls`를 썼는가:

- 시스템 OpenSSL 의존성을 줄일 수 있습니다.
- 보안 스캐너 성격상 TLS 제어를 비교적 예측 가능하게 가져가기 좋습니다.

## 4. `serde`

용도:

- JSON 직렬화/역직렬화

선택 이유:

- Rust에서 JSON 타입 변환의 표준입니다.
- 프론트와 맞는 응답 shape를 만들 때 거의 필수입니다.

## 5. `tower-http`

용도:

- CORS
- request trace logging

선택 이유:

- Axum 생태계에서 미들웨어를 붙일 때 자연스럽습니다.
- 나중에 compression, timeout, request id 같은 것도 여기 계열로 늘리기 쉽습니다.

## 6. `tracing`, `tracing-subscriber`

용도:

- 로그
- 요청 흐름 추적

선택 이유:

- Rust 백엔드에서는 `println!`보다 structured logging이 훨씬 낫습니다.
- 운영 환경으로 갈수록 로그 중요도가 커집니다.

## 7. `thiserror`

용도:

- 에러 타입 선언 간소화

선택 이유:

- 초보자가 직접 `Display`, `Error`를 다 구현하면 진입장벽이 높습니다.
- `thiserror`는 "에러 타입을 명확하게 만들되 문법 부담은 줄여주는" 선택입니다.

## 8. `url`

용도:

- 입력 URL 검증

선택 이유:

- 문자열 검증을 직접 하면 엣지 케이스가 많습니다.
- URL은 라이브러리로 파싱하는 것이 안전합니다.

## 요청이 처리되는 흐름

`POST /api/v1/scans` 요청이 들어오면 아래 순서로 흘러갑니다.

1. `src/api/scans.rs`
2. `AppState`에서 `SecurityScanner` 꺼냄
3. `src/scanner/service.rs`의 `scan()` 호출
4. URL 검증
5. DNS 조회로 IP 확인
6. `reqwest`로 실제 URL 요청
7. 응답 헤더를 `src/scanner/rules.rs`에 전달
8. findings / metrics / audit entries 생성
9. `domain/scan.rs`의 `ScanResponse`로 JSON 응답 반환

이 흐름을 보면 중요한 원칙이 하나 있습니다.

- API는 "요청을 받는 곳"
- scanner는 "일을 하는 곳"
- domain은 "데이터 모양을 정의하는 곳"

## 코드 재사용은 어디서 일어나는가

이번 구조에서 재사용 포인트는 `scanner/`입니다.

### `scanner/service.rs`

재사용 가능 이유:

- HTTP route에 묶이지 않음
- 입력 URL만 주면 결과를 돌려주는 서비스 역할

나중에 재사용 가능한 곳:

- API handler
- background job worker
- CLI 도구
- 테스트

### `scanner/rules.rs`

재사용 가능 이유:

- "헤더를 받아서 판정"하는 순수 규칙 모음에 가깝기 때문

나중에 재사용 가능한 곳:

- 동기 스캔
- 비동기 job
- fixture 기반 테스트
- 다른 출력 포맷 생성기

즉, 재사용 전략은 이렇게 잡았습니다.

- 네트워크 I/O는 `service.rs`
- 보안 판단 규칙은 `rules.rs`

이렇게 나누면 나중에 유지보수가 훨씬 편해집니다.

## 프론트와의 연결 관점

현재 프론트는 아래 shape를 기대하고 있습니다.

- `address`
- `target`
- `tabs`
- `activeTab`
- `metrics`
- `findings`
- `rawHeaders`
- `auditEntries`

이번 Rust 스캐폴드도 이 shape를 최대한 비슷하게 맞췄습니다.

이유는 간단합니다.

- 프론트 mapper를 크게 바꾸지 않아도 되고
- UI와 백엔드 연결 실험이 빨라지기 때문입니다.

## 왜 처음부터 모든 걸 넣지 않았는가

초보자일수록 "기능을 한 번에 크게 넣는 것"보다 "흐름이 보이는 최소 구조"가 중요합니다.

그래서 이번 스캐폴드는 일부러 아래 범위까지만 넣었습니다.

- health check
- 단일 scan endpoint
- 기본 URL 검증
- 기본 헤더 분석
- 응답 정규화

아직 안 넣은 것:

- DB
- queue
- background job
- PDF report
- full TLS certificate parser
- OWASP ZAP / Nuclei adapter

이렇게 해야 처음 실행과 디버깅이 쉬워집니다.

## Rust 백엔드 구축 시 알아야 할 핵심 사항

## 1. 소유권보다 먼저 "경계"를 신경 쓰기

Rust 입문자는 보통 소유권 문법에만 집중하게 됩니다.

하지만 백엔드는 먼저 아래 경계를 잡는 게 더 중요합니다.

- 어디서 요청을 받는가
- 어디서 비즈니스 로직을 수행하는가
- 어디서 데이터 shape를 정의하는가
- 어디서 에러를 HTTP로 바꾸는가

이번 구조는 그 경계를 먼저 보여주기 위해 이렇게 나뉘어 있습니다.

## 2. 비동기 서버는 timeout이 기본

네트워크 스캔은 외부 서비스에 의존합니다.

그래서 반드시 신경 써야 하는 것:

- connect timeout
- overall request timeout
- retry 정책
- concurrency limit

이번 스캐폴드는 최소한의 timeout만 넣었습니다.

## 3. 입력 검증은 초기에 넣는 것이 좋다

스캐너는 특히 사용자 입력 URL을 그대로 받습니다.

그래서 최소한 초기에 넣어야 할 것:

- scheme 제한
- localhost/internal IP 차단 여부
- private network 접근 정책
- redirect 허용 정책

현재는 `http`와 `https`만 허용합니다.

운영 환경에서는 SSRF 방어 정책을 더 강하게 추가해야 합니다.

## 4. 스캔 엔진과 UI 서버는 결국 분리되는 경우가 많다

초기에는 한 프로세스로 시작해도 됩니다.

하지만 보통 시간이 지나면 아래 이유로 분리합니다.

- 스캔 시간이 길어짐
- 병렬 작업이 늘어남
- 작업 취소/재시도 필요
- 로그와 결과 저장 필요

그래서 지금부터도 scanner 로직을 route와 분리해두는 게 좋습니다.

## 5. 보안 도구 raw 결과를 그대로 프론트에 던지지 않기

이건 매우 중요합니다.

백엔드는:

- raw scan result 수집
- 내부 규칙으로 정규화
- 프론트용 shape로 변환

을 담당해야 합니다.

그래야 프론트가 도구 종속적으로 망가지지 않습니다.

## 앞으로 추천하는 다음 단계

### 1단계

- `cargo run`으로 서비스 실행
- `GET /health` 확인
- `POST /api/v1/scans` 호출

### 2단계

- 프론트 `Security Scanner` 화면과 연결
- fixture 대신 실제 응답 사용

### 3단계

- SSRF 방어 정책 추가
- private IP 차단
- redirect 제어
- 허용 도메인 정책 검토

### 4단계

- TLS certificate 정보 수집 확장
- async job 모델 도입
- scan history 저장

### 5단계

- Nuclei adapter 또는 ZAP adapter 검토

## 초보자 기준으로 꼭 기억하면 좋은 한 줄

Rust 백엔드는 "문법을 다 알아야 시작하는 것"이 아니라, "경계를 잘 나누고 작은 실행 흐름을 먼저 만드는 것"이 더 중요합니다.

이번 스캐폴드는 그 첫 출발점으로 보면 됩니다.
