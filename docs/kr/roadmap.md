# Manafield Roadmap

> 현재 redesign을 위한 Roadmap입니다.  
> Architecture를 검증하면서 순서와 범위가 변경될 수 있습니다.
>
> **한국어 문서를 기준 문서로 우선합니다.**  
> 영문판과 내용이 다를 경우 이 한국어판을 우선합니다.
> 구현 현황은 2026-10-10 기준의 `main` 소스와 Jenkins 운영 Release 50을 대조했습니다. 설계 목표의 체크박스와 특정 v0 부분 구현을 구분합니다.

## 진행 원칙

Manafield는 **큰 경계와 책임은 장기 구조를 기준으로 먼저 설계하고, 각 구성요소의 내부 구현은 현재 필요한 만큼만 채우는 방식**으로 개발합니다.

- 나중에 분리하기 비싼 경계는 지금 정의합니다.
- 아직 필요하지 않은 기능은 빈 인터페이스나 최소 구현으로 남길 수 있습니다.
- Core는 특정 Runtime이나 UI가 없어도 독립 기능을 수행할 수 있어야 합니다.
- 지원되는 v0 전체 Instance 구축/배포는 Docker를 요구합니다.
- Jenkins 없이도 `manafield` CLI + Docker로 같은 Instance를 구축할 수 있어야 합니다.
- 강한 권한은 가능한 한 작은 구성요소에만 부여합니다.
- 주요 Architecture 결정은 ADR로 기록합니다.

ADR 목록: [Architecture Decision Records](adr/README.md)

## Phase 0 — Core Foundation

- [x] Rust Core bootstrap
- [x] Rust 1.99.0 toolchain pinning
- [x] Core HTTP API bootstrap
- [x] Core Dockerfile
- [x] Module Descriptor 모델
- [x] Operation Contract 모델
- [x] DataSchema 모델
- [x] Binding / Codec 분리
- [x] JSON / MessagePack 직렬화
- [x] Health Operation 참조
- [x] Module Manifest discovery
- [x] Module validation
- [x] Runtime Module Registry API
- [x] Immutable RegistrySnapshot
- [x] ArcSwap 기반 lock-free read model
- [x] Built-in Headless CLI v0 — `health` / `ps` / `resource`
- [x] 신뢰된 Operator 디렉터리의 명시적 CLI extension 로딩 v0 (`MANAFIELD_CLI_EXTENSIONS_DIR`)
- [ ] 일반 Module Descriptor 기반 CLI contribution contract 및 설치/신뢰 정책
- [ ] Module Protocol v0 문서 안정화
- [ ] Registry update semantics 정의

## Phase 0.5 — Manafield Reference

- [x] 독립 Repository 생성: `manafield-module-reference`
- [x] Node.js / TypeScript Module server
- [x] React Registry Observer
- [x] `/manafield/health` Operation
- [x] Core Registry 조회 연결
- [x] Dockerfile
- [x] Core + Manafield Reference Compose 환경
- [x] Manafield Reference를 실제 Core Registry에 등록
- [x] Observer에서 자기 자신 관찰
- [x] Reference 구현에서 Module Template 요구사항 추출 → [Module Template Requirements v0](module-template-requirements.md)
- [x] 기존 Echo 서비스와 Template 경계 비교 검토 → [Echo Module Migration Review](echo-module-migration-review.md)
- [ ] 공통 Module Template Contract 정리
- [ ] Go Web implementation profile 정리
- [ ] TS / React Web implementation profile 정리
- [ ] Java / Spring Web implementation profile 정리
- [ ] `database.postgresql` Capability를 요구하는 stateful Web Module 설계 가능 상태 검증
- [ ] 새 private Echo v2 Repository 생성 / 구현
- [ ] Echo v2를 실제 Core Registry에 등록
- [ ] 두 번째 실제 Module에서 Template Contract 재검증
- [ ] 필요 시 구현 Profile별 Template Repository 추출

## Phase 1 — Runtime Provider Boundary

Runtime은 일반 Module과 구분되는 **privileged system component**로 취급합니다.

- [x] Runtime Provider를 일반 Module과 분리하는 Architecture 결정
- [x] Core가 특정 Runtime에 종속되지 않아야 한다는 원칙 확정
- [x] Docker 권한을 Core와 분리하는 Process boundary 방향 확정
- [ ] Runtime Protocol v0 정의
- [ ] Runtime request / response 타입 정의
- [ ] Runtime Provider identity / capability 모델
- [ ] Local Runtime transport 결정 및 구현
  - [ ] Unix Domain Socket 기반 초기 통신 검토/구현
- [ ] Core Runtime client
- [ ] Runtime Provider health / availability
- [ ] Runtime Provider policy model

### Docker Runtime Provider

Docker Provider는 Core와 같은 Repository에서 관리하되 **별도 Binary / Process**로 빌드하는 방향을 우선합니다.

- [ ] Cargo workspace / crate 구조 정리
- [ ] `manafield` Core binary
- [ ] `manafield-runtime-docker` binary
- [ ] Docker API client
- [ ] Docker socket은 Runtime Provider에만 mount
- [ ] Core container에는 Docker socket을 mount하지 않음
- [ ] Create / Start / Stop / Remove / Status
- [ ] Docker network 연결
- [ ] Resource 제한
- [ ] privileged container 금지 정책
- [ ] 임의 host path mount 제한
- [ ] Docker socket 재노출 금지
- [ ] Runtime logs

## Phase 1.5 — Capability Resolution / Instance Binding

- [x] Module identity와 dependency contract 분리 원칙 확정
- [x] Tag와 Capability 역할 분리
- [x] 모든 일반 requirement를 Capability Contract로 통일
- [x] ADR-0010 — Capability 기반 Dependency Resolution
- [x] Module / Operation optional `description` metadata
- [x] Capability Contract v0 설계 → [Capability Contract](capability.md)
- [x] [ADR-0015](adr/0015-optional-capability-requirements.md) — 선택적 Requirement 선언과 배포 시 슬롯별 판정
- [x] Capability matching surface를 `id + version`으로 제한
- [x] Module Instance / Resource Instance 공통 Capability registry metadata 원칙
- [x] Instance ID unique / duplicate conflict 원칙
- [x] Binding = Requirement slot → target Instance ID
- [x] Binding state = `UNBOUND` / `BOUND`
- [x] Resolver/Discovery 자동 Binding 금지
- [x] Discovery 3단계: compatible / advanced same-ID / full
- [x] Capability version mismatch = warning + log + continue
- [x] endpoint/config value는 Instance, config schema는 Definition에 배치
- [x] `provides.capabilities` / `requires.capabilities` Core 모델 구현
- [ ] Capability ↔ Operation contract validation
- [x] Capability SemVer / range 정책
- [ ] concrete Binding 저장/조회 구현
  - [x] Instance Definition / Build Plan binding 보존 및 target 존재 검증
  - [x] v0 Module runtime binding target env 주입
- [ ] Capability Discovery API 구현
- [ ] Binding validation / diagnostic error model
- [ ] dependency graph / cycle validation
- [x] Resource Instance Capability metadata / generic Registry API v0
- [x] Module / Resource 공통 Instance ID namespace / duplicate conflict
- [x] PostgreSQL Resource Provider registration/watch 예제
- [ ] Resource 관리 컴포넌트 lifecycle / protocol
- [x] Jenkins 및 직접 배포 v0의 PostgreSQL Binding 환경변수·비밀파일 주입
- [x] 공식 PostgreSQL Provider의 단일 Resource 준비 / Module별 schema·role·password 할당 v0
- [ ] 범용 Secret / connection metadata injection 계약 및 Resource lifecycle 제어
- [ ] 복수·외부 PostgreSQL Resource 지원 및 범용 Capability Binding 관리

## Phase 2 — Module Lifecycle

- [ ] Module install model
- [ ] Runtime requirement 선언
- [ ] Runtime Provider 선택
- [ ] Module create
- [ ] Start / Stop / Restart
- [ ] Runtime status
- [ ] Health Operation 실제 호출
- [ ] Health 상태 모델
- [ ] Registry와 Runtime state 연결
- [ ] 실패 / 재시도 정책
- [ ] 제거 시 Runtime 정리

## Phase 3 — Official Web View

- [x] Official Web Shell을 Core와 분리하는 원칙 확정
- [x] Same-Origin path composition 방향 확정
- [x] ADR-0011 — Official Web Shell / Same-Origin Module Composition
- [x] ADR-0012 — 교체 가능한 Homepage Module / Web Shell 분리
- [x] 독립 Repository 생성: `manafield-web`
- [x] Go single-binary Web Shell bootstrap
- [x] `/manafield/health` Operation
- [x] Core Registry 조회
- [x] Web Shell runtime base path (`MANAFIELD_WEB_BASE_PATH`)
- [x] 교체 가능한 Homepage Module 경계 / `manafield-home` local prototype
- [ ] Registry 기반 Dynamic Module navigation
- [ ] Registry / Operation browser
- [ ] Runtime Provider 상태 UI
- [ ] Module Health UI
- [x] Web Surface metadata v0 (`page / api`) → [Web Surface v0](web-surface.md)
- [ ] Web Exposure 모델 (`none / host / prefix / routes / external`)
- [x] Build Plan same-host prefix validation / prefix preserve
- [x] Prefix duplicate conflict / specificity precedence
- [ ] `routes` exposure normalization / exact-route conflict validation
- [x] Traefik same-host prefix composition 렌더링 (no prefix strip)
- [ ] Manafield reserved root path 정책
- [x] Jenkins에서 resolved Build Plan 기반 Traefik ingress 렌더링·배포·게시
- [ ] CLI 직접 배포의 ingress/exposure 구성 지원
- [x] Account Core 로그인/세션 및 Manage OAuth2/PKCE SSO 진입 흐름 v0
- [ ] Web Shell 공통 로그인/세션 내비게이션 UX
- [ ] Settings UI

### Module Manager Module

Module을 관리하는 기능도 Core에 UI를 내장하기보다 **공식 관리 Module**로 제공하는 방향을 우선합니다.

- [x] Manage Web의 Core Registry Module/Resource/Capability 읽기 전용 조회 및 Module 상세 진단
- [ ] 실제 Runtime 상태·Health 통합 조회
- [ ] Module 탑재 / 활성화
- [ ] Module 비활성화 / 분리 / 제거
- [ ] Module source / version 선택
- [ ] Web exposure (`host / prefix / routes`) 설정
- [ ] 변경 전 route conflict / 영향 미리보기
- [ ] Instance configuration 변경 diff / 확인
- [ ] Core / Runtime Provider API를 통한 lifecycle 적용
- [x] 관리 Web Module에 Docker socket을 직접 제공하지 않음 (현재 배포 구성)

## 운영 중인 인증·로깅 v0 (2026-10-10)

- [x] Core 로그: stdout, 비공개 JSONL, 선택적 PostgreSQL Mirror, `manafield log` 조회
- [x] Account Core: 로그인 성공/실패/차단 감사 이력 PostgreSQL 저장, 관리 CLI, 90일 정리
- [x] Account Role: Role 상속·유효 Permission 검사와 최소권한 `log.audit.read` 확인
- [x] Manage: OAuth2/PKCE SSO와 Role 검증 후 `/security/login-history` 읽기 전용 화면
- [x] Account Core: 지정한 신뢰 Traefik 피어만 전달 IP 사용 (프록시 설정/다중 홉은 운영 검증 대상)
- [ ] Core/Module 로그 공통 수집 프로토콜, Core 로그의 Role 기반 웹 열람
- [ ] JSONL 회전·보존/재처리, 감사 저장소 무결성·모니터링 정책

## Phase 4 — Reference / Existing Services

- [ ] Observe
- [ ] ProtoDuck Integration
- [ ] Echo Service
- [ ] 기존 외부 Service를 Runtime 없이 등록하는 흐름 검증

## Intermediate Goal — Misskey

- [ ] **Misskey를 Manafield Service Module로 실행하고 관리하기**

이 목표에서는 다음 요소를 가진 실제 독립 서비스를 Manafield가 관리할 수 있는지 검증합니다.

- Application runtime
- PostgreSQL
- Redis
- Persistent storage
- Networking
- Configuration
- Health check
- Web access
- Lifecycle management

Misskey 전용 로직을 Core에 추가하지 않고도 Misskey를 자연스럽게 모델링할 수 있다면 Service Module abstraction과 Runtime Provider 경계가 올바른 방향에 있다고 판단할 수 있습니다.

## Architecture Decision Records

- [x] ADR-0001 — Rust 기반 Headless Core
- [x] ADR-0002 — Operation Contract
- [x] ADR-0003 — Registry Snapshot / ArcSwap Read Model
- [x] ADR-0004 — Runtime Provider Boundary
- [x] ADR-0005 — Docker Runtime Provider Process Isolation
- [x] ADR-0006 — Instance Build Plan / 인스턴스별 단일 Pipeline
- [x] ADR-0007 — Public Platform / Private Instance Configuration
- [x] ADR-0008 — Manafield Network Planes
- [x] ADR-0009 — Operation Routing / Web Exposure 분리
- [x] ADR-0010 — Capability 기반 Dependency Resolution
- [x] ADR-0011 — Official Web Shell / Same-Origin Module Composition
- [x] ADR-0012 — 교체 가능한 Homepage Module / Web Shell 분리
- [x] ADR-0013 — Docker-required v0 Deployment / CLI-first Execution
- [x] ADR-0014 — Instance 작업본 / 불변 Release / 영속 Resource
- [ ] Runtime Protocol이 구체화되면 후속 ADR 추가
- [ ] Module package format이 구체화되면 후속 ADR 추가
- [ ] Permission / trust model이 구체화되면 후속 ADR 추가

## 플랫폼 Build / Release 작업본 분리 — ADR-0014

- [x] 설계: Manafield 플랫폼 빌드와 독립 Module 빌드·설치를 구분
- [x] 설계: `module bind A B C` = A의 Requirement slot B가 target Instance C를 가리키는 논리적 참조
- [x] 설계: `use A` → temp YAML 편집 → `deploy B`에서 새 불변 Release YAML 확정 및 적용
- [x] 설계: Release ID `vN_YYYYMMDDTHHMMSSZ` (UTC), `manafield/release/<id>.yaml`, `manafield/temp/working.yaml`
- [x] 설계: 기존 PostgreSQL Resource/Volume/데이터는 Release 간에 유지하며 YAML 재배포는 데이터 복원이 아님
- [x] `manafield` CLI와 `manafield-core` 서버를 별도 바이너리로 분리해 동일 배포 묶음에 포함
- [x] `manafield build all` 플랫폼 전용 배포 묶음 + Docker 이미지 빌드 CLI 구현
- [ ] 현재 Jenkins 호환 `build WORKSPACE ...`에서 외부 Module 빌드 책임 완전히 분리 및 legacy 제거
- [x] `manafield use` 불변 Release 선택, temp 작업본 저장·기준 정보 영속화 및 명시적 변경 폐기 구현
- [x] `module bind` 미선택 시 기존 temp / active Release / 초기 instance.yaml 자동 생성 구현
- [x] `manafield module bind` 작업본 YAML 편집 구현
- [x] Release ID 발급·원자적 불변 YAML 확정·마지막 배포 시도 상태 분리 구현
- [ ] 다회 배포 이력 보존 및 Release/Artifact digest 고정 구현
- [x] `manafield deploy <release-id>` 신규/기존 ID 처리 및 사전 준비된 Build Plan 일치 검증
- [x] CLI에서 Git/dir Module 빌드·PostgreSQL 1개 Materialization·Compose 배포 산출물 직접 준비
- [ ] Ingress/exposure, 복수·외부 Resource, Runtime 다중 Instance의 직접 배포 지원
- [ ] 기존 PostgreSQL 관리 자격증명/Resource Identity 전환 및 실제 Docker 통합 검증
- [ ] 새 배포 경로의 전체 Module/Resource/Ingress 상태 검증 및 안전한 배포 재시도
- [ ] Resource 재사용 및 비파괴 멱등 적용 검증, Jenkins `--remove-orphans` 정책 검토

**현재와 목표를 구별:** 레거시 `manafield build WORKSPACE REVISION CORE_IMAGE`는 Module도 빌드하고 `manafield deploy RELEASE_DIR`은 준비된 Compose 디렉터리를 실행합니다. 반면 `build all`은 플랫폼만 빌드하며, **`deploy <release-id>`는 스냅샷·일치 검증·제한된 직접 빌드/Compose 배포까지 구현**됐습니다. 직접 모드는 비공개 Git/dir Module 및 PostgreSQL Resource 최대 1개까지만 지원하고, Jenkins Ingress 및 다중 Resource 범위와 동일하지 않습니다. [ADR-0014](adr/0014-instance-working-release.md) · [CLI](cli.md).

## Phase 5 — CI/CD / Instance Build Plan

- [x] 인스턴스별 단일 Pipeline 원칙 확정
- [x] Module별 Jenkins Job을 만들지 않는 방향 확정
- [x] Module build contract를 source root Dockerfile로 시작
- [x] Module source type `git / dir` 분리
- [x] Git Module source `subdir` 지원 / monorepo Module 배치
- [x] Jenkins `LOCAL_MODULES_ROOT` 기반 local Module discovery
- [x] Instance Definition v0
- [x] 공개 플랫폼과 Private Instance Configuration 분리 원칙
- [x] Build Plan Resolver v0
- [x] Built-in CLI `manafield plan`으로 Build Plan Resolver 통합
- [x] Jenkins Resolve Build Plan stage를 `manafield plan` 호출로 전환
- [x] `manafield deploy RELEASE_DIR` 추가 및 Jenkins Deploy stage 이관
- [x] `manafield build WORKSPACE REVISION CORE_IMAGE` 구현 및 Jenkins Build Images stage 이관
- [x] CLI + Docker를 canonical Instance execution path로 확정
- [x] Jenkins를 optional remote CI/CD frontend로 정의
- [x] Jenkins 단일 Pipeline skeleton
- [x] resolved Build Plan 기반 동적 Module Compose service 생성
- [x] `instance.yaml` 부재 시 `instance.bootstrap.yaml` 기반 first-run bootstrap
- [x] 최초 1회 Bootstrap Wizard 골격 / Account → PostgreSQL + Example Web 의존성 규칙
- [x] Bootstrap 선택형 PostgreSQL Resource example 실제 배포 연결
- [ ] Bootstrap Example Web 실제 구현
- [ ] Bootstrap Example Account 실제 구현
- [ ] GitHub webhook → 동일 Instance Pipeline 연결
- [ ] 변경 source 기반 selective build
- [x] Core/Module/공식 Provider 이미지 태깅 v0 (리비전 기반; 이미지 digest 고정은 미구현)
- [x] Jenkins 배포 후 Core HTTP Health 및 예정 Module의 Registry 등록 확인
- [ ] 모든 Module/Resource의 Health Operation과 Protocol 검증
- [ ] CI credential store 기반 Secret 주입
- [ ] Jenkins의 Checkout / Build / Materialize / Stage / Deploy / Verify 로직을 CLI/reusable executor로 단계적 이동
- [ ] 남은 `manafield verify / rebuild` CLI surface 및 stage 구현
- [ ] Jenkins 없이 CLI + Docker만으로 전체 Instance rebuild 검증

### Ingress Adapters

- [ ] Ingress Provider 공통 입력 / lifecycle 안정화
- [x] Traefik Ingress Adapter v0 — host exposure
- [x] Build Plan 단계 hostname 충돌 검사
- [x] Traefik prefix 렌더링 / nested-prefix priority
- [ ] Traefik exact root route claim 렌더링
- [ ] Nginx Ingress Adapter
- [ ] Ingress 변경 rollback / stale route 정리

## Long-term

- [ ] Module package format
- [ ] Module install / update / remove
- [ ] Drag & Drop Module installation
- [ ] Permission review
- [ ] Distributed / advanced dependency management
- [ ] Module Registry distribution / discovery
- [ ] Compatibility Test Kit
- [ ] Third-party Module isolation
- [ ] External Runtime Provider protocol
- [ ] Remote Runtime Provider
- [ ] Kubernetes Runtime Provider

Kubernetes는 의도적으로 먼 목표로 둡니다. Core의 일반 모델은 Docker-specific privilege와 분리하지만, **지원되는 Manafield v0 전체 Instance 구축/배포에는 Docker가 필요합니다.** Docker 없는 Runtime은 v0 호환성 목표가 아니라 장기 확장 영역입니다.
