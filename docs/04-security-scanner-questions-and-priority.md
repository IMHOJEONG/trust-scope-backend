# TrustScope Security Scanner 질문 정리

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 현재까지 나온 핵심 질문을 기록하고, 이후 설계/구현 판단 기준으로 재사용하기 위한 메모입니다.

정리 대상 질문:

1. `Nuclei`를 서비스로 올리면 보안 취약점이 생기지 않는가?
2. 이 프로젝트에서 가장 먼저 개발하면 좋은 부분은 무엇인가?

## 질문 1

### 질문

`Nuclei`를 서비스로 올리면, 보안 취약이 생기지 않는가?

### 짧은 답변

- **생길 수 있습니다.**
- 다만 `Nuclei` 자체가 "위험해서 못 쓴다"기보다는,
- **어떻게 감싸서 서비스화하느냐**에 따라 위험도가 크게 달라집니다.

### 왜 위험할 수 있는가

`Nuclei`를 백엔드 서비스로 노출하면, 사용자가 입력한 대상을 스캐너가 대신 때리게 됩니다.  
이 구조는 잘못 열어두면 아래 문제가 생깁니다.

#### 1. SSRF/내부망 스캔 악용

- 사용자가 외부 URL 대신 내부 주소를 넣을 수 있습니다.
- 예:
  - `http://127.0.0.1`
  - `http://10.x.x.x`
  - `http://169.254.169.254`
- 그러면 스캐너가 내부 자산을 대신 조회하는 SSRF 프록시처럼 악용될 수 있습니다.

이 부분은 **보안 원칙 기반 추론**입니다.  
즉, 어떤 HTTP 스캐너든 "사용자 입력 URL을 대신 요청"하면 공통적으로 생기는 위험입니다.

#### 2. 과도한 스캔 권한 노출

Nuclei 공식 문서 기준으로:

- 기본 템플릿이 자동 다운로드/업데이트될 수 있고
- `-code`, `-headless`, `-fuzz` 같은 추가 실행 모드가 존재합니다

이 말은 곧:

- 어떤 템플릿을 실행하느냐
- 어느 기능 플래그를 열어두느냐

에 따라 서비스의 공격면이 커질 수 있다는 뜻입니다.

공식 문서 근거:

- 기본 커뮤니티 템플릿 자동 다운로드/업데이트 가능, 필요 시 비활성화 가능
- `Code Templates`는 `-code` 필요
- `Headless Templates`는 `-headless` 필요
- `Fuzzing Templates`는 `-fuzz` 필요

출처:
- ProjectDiscovery Running Nuclei 문서, 2026-07-12 확인: https://docs.projectdiscovery.io/opensource/nuclei/running

#### 3. 리소스 고갈 위험

Nuclei 공식 문서도 `Nuclei`가 높은 동시성을 가지며 네트워크 I/O와 메모리 사용량이 강하게 연결된다고 설명합니다.

문서상 제어 포인트:

- `-c` / `-concurrency`
- `-bs` / `-bulk-size`
- `-rl` / `-rate-limit`
- `-timeout`
- `-retries`
- `-response-size-read`

즉, 서비스화를 잘못하면:

- 너무 많은 병렬 요청
- 과도한 메모리 사용
- 느린 타깃에 대한 장시간 대기

가 발생할 수 있습니다.

출처:
- ProjectDiscovery Mass Scanning 문서, 2026-07-12 확인: https://docs.projectdiscovery.io/opensource/nuclei/mass-scanning-cli

### 그러면 Nuclei를 쓰면 안 되는가?

아닙니다.  
결론은 **"직접 public scanner endpoint처럼 열면 위험하지만, 통제된 worker로 쓰면 충분히 현실적인 선택"** 입니다.

### 안전하게 쓰려면 어떻게 해야 하는가

#### 추천 원칙 1. Nuclei를 직접 public API로 노출하지 않기

좋은 방식:

- 프론트
- 앱 서버
- job 생성
- 내부 worker가 Nuclei 실행

이렇게 한 단계를 감싸는 구조

피해야 할 방식:

- 사용자가 URL 넣으면 곧바로 `nuclei` 커맨드가 실행되는 공개 API

#### 추천 원칙 2. 타깃 검증 정책을 먼저 만들기

최소한 아래는 기본 차단 후보입니다.

- `localhost`
- `127.0.0.0/8`
- `10.0.0.0/8`
- `172.16.0.0/12`
- `192.168.0.0/16`
- `169.254.169.254`
- 사내 전용 도메인

즉, **허용 대상 중심 allowlist**로 가는 편이 더 안전합니다.

#### 추천 원칙 3. 초기에는 위험한 기능을 열지 않기

MVP 단계에서는 아래를 기본값으로 추천합니다.

- `-code` 사용 안 함
- `-headless` 사용 안 함
- `-fuzz` 사용 안 함
- 커스텀 템플릿 자동 다운로드 사용 안 함
- 공개 템플릿 자동 다운로드도 필요 시 비활성화 검토

이 부분은 ProjectDiscovery 문서에서 제공하는 플래그/다운로드 옵션을 근거로 한 운영 권장안입니다.

#### 추천 원칙 4. 리소스 제한을 매우 보수적으로 시작하기

초기 기본값 예시:

- low concurrency
- 낮은 rate limit
- 짧은 timeout
- 제한된 response size
- 단일 target 중심 job

이유:

- 먼저 안전한 운영 범위를 이해해야 하기 때문입니다.
- 성능은 나중에 올려도 되지만, 공개 스캐너의 과부하는 한 번 잘못 열면 바로 문제로 이어집니다.

#### 추천 원칙 5. 결과는 raw 그대로 말고 정규화해서 저장하기

좋은 구조:

- Nuclei raw output
- 내부 정규화
- TrustScope용 `findings / metrics / audit entries`

이렇게 해야:

- 프론트가 도구 종속적이지 않고
- 나중에 Nuclei를 빼거나 ZAP를 추가해도 UI가 덜 흔들립니다

### 현재 프로젝트 기준 최종 판단

현재 TrustScope의 `Security Scanner` 화면은:

- CORS
- Security Headers
- TLS/SSL

같은 **정책 분석형 UI**가 중심입니다.

그래서 초기 단계의 1순위는:

- **자체 Rust scanner core**

이고,

`Nuclei`는 그 다음 단계의 adapter로 붙이는 편이 더 좋습니다.

즉:

- 지금 바로 `Nuclei-first`는 아님
- 나중에 확장 스캐너로는 유효

## 질문 2

### 질문

이 프로젝트의 기능 중 가장 먼저 개발하면 좋을 부분은? 하나씩 진행해야 할 거 같아

### 짧은 답변

가장 먼저 개발할 것은:

- **"실제 URL 하나를 받아서 안전하게 검사하고, 현재 프론트 화면 shape로 결과를 반환하는 최소 스캔 API"**

입니다.

### 왜 이게 1순위인가

현재 이미 있는 것:

- 화면 UI
- 데이터 타입
- fixture
- mapper 방향
- Rust 백엔드 스캐폴드

현재 아직 없는 것:

- 실제 scan request
- 안전한 입력 검증
- 실제 헤더 분석 결과
- 프론트와 백엔드 연결

즉 지금 가장 가치가 큰 것은:

- "기능 하나가 진짜로 end-to-end로 도는 첫 흐름"

입니다.

### 가장 먼저 만들 기능

#### 1단계. 입력 URL 검증 + 차단 정책

구현 목표:

- `http`, `https`만 허용
- private IP / localhost 차단
- metadata endpoint 차단
- 비정상 redirect 정책 정의

이걸 먼저 하는 이유:

- 스캐너 기능은 보안 도구이면서 동시에 공격 표면이기 때문입니다.
- 가장 먼저 "무엇을 스캔하면 안 되는가"를 정해야 합니다.

#### 2단계. 동기형 `POST /api/v1/scans`

구현 목표:

- URL 하나 입력
- 서버가 요청 수행
- 헤더 분석
- 결과 JSON 반환

이걸 먼저 하는 이유:

- 프론트와 가장 빨리 연결됩니다.
- 가장 작은 기능 단위입니다.
- 실패 지점도 명확합니다.

#### 3단계. 헤더 규칙 엔진

초기 규칙 추천:

- `Access-Control-Allow-Origin`
- `Access-Control-Allow-Credentials`
- `Content-Security-Policy`
- `Strict-Transport-Security`
- `X-Frame-Options`
- `X-Content-Type-Options`
- `Referrer-Policy`

이걸 먼저 하는 이유:

- 지금 디자인 화면과 가장 잘 맞습니다.
- 구현 난이도 대비 데모 가치가 높습니다.

#### 4단계. 프론트 화면 연결

구현 목표:

- fixture 대신 실제 응답 사용
- loading / error / empty 상태 추가
- 탭/요약/로그 영역에 실제 결과 표시

이걸 먼저 하는 이유:

- 사용자 입장에서 “가짜 화면”이 “작동하는 제품”으로 바뀌는 순간이기 때문입니다.

### 처음부터 하면 안 좋은 것

아래는 초반 1순위로는 추천하지 않습니다.

#### 1. PDF export 먼저 만들기

이유:

- 핵심 스캔 흐름이 아직 없습니다.
- 결과 데이터가 먼저 안정화되어야 합니다.

#### 2. scan history 먼저 만들기

이유:

- 저장할 scan shape가 아직 고정되지 않았습니다.

#### 3. Nuclei / ZAP 연동부터 먼저 하기

이유:

- 운영 복잡도가 갑자기 커집니다.
- 지금은 자체 기본 스캐너만으로도 충분히 제품 가치 검증이 가능합니다.

#### 4. 비동기 job queue부터 도입하기

이유:

- 초기 범위는 단일 URL, 짧은 스캔입니다.
- 동기형으로 먼저 end-to-end를 확인하는 편이 훨씬 빠릅니다.

### 추천 개발 순서

현재 기준 가장 추천하는 순서는 아래입니다.

1. Rust backend에서 URL 검증 정책 추가
2. `POST /api/v1/scans`를 실제 사용 가능한 수준으로 보강
3. 기본 CORS / Security Headers 분석 규칙 확장
4. TrustScope 프론트와 연결
5. loading / error / empty 상태 추가
6. scan history 또는 job 모델 검토
7. 그 다음에 Nuclei adapter 검토

### 한 줄 결론

가장 먼저 만들 기능은:

- **"안전한 단일 URL 스캔 + 현재 화면 shape 반환"**

입니다.

이게 완성되면 그 다음 단계들이 전부 쉬워집니다.

## 참고 자료

아래 내용은 2026-07-12 기준 공식 문서를 참고했고, 일부 서비스 운영 판단은 그 위에 추가한 아키텍처 추론입니다.

- ProjectDiscovery Nuclei Running: https://docs.projectdiscovery.io/opensource/nuclei/running
- ProjectDiscovery Nuclei Mass Scanning: https://docs.projectdiscovery.io/opensource/nuclei/mass-scanning-cli

