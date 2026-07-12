# TrustScope Backend Railway 배포 가이드

기준일:
- `2026-07-12`

## 목적

이 문서는 `trust-scope-backend`를 Railway에 바로 올려서 테스트할 수 있도록 배포 준비 사항을 정리합니다.

현재 기준 권장 배포 방식:

- `internal` backend로 먼저 배포
- `Bearer token + origin allowlist + rate limiting` 정책을 켠 상태로 배포
- `nuclei` backend는 나중에 별도 runtime 전략을 검토

## 왜 `internal` backend로 먼저 배포하는가

현재 `nuclei` adapter는 Docker 명령을 호출하는 구조입니다.

즉:

- 로컬 실험용 adapter로는 좋음
- 하지만 Railway에 올린 단일 애플리케이션 컨테이너 안에서 다시 Docker를 호출하는 방식은 기본적으로 바로 기대하기 어려움

그래서 Railway 첫 배포는 아래 기준이 가장 현실적입니다.

- `SCANNER_BACKEND=internal`
- `NUCLEI_ENABLED=false`

입력 URL 검증 + 차단 정책과 기본 header scanner 흐름은 이 설정만으로 충분히 테스트할 수 있습니다.

## 이번에 추가한 배포 파일

- `Dockerfile`
- `.dockerignore`
- `railway.toml`

## 배포 전에 꼭 넣을 접근 정책

현재 이 백엔드는 공개 인터넷에 노출될 수 있으므로, 최소한 아래 4가지는 같이 켜는 것을 권장합니다.

### 1. Bearer token 인증

권장값:

```env
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
```

### 2. CORS allowlist

권장값:

```env
ALLOWED_ORIGINS=https://your-frontend-domain.com
```

### 3. Rate limiting

권장값:

```env
RATE_LIMIT_ENABLED=true
RATE_LIMIT_REQUESTS=10
RATE_LIMIT_WINDOW_SECS=60
RATE_LIMIT_TRUST_PROXY_HEADERS=true
```

의미:

- 클라이언트 식별 단위로
- 60초 안에
- 최대 10회 scan 요청 허용

### 4. scanner backend 제한

권장값:

```env
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
```

## Railway에 올릴 때 넣을 환경변수

최소 권장값:

```env
APP_HOST=0.0.0.0
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
REQUEST_TIMEOUT_SECS=10
SCANNER_USER_AGENT=TrustScopeScanner/0.1
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
ALLOWED_ORIGINS=https://your-frontend-domain.com
RATE_LIMIT_ENABLED=true
RATE_LIMIT_REQUESTS=10
RATE_LIMIT_WINDOW_SECS=60
RATE_LIMIT_TRUST_PROXY_HEADERS=true
```

## 배포 후 검증 방법

### Health check

```bash
curl https://YOUR-RAILWAY-DOMAIN/health
```

### 토큰 없이 요청하면 차단되는지 확인

```bash
curl -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com"}'
```

기대 결과:

- `401 Unauthorized`

### 정상 스캔 요청

```bash
curl -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer YOUR_TOKEN' \
  -d '{"url":"https://example.com"}'
```

### rate limit 확인

아래를 짧은 시간 안에 여러 번 호출합니다.

```bash
for i in {1..12}; do
  curl -s -o /dev/null -w "%{http_code}\n" \
    -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
    -H 'Content-Type: application/json' \
    -H 'Authorization: Bearer YOUR_TOKEN' \
    -d '{"url":"https://example.com"}'
done
```

기대 결과:

- 초반 몇 개는 `200`
- 제한 초과 후 `429 Too Many Requests`

## 테스트와 검증

이번 접근 정책 추가와 함께 검증한 것:

- `PORT` 우선 사용 로직 테스트
- access policy validation 테스트
- bearer token parsing/validation 테스트
- rate limit window/counter 테스트
- CORS origin validation 테스트
- 기존 scanner 및 validation 테스트

## 한 줄 결론

Railway 첫 배포는 `internal` backend로 먼저 올리고, `Bearer token + CORS allowlist + rate limiting`을 켠 상태에서 `/health`와 `/api/v1/scans`를 검증하는 것이 가장 좋은 순서입니다.
