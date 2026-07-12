# TrustScope 입력 URL 검증 및 차단 정책

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 `Security Scanner` 백엔드에서 가장 먼저 구현한 안전장치인 **입력 URL 검증 + 차단 정책**을 설명합니다.

이 단계는 단순 유효성 검사보다 더 중요합니다.

왜냐하면 보안 스캐너는:

- 사용자가 입력한 URL에 대신 요청을 보내고
- 잘못 설계하면 내부망 스캔 도구나 SSRF 프록시가 될 수 있기 때문입니다.

즉, 이 정책은 제품 기능 이전에 **서비스 방어선**입니다.

## 이번에 실제로 구현한 항목

구현 위치:

- `src/scanner/validation.rs`
- `src/scanner/service.rs`

### 현재 정책

#### 1. URL이 비어 있으면 거부

이유:

- 불필요한 예외 흐름을 초기에 차단하기 위해

#### 2. `http`, `https`만 허용

허용:

- `http://...`
- `https://...`

차단:

- `ftp://...`
- `file://...`
- 기타 custom scheme

이유:

- 현재 스캐너는 HTTP 계열 정책 분석기이기 때문입니다.
- 범위를 좁게 시작해야 예외 처리가 단순해집니다.

#### 3. URL 안의 계정 정보 차단

예:

- `https://user:pass@example.com`

이유:

- 민감 정보가 로그/에러 메시지에 섞일 수 있음
- 운영 정책상 허용하지 않는 편이 안전함

#### 4. hostname 차단

현재 차단:

- `localhost`
- `.localhost`
- `localhost.localdomain`
- `metadata.google.internal`

이유:

- 로컬 머신이나 metadata 계열은 스캐너 공개 API에서 기본 차단 대상입니다.

#### 5. DNS 조회 후 IP 차단

현재 차단하는 IPv4 범위:

- private ranges
- loopback
- link-local
- broadcast
- documentation ranges
- unspecified
- multicast
- `169.254.169.254`
- `100.64.0.0/10`
- `198.18.0.0/15`

현재 차단하는 IPv6 범위:

- loopback
- unspecified
- multicast
- unicast link-local
- unique local (`fc00::/7`)
- documentation (`2001:db8::/32`)
- deprecated site-local
- IPv4-mapped local/private 주소

이유:

- 사용자가 public hostname을 넣어도, 실제 DNS 결과가 내부망일 수 있기 때문입니다.
- 그래서 hostname만 보는 것이 아니라 **해석된 IP**까지 검사해야 합니다.

#### 6. redirect follow 비활성화

구현:

- `reqwest::redirect::Policy::none()`

이유:

- 외부 URL이 다른 private/internal 주소로 redirect할 수 있습니다.
- MVP 단계에서는 redirect를 따라가지 않는 쪽이 더 안전합니다.

## 왜 `validation.rs`를 따로 만들었는가

역할 분리 때문입니다.

- `validation.rs`: 스캔해도 되는 대상인지 판단
- `service.rs`: 실제 요청 보내고 결과 만들기

이렇게 분리한 이유:

1. 읽기 쉽다
2. 테스트하기 쉽다
3. 규칙 변경이 쉽다
4. 나중에 worker/CLI에서도 재사용 가능하다

즉, 입력 차단 정책은 일회성 코드가 아니라 **재사용 가능한 보안 규칙 계층**으로 본 것입니다.

## 요청 처리 흐름

1. 사용자가 `POST /api/v1/scans` 호출
2. `service.rs`가 `validate_scan_target()` 호출
3. URL parse
4. scheme 검사
5. credential 검사
6. hostname 차단 검사
7. DNS 조회
8. 해석된 IP 차단 검사
9. 통과 시에만 실제 HTTP 요청 수행
10. 헤더 분석 후 결과 반환

이 순서가 중요한 이유는:

- 네트워크 요청을 보내기 전에 막을 수 있는 건 먼저 막아야 하기 때문입니다.

## 왜 이렇게 보수적으로 시작하는가

초기 스캐너 서비스는 기능보다 안전이 우선입니다.

처음부터 완화하면 생길 수 있는 문제:

- SSRF
- metadata 탈취 시도
- 내부망 자산 스캔
- 예상 밖의 redirect 체인
- 운영자도 모르는 네트워크 접근

그래서 정책은 **처음엔 엄격하게**, 필요하면 나중에 점진적으로 완화하는 방식이 더 좋습니다.

## 현재 코드에서 재사용되는 지점

### `validate_scan_target()`

이 함수는 앞으로 아래 위치에서 재사용할 수 있습니다.

- scan API
- batch scan job
- CLI 테스트 도구
- admin-only scan panel

### `is_blocked_ip()` 계열 함수

이 함수들은 다음에 재사용하기 좋습니다.

- SSRF 방어 공통 유틸
- 다른 백엔드 endpoint
- allowlist/denylist 정책 테스트

즉 이번 구현은 단순한 endpoint hack이 아니라, 이후 모든 scan 기능의 기반 규칙이 됩니다.

## 지금 단계에서 의도적으로 안 한 것

아직 안 넣은 것:

- redirect를 일부만 허용하는 세밀 정책
- ASN / country based 정책
- 조직 allowlist 도메인 정책
- DNS rebinding 방어 고도화
- full CIDR config-driven policy
- DB 저장 기반 policy audit log

이유:

- 지금은 초보자도 이해 가능한 최소 구조를 우선 만들기 위해서입니다.
- 정책을 너무 한 번에 크게 만들면 오히려 전체 흐름이 안 보이게 됩니다.

## 다음 단계 추천

### 1. 테스트 강화

추가 추천 테스트:

- redirect 응답 처리
- public hostname이 private IP로 해석되는 경우
- IPv6 edge case
- malformed URL

### 2. 정책 외부 설정화

지금은 코드 상수 중심입니다.

나중에는 아래처럼 확장 가능합니다.

- env 기반 allowlist
- config 파일 기반 denylist
- 조직별 정책 분기

### 3. 프론트 연결

다음으로 가장 자연스러운 단계는:

- 프론트 입력창을 실제 form으로 바꾸고
- 이 endpoint를 호출하고
- 에러 메시지를 화면에 연결하는 것

## 초보자 기준으로 이해하면 좋은 포인트

### 1. validation은 "문자열 검사"가 아님

많이 헷갈리는 부분인데, 보안 스캐너의 validation은 단순히 URL 형식만 검사하는 게 아닙니다.

여기서 validation은:

- 어디로 요청해도 되는가
- 어떤 대상은 막아야 하는가
- 네트워크 위험을 어떻게 줄일 것인가

까지 포함합니다.

### 2. parse와 policy는 다름

- `Url::parse(...)`는 문법 검사
- `validation.rs`는 운영 정책 검사

둘을 분리해서 생각해야 합니다.

### 3. "요청 보내기 전 차단"이 가장 중요함

보안 백엔드는 요청을 보내고 나서 후회하면 늦습니다.

그래서 이번 구조는 항상:

- 먼저 검증
- 그 다음 요청

순서를 강제합니다.

## 한 줄 결론

입력 URL 검증 + 차단 정책은 부가 기능이 아니라, `Security Scanner` 백엔드의 가장 첫 번째 핵심 기능입니다.
