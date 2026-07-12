# TrustScope Security Scanner 백엔드 아키텍처 초안

기준일:
- `2026-07-04`

## 목적

현재 `Security Scanner` 화면은 UI와 fixture 중심으로 구현되어 있고, 실제 스캔을 수행하는 서버 API는 아직 없습니다.

이 문서는 앞으로 붙일 보안 스캐너 백엔드의 역할, 기술 선택, 권장 아키텍처를 정리한 초안입니다.

## 현재 상태 요약

- 프론트 화면은 존재함
- `types / fixtures / mappers` 구조는 준비됨
- 실제 스캔 API는 없음
- 현재 프로젝트 내 API는 인증, 예제 챗 기능 중심임

즉 지금 필요한 것은 아래 두 가지입니다.

1. 프론트가 호출할 `Security Scanner API`
2. 실제 대상 URL을 검사할 `스캐너 엔진`

## 이 화면이 실제로 필요로 하는 백엔드 기능

현재 화면 기준으로 보면, 백엔드는 아래 정보를 만들어야 합니다.

### 1. 대상 메타 정보

- 입력 URL
- host
- ip
- 응답 시간
- 최종 리다이렉트 위치

### 2. CORS 분석

- `Access-Control-Allow-Origin`
- `Access-Control-Allow-Credentials`
- `Access-Control-Allow-Methods`
- `Access-Control-Allow-Headers`
- wildcard 사용 여부
- origin/credentials 조합 위험도

### 3. Security Headers 분석

- `Content-Security-Policy`
- `Strict-Transport-Security`
- `X-Frame-Options`
- `X-Content-Type-Options`
- `Referrer-Policy`
- `Permissions-Policy`

### 4. TLS/SSL 분석

- TLS 버전
- 인증서 만료일
- issuer
- SAN 목록
- weak protocol / cipher 여부

### 5. 결과 정규화

- summary metrics
- findings 목록
- raw headers
- audit log entries

## 핵심 판단

## Rust가 좋은가?

결론부터 말하면:

- **MVP를 빨리 붙이는 것**만 보면 `현재 TanStack Start 서버 라우트 + TypeScript`도 가능
- **실제 운영형 스캐너 엔진**까지 보면 `Rust`가 꽤 좋은 선택

### Rust가 잘 맞는 이유

- 동시성 처리에 유리함
- 타임아웃, 연결 재사용, 워커 수 제한 같은 네트워크 제어에 강함
- 메모리 사용량을 비교적 예측하기 쉬움
- TLS/HTTP 레벨 제어에 적합함
- “많은 URL을 안전하게 병렬 검사”하는 성격과 잘 맞음

### Rust가 당장 과할 수 있는 경우

- 지금 당장은 스캔 대상이 적고
- 검사용 MVP가 먼저 필요하고
- 팀이 전부 TypeScript 중심이라면
- 처음에는 Node/TypeScript가 더 빠를 수 있음

## 추천 결론

이 프로젝트에는 아래 2단계 접근을 추천합니다.

### 1단계. MVP

- 기존 앱 안에 `POST /api/trust-scope/security-scan` 추가
- TanStack Start 서버 라우트에서 스캔 orchestration 수행
- 우선은 간단한 HTTP/TLS 헤더 분석부터 시작

### 2단계. 운영형 확장

- 스캐너 엔진을 별도 서비스로 분리
- 이때 언어는 **Rust 우선 추천**

즉:

- **UI와 붙는 첫 구현은 TypeScript로 시작 가능**
- **장기 엔진은 Rust 서비스로 분리하는 구조가 가장 균형이 좋음**

## 권장 아키텍처

## 추천안: Control Plane + Scan Worker 분리

```txt
TanStack Start App
  ├─ Product UI
  ├─ Auth
  ├─ Scan Request API
  └─ Scan Result Read API

Scanner Service
  ├─ HTTP/TLS Inspector
  ├─ Header/CORS Analyzer
  ├─ Optional External Tool Adapter
  └─ Result Normalizer

Optional Storage
  ├─ Scan jobs
  ├─ Raw responses
  └─ Normalized findings
```

### 역할 분리

#### TanStack Start 앱

- 사용자 입력 받기
- 스캔 요청 생성
- 스캔 상태 조회
- 결과 렌더링
- 인증/권한 처리

#### Scanner Service

- 실제 대상 URL로 요청 수행
- 헤더 분석
- TLS 분석
- 위험도 판정
- 결과 JSON 정규화

## 왜 이 구조가 좋은가

- 프론트 앱과 스캔 엔진의 책임이 명확히 분리됨
- 긴 스캔 작업이 UI 서버를 막지 않음
- 나중에 큐/재시도/병렬 제한을 붙이기 쉬움
- 엔진만 따로 성능 최적화 가능

## 동기 API vs 비동기 Job

## 추천

- **초기 MVP는 동기 API**
- **운영형은 비동기 Job**

### 초기 MVP

요청:

- `POST /api/trust-scope/security-scan`

응답:

- 바로 결과 반환

이 방식이 좋은 경우:

- 헤더/CORS/TLS 정도의 짧은 검사
- 단일 URL 검사
- 빠른 화면 연결

### 운영형

요청:

- `POST /api/trust-scope/security-scans`

응답:

- `jobId`

조회:

- `GET /api/trust-scope/security-scans/:jobId`

이 방식이 좋은 경우:

- 외부 도구 실행
- 오래 걸리는 active scan
- 재시도/취소/이력 저장 필요

## 백엔드 도구 후보

보안 스캐너 엔진은 크게 두 층으로 나눠서 보는 게 좋습니다.

### A. 직접 구현 레이어

현재 화면의 `CORS / Security Headers / TLS`는 사실상 “정규화된 HTTP/TLS 분석기”에 가깝습니다.

이 범위는 직접 구현하는 편이 오히려 좋습니다.

추천 구성:

- Rust
- `tokio`
- `reqwest`
- `rustls`

역할:

- HTTP 요청 수행
- 헤더 수집
- TLS 정보 수집
- 규칙 기반 판정

이 방식의 장점:

- 화면 요구사항에 맞는 JSON을 바로 만들 수 있음
- 외부 스캐너 결과를 억지로 변환할 필요가 적음
- 제어 가능성이 높음

### B. 외부 보안 도구 연동 레이어

더 깊은 스캔이 필요해지면 외부 도구를 붙입니다.

후보는 보통 아래 둘이 가장 현실적입니다.

#### 1. OWASP ZAP

잘 맞는 경우:

- 웹앱 DAST
- active/passive scan
- spider
- 리포트 생성

장점:

- 기능이 넓음
- API/자동화 생태계가 있음
- 웹 취약점 진단 흐름과 잘 맞음

주의:

- 무겁고 운영 복잡도가 있음
- active scan은 대상에 실제 공격성 트래픽을 보냄
- 현재 Security Scanner 화면의 “빠른 정책 검사”보다 범위가 더 큼

#### 2. Nuclei

잘 맞는 경우:

- 빠른 템플릿 기반 스캔
- 여러 타깃 병렬 검사
- severity/tag 중심 결과 분류

장점:

- 빠름
- 템플릿 기반이라 운영이 단순한 편
- HTTP/SSL/WebSocket 등 범위를 넓히기 좋음

주의:

- 현재 UI가 요구하는 “정교한 헤더 설명형 결과”는 별도 정규화가 필요
- 템플릿 품질과 운영 정책 관리가 중요

## 최종 추천

TrustScope의 현재 화면 구조에는 아래 조합이 가장 적합합니다.

### 추천 1순위

- **Scanner Core: Rust 자체 구현**
- **범위: CORS + Security Headers + TLS/Certificate**
- **외부 도구: 당장은 없음**

이유:

- 지금 UI가 보여주는 결과는 취약점 DB 스캔보다 “정책 분석형 대시보드”에 더 가깝기 때문
- 응답 shape를 우리가 완전히 통제할 수 있음
- 구현 복잡도 대비 결과 품질이 좋음

### 추천 2순위

- **Rust Core + Nuclei Adapter**

이유:

- 나중에 템플릿 기반 탐지 범위를 늘리기 좋음
- severity와 finding을 확장하기 좋음

### 추천 3순위

- **별도 ZAP Worker**

이유:

- 브라우저 상호작용, spider, active scan이 필요한 경우엔 강력함
- 다만 MVP 기준으로는 다소 무거움

## 추천하지 않는 시작점

- 처음부터 ZAP 중심의 대형 아키텍처로 시작
- 프론트 서버에서 모든 스캔을 직접 오래 수행
- UI shape 없이 외부 도구 raw 결과를 그대로 렌더링

## MVP 구현 순서 제안

### Phase 1

- TanStack Start 내부 API 추가
- URL 입력 -> 스캔 실행 -> 결과 표시 연결
- fixture 대신 서버 응답 사용

### Phase 2

- 헤더 규칙 엔진 정교화
- TLS 인증서/버전/만료일 추가
- empty / loading / error / timeout 상태 반영

### Phase 3

- 스캔 이력 저장
- job 기반 비동기 처리
- PDF report 생성

### Phase 4

- Rust 별도 서비스 분리
- 필요 시 Nuclei 또는 ZAP adapter 추가

## 초안 API 계약

### 요청

```json
{
  "url": "https://api.production-scope.io"
}
```

### 응답

```json
{
  "address": "https://api.production-scope.io",
  "target": {
    "host": "api.production-scope.io",
    "ip": "192.168.1.104"
  },
  "tabs": ["CORS Scan", "Security Headers", "TLS/SSL"],
  "activeTab": "CORS Scan",
  "metrics": [],
  "findings": [],
  "rawHeaders": [],
  "auditEntries": []
}
```

이 응답은 현재 프론트의 `mapSecurityScannerApiResponse(...)`와 자연스럽게 연결되도록 유지하는 것이 좋습니다.

## 실제 구현 권장안

현재 이 저장소에서는 아래 순서를 추천합니다.

1. `src/routes/api/trust-scope/security-scan.ts` 추가
2. 우선 TypeScript로 동기형 MVP 구현
3. 프론트 입력창을 실제 form으로 전환
4. mapper 연결
5. 이후 Rust 서비스로 분리 여부 결정

## 참고 자료

2026-07-04 기준 확인한 공식 문서:

- OWASP ZAP Active Scan: https://www.zaproxy.org/docs/desktop/start/features/ascan/
- OWASP ZAP Passive Scan: https://www.zaproxy.org/docs/desktop/start/features/pscan/
- Nuclei Overview: https://docs.projectdiscovery.io/opensource/nuclei/overview
- Nuclei Running: https://docs.projectdiscovery.io/opensource/nuclei/running
- reqwest: https://docs.rs/reqwest/latest/reqwest/
- tokio: https://docs.rs/tokio/latest/tokio/
- rustls: https://docs.rs/rustls/latest/rustls/

