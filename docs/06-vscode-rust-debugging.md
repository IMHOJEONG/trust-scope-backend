# VSCode Rust 테스트 실행 및 디버깅 가이드

기준일:
- `2026-07-12`

## 문서 목적

이 문서는 `trust-scope-backend`에서 Rust 테스트를 VSCode의 `Run and Debug`로 실행하고, 브레이크포인트 기반으로 디버깅하는 방법을 정리합니다.

이번에 추가한 파일:

- `.vscode/extensions.json`
- `.vscode/launch.json`
- `.vscode/tasks.json`

## 왜 이 설정을 넣었는가

Rust 초보자 입장에서는 아래가 가장 자주 막힙니다.

- 테스트는 어떻게 실행하는가
- 특정 테스트 하나만 어떻게 디버깅하는가
- 서버를 브레이크포인트 걸고 어떻게 띄우는가
- `cargo fmt`, `cargo check`, `cargo test`를 매번 타이핑해야 하는가

그래서 VSCode 안에서 다음을 바로 할 수 있게 구성했습니다.

- 전체 테스트 디버깅
- 특정 테스트 디버깅
- validation 테스트 묶음 디버깅
- scanner server 디버그 실행
- `fmt / check / test / run` 단축 실행

## 1. extensions.json 설명

파일:

- `.vscode/extensions.json`

내용:

- `rust-lang.rust-analyzer`
- `vadimcn.vscode-lldb`

### 왜 필요한가

#### `rust-analyzer`

역할:

- Rust 코드 분석
- 타입/오류 표시
- 테스트 함수 인식
- 코드 렌즈에서 `Run Test`, `Debug` 버튼 제공

즉, Rust 개발의 기본 확장입니다.

#### `CodeLLDB`

역할:

- 실제 디버거
- 브레이크포인트 실행
- 변수 값 보기
- Step Over / Step Into / Continue 제공

즉, `launch.json`의 `type: "lldb"`를 실제로 동작시키는 확장입니다.

## 2. launch.json 설명

파일:

- `.vscode/launch.json`

이 파일은 `Run and Debug` 패널에서 고를 수 있는 디버그 시나리오를 정의합니다.

### 설정 1. `Rust: Run scanner server`

역할:

- 백엔드 서버 자체를 디버그 모드로 실행

언제 쓰는가:

- API handler에 브레이크포인트 걸고 싶을 때
- `POST /api/v1/scans` 요청 흐름을 보고 싶을 때
- validation -> service -> rules 흐름을 실제 요청으로 추적하고 싶을 때

내부적으로 하는 일:

- `cargo run --manifest-path ${workspaceFolder}/Cargo.toml`

### 설정 2. `Rust: Debug all tests`

역할:

- 전체 테스트를 디버그 실행

언제 쓰는가:

- 여러 테스트가 같이 깨질 때
- 전체 테스트 흐름을 한 번에 보고 싶을 때

내부적으로 하는 일:

1. `cargo test --no-run`
2. 테스트 바이너리 실행
3. `--nocapture`로 출력도 같이 보여줌

### 설정 3. `Rust: Debug current test target`

역할:

- 테스트 이름을 입력해서 특정 테스트 하나만 디버그

언제 쓰는가:

- 특정 실패 케이스 하나만 보고 싶을 때
- validation 정책 하나를 깊게 디버깅할 때

실행 방식:

- 실행 시 VSCode가 테스트 이름을 입력받음
- 기본값은 현재 validation 테스트 하나로 넣어둠

예시 입력:

```txt
scanner::validation::tests::rejects_non_http_schemes
```

### 설정 4. `Rust: Debug scanner validation tests`

역할:

- `validation.rs` 테스트 묶음만 빠르게 디버깅

언제 쓰는가:

- URL 검증/차단 정책을 수정했을 때
- SSRF 차단 규칙만 빠르게 확인하고 싶을 때

이 설정이 유용한 이유:

- 전체 테스트를 돌리지 않아도 됨
- 지금 단계에서 가장 자주 만질 부분이 validation이기 때문

## 3. tasks.json 설명

파일:

- `.vscode/tasks.json`

이 파일은 VSCode에서 자주 쓰는 `cargo` 명령을 메뉴처럼 실행할 수 있게 해줍니다.

### Task 1. `Cargo: fmt`

역할:

- 코드 포맷팅

실행 명령:

```bash
cargo fmt
```

언제 쓰는가:

- 코드 수정 후 정리할 때
- 커밋 전에 포맷 맞출 때

### Task 2. `Cargo: check`

역할:

- 빠른 컴파일 검사

실행 명령:

```bash
cargo check
```

언제 쓰는가:

- 테스트까지는 아직 필요 없고 컴파일만 확인하고 싶을 때
- 리팩터링 직후 빠르게 확인할 때

### Task 3. `Cargo: test`

역할:

- 테스트 실행

실행 명령:

```bash
cargo test -- --nocapture
```

언제 쓰는가:

- 기능 추가 후 검증할 때
- 테스트 출력까지 보고 싶을 때

### Task 4. `Cargo: run scanner server`

역할:

- 서버 실행

실행 명령:

```bash
cargo run
```

언제 쓰는가:

- 디버그 없이 서버만 띄우고 싶을 때
- curl이나 프론트 연결 테스트를 하고 싶을 때

## 4. 실제 디버그 방법

## 방법 A. 테스트 하나 디버깅

가장 추천하는 입문 흐름입니다.

1. `trust-scope-backend`를 VSCode로 엽니다.
2. [validation.rs](/Users/coder/Desktop/project/trust-scope-backend/src/scanner/validation.rs)에 브레이크포인트를 겁니다.
3. `Run and Debug` 패널로 이동합니다.
4. `Rust: Debug current test target` 선택
5. 테스트 이름 입력

예:

```txt
scanner::validation::tests::rejects_non_http_schemes
```

6. 실행
7. 브레이크포인트에서 변수 값을 확인합니다.

## 방법 B. validation 테스트 묶음 디버깅

1. `Run and Debug` 패널 열기
2. `Rust: Debug scanner validation tests` 선택
3. 실행

이 방법이 좋은 경우:

- validation 규칙을 여러 개 바꿨을 때
- 관련 테스트만 연속으로 보고 싶을 때

## 방법 C. 서버 디버깅

1. [service.rs](/Users/coder/Desktop/project/trust-scope-backend/src/scanner/service.rs) 또는 [validation.rs](/Users/coder/Desktop/project/trust-scope-backend/src/scanner/validation.rs)에 브레이크포인트 설정
2. `Run and Debug` 패널에서 `Rust: Run scanner server` 실행
3. 별도 터미널에서 API 호출

예:

```bash
curl -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com"}'
```

이렇게 하면 실제 요청이 validation -> service -> rules로 들어가는 흐름을 볼 수 있습니다.

## 5. VSCode에서 Task 실행 방법

### 방법 1. Command Palette

- `Cmd + Shift + P`
- `Tasks: Run Task`
- 원하는 task 선택

예:

- `Cargo: fmt`
- `Cargo: check`
- `Cargo: test`
- `Cargo: run scanner server`

### 방법 2. Terminal 메뉴

- `Terminal`
- `Run Task...`

## 6. 초보자 기준 추천 루틴

기능 하나를 추가할 때는 아래 순서를 추천합니다.

1. 코드 수정
2. `Cargo: fmt`
3. `Cargo: check`
4. `Cargo: test`
5. 필요하면 `Rust: Debug current test target`
6. API 흐름이 필요하면 `Rust: Run scanner server`

즉, 개발 루틴은:

- 빠른 확인은 `task`
- 깊은 분석은 `debug`

로 나누면 편합니다.

## 7. 왜 test와 debug를 둘 다 분리했는가

초보자 입장에서는 둘이 비슷해 보일 수 있습니다.

하지만 차이가 있습니다.

### Task 실행

- 빠름
- 반복 실행하기 좋음
- 전체 상태를 확인하기 좋음

### Debug 실행

- 느리지만 자세히 볼 수 있음
- 브레이크포인트 사용 가능
- 변수 상태 확인 가능
- 흐름 학습에 매우 좋음

그래서 둘 다 필요합니다.

## 8. 자주 쓰는 추천 조합

### 코드 수정 직후

- `Cargo: check`

### 기능 완료 직후

- `Cargo: test`

### validation 규칙이 이상할 때

- `Rust: Debug scanner validation tests`

### 특정 테스트 하나만 파고들 때

- `Rust: Debug current test target`

### 실제 API 요청으로 흐름 보고 싶을 때

- `Rust: Run scanner server`

## 9. 주의할 점

### 1. 워크스페이스 루트는 `trust-scope-backend`

이 설정들은 `trust-scope-backend`를 VSCode에서 직접 열었을 때 가장 자연스럽게 동작합니다.

즉 추천:

```bash
code /Users/coder/Desktop/project/trust-scope-backend
```

### 2. CodeLLDB가 꼭 필요함

`launch.json`은 `type: "lldb"`를 쓰기 때문에 `vadimcn.vscode-lldb`가 없으면 동작하지 않습니다.

### 3. 테스트 이름은 정확해야 함

`Rust: Debug current test target`은 `--exact`를 쓰므로 테스트 이름을 정확히 넣어야 합니다.

예:

```txt
scanner::validation::tests::rejects_non_http_schemes
```

## 한 줄 결론

- 반복 검증은 `tasks.json`
- 브레이크포인트 디버깅은 `launch.json`
- Rust 지원 확장은 `extensions.json`

이 3개를 같이 써야 VSCode에서 Rust 백엔드 작업 흐름이 가장 편해집니다.
