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

## 현재 정책 요약

### 공개 엔드포인트

- `GET /health`

이유:

- 플랫폼 health check 용도
- 배포 상태 확인 용도

### 보호 엔드포인트

- `POST /api/v1/scans`

요구사항:

- `Authorization: Bearer <token>`

토큰이 없거나 틀리면:

- `401 Unauthorized`

## 왜 이 정책이 필요한가

이 백엔드는 단순 API가 아니라 외부 URL로 요청을 보내는 scanner 입니다.

즉 공개 배포 시 위험은 다음과 같습니다.

- 무단 사용
- 비용 유발
- 악성 스캔 시도
- 내부 보호 정책 우회 시도

입력 URL 검증만으로는 충분하지 않습니다.

왜냐하면:

- validation은 "어디를 스캔하면 안 되는가"
- auth는 "누가 이 기능을 써도 되는가"

를 담당하기 때문입니다.

즉 두 정책은 역할이 다릅니다.

## 환경변수

### `API_AUTH_ENABLED`

가능 값:

- `true`
- `false`

역할:

- 인증 정책 on/off

### `SCANNER_API_TOKEN`

역할:

- Bearer token 값

예:

```env
SCANNER_API_TOKEN=replace-with-a-long-random-token
```

### `ALLOWED_ORIGINS`

역할:

- 브라우저 기반 접근 허용 origin 목록

예:

```env
ALLOWED_ORIGINS=https://app.example.com
```

여러 개:

```env
ALLOWED_ORIGINS=https://app.example.com,https://staging.example.com
```

## 현재 코드 구조

관련 파일:

- `src/config.rs`
- `src/security/auth.rs`
- `src/app.rs`
- `src/api/mod.rs`

### `src/config.rs`

역할:

- `AccessPolicy` 정의
- auth enabled / token / allowed origins env 파싱
- 필수 값 검증

### `src/security/auth.rs`

역할:

- `Authorization` 헤더 검사
- Bearer token parse
- 토큰 일치 여부 확인

### `src/api/mod.rs`

역할:

- public router와 protected router 분리

### `src/app.rs`

역할:

- protected router에 auth middleware 적용
- CORS layer 구성

## 요청 흐름

1. `/health` 요청
2. 바로 응답

또는

1. `/api/v1/scans` 요청
2. auth middleware 진입
3. `Authorization` 검사
4. 통과 시 handler 실행
5. 그 다음 scanner validation 실행
6. 실제 스캔 수행

즉 순서는 다음과 같습니다.

- 먼저 사용자 접근 권한 확인
- 그 다음 스캔 대상 안전성 확인
- 그 다음 실제 요청 수행

## 왜 CORS도 같이 필요한가

Bearer token만 있어도 browser 환경에서는 origin 통제가 중요합니다.

이유:

- 프론트 앱 외의 다른 origin에서 호출 시도 가능
- 브라우저 기반 오용 방지 필요

주의:

- CORS는 브라우저 제어 정책
- 서버 인증을 대체하지는 못함

즉:

- auth는 필수
- CORS는 추가 방어선

## 추천 운영 기본값

배포용 추천:

```env
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
ALLOWED_ORIGINS=https://your-frontend-domain.com
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
```

로컬 개발 기본값:

```env
API_AUTH_ENABLED=false
ALLOWED_ORIGINS=
```

## 테스트로 검증한 범위

이번 정책 추가와 함께 아래 테스트를 넣었습니다.

- auth disabled 통과 테스트
- Authorization 헤더 누락 테스트
- 잘못된 bearer token 테스트
- 올바른 bearer token 테스트
- access policy required token 테스트
- invalid origin value 테스트

즉 정책 추가와 함께 테스트도 같이 들어간 상태입니다.

## 아직 안 넣은 것

현재는 최소 보안 정책만 구현했습니다.

아직 안 한 것:

- rate limiting
- request body size 제한
- IP allowlist
- token rotation helper
- per-user identity
- audit logging for auth failures

## 다음 단계 추천

1. rate limit 추가
2. 요청 body size 제한
3. 토큰 rotation 전략 문서화
4. frontend에서 secure env로 token 전달 전략 결정

## 한 줄 결론

공개 배포 전에는 입력 URL 검증만으로 충분하지 않고, `/api/v1/scans`에 대한 Bearer token 인증과 CORS allowlist를 같이 켜는 것이 최소 기준입니다.
