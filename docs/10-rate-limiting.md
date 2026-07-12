# TrustScope Rate Limiting 가이드

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 `trust-scope-backend`에 추가한 rate limiting의 개념, 적절한 단위, 현재 기본값, 그리고 왜 그런 설정이 맞는지를 설명합니다.

## rate limiting이란 무엇인가

rate limiting은 일정 시간 동안 허용되는 요청 수를 제한하는 정책입니다.

쉽게 말하면:

- 한 사용자가
- 너무 빠르게
- 너무 많이
- scanner API를 두드리지 못하게 막는 장치

입니다.

이 backend에서는 특히 중요합니다.

왜냐하면 scan 요청은:

- 외부 네트워크 요청을 발생시키고
- 상대적으로 비용이 크고
- 악용 시 서비스 리소스를 많이 잡아먹기 때문입니다.

## 현재 적용 위치

대상 엔드포인트:

- `POST /api/v1/scans`

비대상 엔드포인트:

- `GET /health`

이유:

- `health`는 플랫폼 체크용으로 가볍고 공개여도 되는 경우가 많음
- 실제 비용이 드는 scan 요청만 제한하는 것이 더 실용적임

## 현재 기본 개념

현재 정책은 다음 개념으로 동작합니다.

- **클라이언트별**
- **고정 시간 윈도우**
- **요청 횟수 제한**

즉 예를 들어:

- 60초 동안
- 같은 클라이언트는
- 최대 10번까지 scan 가능

그 이후는:

- `429 Too Many Requests`

## 왜 이 단위를 썼는가

## 1. 왜 "클라이언트별" 인가

전체 서비스 단위 제한만 두면, 한 사용자가 다른 사용자의 quota를 다 써버릴 수 있습니다.

그래서 현재는 기본적으로 클라이언트 식별 단위로 제한합니다.

현재 식별 우선순위:

1. `x-forwarded-for`
2. `x-real-ip`
3. 없으면 `anonymous`

즉 프록시/플랫폼 환경에서는 보통 forwarded IP를 기준으로 제한합니다.

## 2. 왜 "분 단위" 인가

scanner API는 일반 CRUD API보다 요청 1건의 비용이 큽니다.

그래서 초당 100req 같은 고빈도 기준보다,

- `몇 초/몇 분 동안`
- `scan을 몇 번 허용할 것인가`

가 더 자연스럽습니다.

특히 현재 API는:

- 짧은 버튼 클릭성 API가 아니라
- 실제 스캔 작업 요청 API이기 때문에

`분 단위`가 운영 감각에 더 잘 맞습니다.

## 3. 왜 기본값을 `10 requests / 60 seconds`로 잡았는가

이 값은 다음 균형을 노린 보수적 기본값입니다.

- 개발/테스트 중 너무 답답하지 않음
- 한 사용자가 짧은 시간에 scan 폭주시키긴 어려움
- 프론트 연동 테스트에도 무리 없음
- 초기 공개 테스트 단계에서 과도한 부하를 줄여줌

즉 지금은 "공격 방어"와 "개발 편의"의 중간값으로 본 것입니다.

## 적합한 단위는 무엇이 좋은가

현재 프로젝트에는 아래 단위를 추천합니다.

### 초기 배포 추천

- `10 requests / 60 seconds / client`

이게 적합한 경우:

- 내부 scanner 중심
- 소수 사용자 테스트
- 공개 링크를 제한적으로 공유

### 조금 더 보수적으로

- `5 requests / 60 seconds / client`

이게 적합한 경우:

- 외부에 테스트 링크를 공유함
- misuse 가능성을 더 줄이고 싶음

### 조금 더 느슨하게

- `20 requests / 60 seconds / client`

이게 적합한 경우:

- 프론트 연동 개발이 활발함
- 같은 팀이 반복 테스트 많이 함

## 지금 구현한 방식

관련 파일:

- `src/security/rate_limit.rs`
- `src/security/access.rs`
- `src/config.rs`

구조:

- in-memory `HashMap`
- 클라이언트 키별 window 저장
- window 안에서는 count 증가
- window가 지나면 count reset

즉 지금은:

- 간단한 in-memory fixed window limiter

입니다.

## 왜 이 방식으로 시작했는가

이유는 4가지입니다.

1. 초보자도 읽기 쉽다
2. 외부 인프라가 필요 없다
3. 테스트하기 쉽다
4. 현재 단일 backend 인스턴스 실험에 충분하다

## 한계는 무엇인가

현재 방식은 단일 프로세스 메모리 기반이기 때문에:

- 인스턴스를 여러 개 띄우면 공유되지 않음
- 재시작 시 카운터가 초기화됨
- 글로벌 quota가 아님

즉 운영 확장 단계에서는 보통 아래를 검토합니다.

- Redis 기반 limiter
- API gateway limiter
- CDN/WAF 수준 limiter

하지만 지금 단계에서는 이 단순 구현이 가장 학습 친화적이고 충분합니다.

## 환경변수 설명

```env
RATE_LIMIT_ENABLED=true
RATE_LIMIT_REQUESTS=10
RATE_LIMIT_WINDOW_SECS=60
RATE_LIMIT_TRUST_PROXY_HEADERS=true
```

### `RATE_LIMIT_ENABLED`

- limiter on/off

### `RATE_LIMIT_REQUESTS`

- window 안에서 허용할 최대 요청 수

### `RATE_LIMIT_WINDOW_SECS`

- window 길이(초)

### `RATE_LIMIT_TRUST_PROXY_HEADERS`

- 프록시 헤더를 클라이언트 식별에 사용할지 여부

Railway 같은 플랫폼 뒤에서는 보통 `true`가 더 자연스럽습니다.

## 테스트로 검증한 범위

이번 구현과 함께 아래를 테스트했습니다.

- forwarded ip 식별 테스트
- proxy header 미사용 시 anonymous fallback 테스트
- 같은 window 안에서 초과 요청 차단 테스트
- window 만료 후 카운터 reset 테스트

즉 limiter도 기능 추가와 함께 테스트가 같이 들어간 상태입니다.

## 검증 방법

서버 실행 후 같은 토큰으로 짧은 시간 안에 여러 번 호출합니다.

예:

```bash
for i in {1..12}; do
  curl -s -o /dev/null -w "%{http_code}\n" \
    -X POST http://127.0.0.1:4001/api/v1/scans \
    -H 'Content-Type: application/json' \
    -H 'Authorization: Bearer YOUR_TOKEN' \
    -d '{"url":"https://example.com"}'
done
```

기대 결과:

- 초반 호출은 `200`
- 제한을 넘으면 `429`

## 한 줄 결론

현재 `trust-scope-backend`의 rate limiting은 `scan 요청은 비싸다`는 전제에 맞춰, **클라이언트별 분 단위 제한**으로 보수적으로 시작하는 것이 가장 적절합니다.
