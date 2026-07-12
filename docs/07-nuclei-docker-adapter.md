# TrustScope Nuclei Docker Adapter 설정 가이드

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 `trust-scope-backend`에 추가한 **Nuclei Docker adapter scaffold**의 목적과 사용 방법을 설명합니다.

중요한 전제:

- Nuclei는 **추가 스캐너**입니다.
- phase-1의 입력 URL 검증 + 차단 정책을 대체하지 않습니다.
- 즉, **입력 검증은 항상 먼저**, 그 다음에 선택된 스캐너가 실행됩니다.

## 왜 지금 Nuclei를 추가했는가

현재 내부 Rust scanner는:

- URL 검증
- 기본 HTTP 요청
- CORS / security header 분석

에 적합합니다.

하지만 나중에는:

- 템플릿 기반 탐지
- 취약점 카탈로그 확장
- 외부 스캐너 연동 실험

이 필요할 수 있습니다.

그래서 지금 단계에서는 Nuclei를 바로 필수 의존성으로 만들지 않고,

- 설정만 추가하고
- adapter 구조를 만들고
- default는 `internal`로 유지

하는 방식으로 넣었습니다.

## 현재 추가된 구성

코드 위치:

- `src/config.rs`
- `src/scanner/service.rs`
- `src/scanner/nuclei.rs`

### 현재 backend 선택값

- `internal`
- `nuclei`

기본값:

- `internal`

즉, 아무 설정도 바꾸지 않으면 기존 Rust 내부 scanner가 계속 동작합니다.

## 환경변수 설정

`.env.example` 기준:

```env
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
NUCLEI_DOCKER_BIN=docker
NUCLEI_IMAGE=projectdiscovery/nuclei:latest
NUCLEI_TIMEOUT_SECS=30
NUCLEI_RATE_LIMIT=10
NUCLEI_CONCURRENCY=5
NUCLEI_SEVERITIES=critical,high,medium,low,info
NUCLEI_TEMPLATES_DIR=
```

## 각 설정 설명

### `SCANNER_BACKEND`

가능 값:

- `internal`
- `nuclei`

의미:

- 어떤 스캐너 구현을 사용할지 선택합니다.

### `NUCLEI_ENABLED`

가능 값:

- `true`
- `false`

의미:

- `nuclei` backend를 실수로 켜지 않도록 하는 안전 스위치입니다.

동작:

- `SCANNER_BACKEND=nuclei`
- `NUCLEI_ENABLED=false`

이면 서버가 설정 오류로 처리합니다.

### `NUCLEI_DOCKER_BIN`

기본값:

- `docker`

의미:

- Docker 실행 파일 경로를 지정합니다.

### `NUCLEI_IMAGE`

기본값:

- `projectdiscovery/nuclei:latest`

의미:

- 실행할 Docker 이미지 태그입니다.

### `NUCLEI_TIMEOUT_SECS`

의미:

- Nuclei 실행 timeout 관련 기본값입니다.

### `NUCLEI_RATE_LIMIT`

의미:

- `-rl`로 전달되는 요청 속도 제한입니다.

### `NUCLEI_CONCURRENCY`

의미:

- `-c`로 전달되는 동시성입니다.

### `NUCLEI_SEVERITIES`

예:

```env
NUCLEI_SEVERITIES=critical,high
```

의미:

- severity 필터입니다.
- Docker 실행 시 `-severity critical,high` 같은 형태로 전달됩니다.

### `NUCLEI_TEMPLATES_DIR`

의미:

- 특정 템플릿 경로를 지정하고 싶을 때 사용합니다.
- 값이 있으면 `-t` 인자로 전달됩니다.

## Docker 설치가 아직 없으면?

괜찮습니다.

현재 구조는:

- 코드에 adapter는 추가됨
- 기본 backend는 `internal`
- Docker가 없어도 `internal` backend는 정상 동작

즉, 지금 당장 Nuclei를 반드시 설치해야 phase-1이 진행되는 건 아닙니다.

다만 아래를 하려면 필요합니다.

- `SCANNER_BACKEND=nuclei`로 실제 실행
- Docker 기반 Nuclei command 테스트

## 실제 사용 순서

### 1. 이미지 pull

```bash
docker pull projectdiscovery/nuclei:latest
```

### 2. env 변경

```env
SCANNER_BACKEND=nuclei
NUCLEI_ENABLED=true
```

필요하면 추가:

```env
NUCLEI_SEVERITIES=critical,high
NUCLEI_RATE_LIMIT=5
NUCLEI_CONCURRENCY=3
```

### 3. 서버 실행

```bash
cargo run
```

### 4. API 호출

```bash
curl -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com"}'
```

## 현재 adapter가 하는 일

- Docker로 Nuclei 실행
- `-jsonl` 출력 수집
- 주요 필드 parse
- TrustScope response shape로 변환

즉, raw Nuclei 출력 그대로가 아니라,

- `findings`
- `metrics`
- `auditEntries`
- `rawHeaders`

형태로 정규화합니다.

## 왜 이 방식이 좋은가

### 1. 프론트가 도구에 덜 묶임

나중에:

- Nuclei 제거
- ZAP 추가
- 자체 scanner 강화

를 해도 프론트 shape를 크게 안 바꿔도 됩니다.

### 2. 기본 scanner와 공존 가능

- `internal`
- `nuclei`

두 경로를 유지하면 비교 실험이 쉽습니다.

### 3. phase-1 안정성을 해치지 않음

기본값이 계속 `internal`이기 때문에,

- 기존 URL 검증
- 기존 scanner flow

를 깨지 않고 확장할 수 있습니다.

## 테스트는 무엇을 넣었는가

이번 adapter 추가와 함께 아래 테스트를 넣었습니다.

- scanner backend 문자열 파싱 테스트
- Nuclei severity CSV 파싱 테스트
- Docker command args 생성 테스트
- JSONL output -> TrustScope response 변환 테스트

즉, 실제 Docker 설치가 없어도 핵심 변환 로직은 테스트로 검증할 수 있습니다.

## 지금 단계에서 알아둘 점

### 1. Nuclei가 있어도 입력 검증은 제거하면 안 됨

이건 매우 중요합니다.

- Nuclei는 스캐너
- validation은 안전장치

입니다.

둘은 역할이 다릅니다.

### 2. `latest` 태그는 편하지만 고정 버전 전략도 필요함

개발 초반에는 `latest`로 빠르게 실험해도 되지만,
운영 단계에서는 버전 고정 태그를 검토하는 것이 좋습니다.

### 3. 지금 adapter는 scaffold에 가깝다

이미 동작 경로와 정규화 로직은 있지만,
운영형으로 가려면 아직 더 필요합니다.

예:

- template allowlist
- docker runtime 제한
- job queue
- 실행 로그 저장
- timeout/kill 정책

## 한 줄 결론

- phase-1 필수는 `internal` Rust scanner + 입력 URL 검증
- `Nuclei`는 지금부터 실험 가능한 **선택형 adapter**
- 둘은 대체 관계가 아니라 **계층이 다른 구성요소**입니다.
