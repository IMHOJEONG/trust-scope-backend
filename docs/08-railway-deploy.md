# TrustScope Backend Railway 배포 가이드

기준일:
- `2026-07-12`

## 목적

이 문서는 `trust-scope-backend`를 Railway에 바로 올려서 테스트할 수 있도록 배포 준비 사항을 정리합니다.

현재 기준 권장 배포 방식:

- `internal` backend로 먼저 배포
- `Bearer token + origin allowlist` 정책을 켠 상태로 배포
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

## 파일 설명

### `Dockerfile`

역할:

- Rust 바이너리를 multi-stage build로 생성
- runtime 이미지는 가볍게 유지
- Railway가 바로 빌드 가능하게 함

### `.dockerignore`

역할:

- Docker build context를 줄임

### `railway.toml`

역할:

- Railway가 Dockerfile 기반으로 빌드하도록 힌트 제공
- healthcheck path 설정
- restart policy 기본값 정의

## 배포 전에 꼭 넣을 접근 정책

현재 이 백엔드는 공개 인터넷에 노출될 수 있으므로, 최소한 아래 3가지는 같이 켜는 것을 권장합니다.

### 1. Bearer token 인증

권장값:

```env
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
```

정책:

- `/health`는 공개
- `/api/v1/scans`는 `Authorization: Bearer <token>` 필수

### 2. CORS allowlist

권장값:

```env
ALLOWED_ORIGINS=https://your-frontend-domain.com
```

여러 개 예시:

```env
ALLOWED_ORIGINS=https://your-frontend-domain.com,https://staging.example.com
```

### 3. scanner backend 제한

권장값:

```env
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
```

## 중요 코드 변경

### `src/config.rs`

현재 아래 정책을 env로 읽습니다.

- `PORT`
- `API_AUTH_ENABLED`
- `SCANNER_API_TOKEN`
- `ALLOWED_ORIGINS`

### `src/security/auth.rs`

역할:

- Bearer token 검사
- 잘못된 토큰이면 `401`

### `src/app.rs`

역할:

- public router와 protected router 분리
- protected router에 auth middleware 적용
- CORS allowlist 구성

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
```

굳이 넣지 않아도 되는 값:

- `APP_PORT`
  이유: Railway가 `PORT`를 주면 그 값을 우선 사용함

## Railway 배포 순서

### 1. 레포 푸시

`trust-scope-backend`를 GitHub 등에 올립니다.

### 2. Railway에서 새 프로젝트 생성

- `New Project`
- GitHub repo 연결
- `trust-scope-backend` 선택

### 3. 환경변수 설정

아래를 먼저 넣습니다.

```env
APP_HOST=0.0.0.0
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
REQUEST_TIMEOUT_SECS=10
SCANNER_USER_AGENT=TrustScopeScanner/0.1
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
ALLOWED_ORIGINS=https://your-frontend-domain.com
```

### 4. 배포 확인

배포가 끝나면:

- `/health`
- `/api/v1/scans`

를 확인합니다.

## 배포 후 검증 방법

### Health check

```bash
curl https://YOUR-RAILWAY-DOMAIN/health
```

기대 결과:

```json
{
  "service": "trust-scope-scanner",
  "status": "ok"
}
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

### 차단 정책 확인

```bash
curl -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer YOUR_TOKEN' \
  -d '{"url":"http://localhost:3000"}'
```

기대 결과:

- `400 Bad Request`
- blocked hostname 또는 blocked address 관련 에러

## 테스트와 검증

이번 접근 정책 추가와 함께 검증한 것:

- `PORT` 우선 사용 로직 테스트
- access policy validation 테스트
- bearer token parsing/validation 테스트
- CORS origin validation 테스트
- 기존 scanner 및 validation 테스트

즉 접근 제어는 문서만이 아니라 코드와 테스트까지 같이 반영된 상태입니다.

## 한 줄 결론

Railway 첫 배포는 `internal` backend로 먼저 올리고, `Bearer token + CORS allowlist`를 켠 상태에서 `/health`와 `/api/v1/scans`를 검증하는 것이 가장 좋은 순서입니다.
