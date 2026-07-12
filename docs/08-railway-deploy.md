# TrustScope Backend Railway 배포 가이드

기준일:
- `2026-07-12`

## 목적

이 문서는 `trust-scope-backend`를 Railway에 바로 올려서 테스트할 수 있도록 배포 준비 사항을 정리합니다.

현재 기준 권장 배포 방식:

- `internal` backend로 먼저 배포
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

구성 이유:

- builder stage: `cargo build --release`
- runtime stage: `debian:bookworm-slim`
- `ca-certificates` 설치로 HTTPS 요청 보장
- `PORT` 환경변수와 함께 실행 가능

### `.dockerignore`

역할:

- Docker build context를 줄임

제외 대상:

- `.git`
- `.vscode`
- `target`
- `.env*`

이유:

- 빌드 속도 개선
- 불필요한 파일 업로드 방지

### `railway.toml`

역할:

- Railway가 Dockerfile 기반으로 빌드하도록 힌트 제공
- healthcheck path 설정
- restart policy 기본값 정의

## 중요 코드 변경

### `src/config.rs`

이번에 `PORT` 환경변수를 읽도록 수정했습니다.

이유:

- Railway는 배포 시 플랫폼이 지정한 포트를 환경변수로 내려주는 경우가 많습니다.
- 따라서:
  - `PORT`가 있으면 그 값을 우선 사용
  - 없으면 `APP_PORT`
  - 둘 다 없으면 기본값 `4001`

즉 Railway 배포에 맞게 서버가 자동으로 포트를 맞춰서 뜹니다.

## Railway에 올릴 때 넣을 환경변수

최소 권장값:

```env
APP_HOST=0.0.0.0
SCANNER_BACKEND=internal
NUCLEI_ENABLED=false
REQUEST_TIMEOUT_SECS=10
SCANNER_USER_AGENT=TrustScopeScanner/0.1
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

### 정상 스캔 요청

```bash
curl -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com"}'
```

### 차단 정책 확인

```bash
curl -X POST https://YOUR-RAILWAY-DOMAIN/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"http://localhost:3000"}'
```

기대 결과:

- `400 Bad Request`
- blocked hostname 또는 blocked address 관련 에러

## 왜 지금 바로 배포 테스트 가치가 큰가

현재 확인하고 싶은 것은 Nuclei보다 먼저 아래입니다.

- 서버가 Railway에서 정상 부팅되는가
- `/health`가 응답하는가
- `POST /api/v1/scans`가 실제로 동작하는가
- validation 정책이 배포 환경에서도 잘 막는가
- 외부 HTTPS 대상에 기본 scanner가 문제없이 요청하는가

즉, 지금은 **phase-1 backend runtime 검증**이 목표입니다.

## Nuclei는 Railway에서 어떻게 볼까?

현재 구조에서는:

- 로컬에서는 Docker 기반 실험 가능
- Railway에서는 우선 `internal` backend로 시작

나중에 Nuclei를 Railway에서도 쓰고 싶다면 보통 아래 중 하나를 검토합니다.

1. Nuclei binary를 같은 컨테이너 이미지에 포함
2. 별도 worker service 분리
3. job queue 기반 scanner service 분리

즉 지금 당장은 **배포 우선**, Nuclei는 **운영 구조 정리 후**가 더 좋습니다.

## 테스트와 검증

이번 Railway 배포 준비와 함께 검증한 것:

- `config.rs`의 `PORT` 우선 사용 로직 테스트 추가
- `cargo check` 통과
- `cargo test` 통과

즉 배포 준비는 문서만이 아니라 코드와 테스트까지 같이 반영된 상태입니다.

## 한 줄 결론

Railway 첫 배포는 `internal` backend로 먼저 올리고, URL validation + 기본 scanner API가 실제로 동작하는지 확인하는 것이 가장 좋은 순서입니다.
