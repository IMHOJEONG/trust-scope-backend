# TrustScope Backend 접근 제어 정책

기준일:
- `2026-07-12`

## 목적

이 문서는 `trust-scope-backend`를 공개 배포할 때 필요한 최소 접근 제어 정책을 설명합니다.

현재 구현한 범위:

- public health endpoint
- protected scan endpoint
- Bearer token 인증
- browser origin allowlist
- per-client rate limiting

## 현재 정책 요약

### 공개 엔드포인트

- `GET /health`

### 보호 엔드포인트

- `POST /api/v1/scans`

요구사항:

- `Authorization: Bearer <token>`
- 요청 수 제한 준수

## 왜 이 정책이 필요한가

이 백엔드는 단순 API가 아니라 외부 URL로 요청을 보내는 scanner 입니다.

즉 공개 배포 시 위험은 다음과 같습니다.

- 무단 사용
- 비용 유발
- 악성 스캔 시도
- 내부 보호 정책 우회 시도
- 짧은 시간 내 과도한 연속 호출

입력 URL 검증만으로는 충분하지 않습니다.

왜냐하면:

- validation은 "어디를 스캔하면 안 되는가"
- auth는 "누가 이 기능을 써도 되는가"
- rate limiting은 "얼마나 자주 써도 되는가"

를 담당하기 때문입니다.

## 환경변수

### `API_AUTH_ENABLED`

- 인증 on/off

### `SCANNER_API_TOKEN`

- Bearer token 값

### `ALLOWED_ORIGINS`

- 브라우저 origin allowlist

### `RATE_LIMIT_ENABLED`

- rate limiting on/off

### `RATE_LIMIT_REQUESTS`

- 한 window 안에서 허용할 최대 요청 수

### `RATE_LIMIT_WINDOW_SECS`

- 윈도우 길이(초)

### `RATE_LIMIT_TRUST_PROXY_HEADERS`

- `x-forwarded-for`, `x-real-ip`를 클라이언트 식별에 쓸지 여부

## 현재 코드 구조

관련 파일:

- `src/config.rs`
- `src/security/auth.rs`
- `src/security/rate_limit.rs`
- `src/security/access.rs`
- `src/app.rs`
- `src/api/mod.rs`

## 요청 흐름

1. `/health` 요청
2. 바로 응답

또는

1. `/api/v1/scans` 요청
2. rate limit 확인
3. `Authorization` 검사
4. 통과 시 handler 실행
5. 그 다음 scanner validation 실행
6. 실제 스캔 수행

즉 순서는 다음과 같습니다.

- 먼저 너무 많은 요청인지 확인
- 그 다음 사용자 접근 권한 확인
- 그 다음 스캔 대상 안전성 확인
- 그 다음 실제 요청 수행

## 추천 운영 기본값

배포용 추천:

```env
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
ALLOWED_ORIGINS=https://your-frontend-domain.com
RATE_LIMIT_ENABLED=true
RATE_LIMIT_REQUESTS=10
RATE_LIMIT_WINDOW_SECS=60
RATE_LIMIT_TRUST_PROXY_HEADERS=true
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
```

## 테스트로 검증한 범위

이번 정책 추가와 함께 아래 테스트를 넣었습니다.

- auth disabled 통과 테스트
- Authorization 헤더 누락 테스트
- 잘못된 bearer token 테스트
- 올바른 bearer token 테스트
- access policy required token 테스트
- invalid origin value 테스트
- forwarded ip 식별 테스트
- rate limit counter/window 테스트

## 아직 안 넣은 것

- request body size 제한
- IP allowlist
- token rotation helper
- per-user identity
- audit logging for auth failures

## 한 줄 결론

공개 배포 전에는 입력 URL 검증만으로 충분하지 않고, `/api/v1/scans`에 대한 Bearer token 인증과 CORS allowlist, 그리고 rate limiting을 같이 켜는 것이 최소 기준입니다.
