# Worm Arena — Bevy 0.19 학습 프로젝트 (BSN + slither + LAN 멀티플레이)

Bevy **0.19.0-rc.2**로 만든 slither.io 스타일 지렁이 키우기 게임입니다. 1단계(그리드 Snake)에서
출발해 다음을 모두 갖춘 게임으로 확장되었습니다:

- **넓은 맵** (4000×4000 월드, 화면의 수십 배)
- **부드러운 360° 조향** (마우스 추적 + A/D 보조, 굵기에 반비례하는 회전 속도)
- **크기에 따른 시야 확장** (질량 → 카메라 줌아웃 곡선)
- **차원 이동** (맵 경계를 넘으면 반대편으로 텔레포트 — 토러스 월드)
- **slither 충돌 규칙** (내 몸은 안전, *남의 몸*에 머리가 닿으면 사망 → 시체는 먹이로 변환)
- **부스트** (질량 소모 + 꼬리에 펠릿 흘리기)
- **컴퓨터 지렁이 7마리** (방향 샘플링 조향 AI)
- **LAN 멀티플레이** (호스트-권위 + 스냅샷 보간, 엔진 비종속 `renet2`)
- 메뉴/랭킹/RON 영속화는 1단계 그대로 유지

> 📖 **학습 가이드**: 이 프로젝트의 모든 설계 결정과 Bevy 0.19 학습 포인트를 챕터별로 정리한
> GitBook 스타일 가이드가 [`docs/index.html`](docs/index.html)에 있습니다 — 브라우저로 열어 보세요
> (외부 의존성 없는 단일 파일, 다크모드/사이드바 내비게이션 지원).

## 실행

```sh
cargo run                      # 메뉴에서 시작
cargo run -- --host            # 즉시 LAN 호스트로 시작 (UDP 5111)
cargo run -- --join 127.0.0.1  # 즉시 호스트에 접속
cargo run -- --name Alice      # 플레이어 이름 지정
```

| 조작 | 입력 |
|---|---|
| 조향 | 마우스 커서 추적 (A/D · ←/→ 보조) |
| 부스트 | Space 또는 마우스 왼쪽 버튼 (질량 15 이상) |
| 게임오버 — 기록 저장 | 이름 타이핑 + `Enter` / 생략은 `Esc` |

랭킹은 `leaderboard.ron`에 저장됩니다 (점수 = 최종 질량).

## 아키텍처

```text
main.rs (조립 + CLI 플래그)
 ├─ CorePlugin     상태 머신 · 카메라 · 토러스 월드 · 세션 모드 · 리더보드   (src/core/)
 ├─ UiPlugin       공유 BSN 위젯 · 버튼 피드백                              (src/ui/)
 ├─ MenuPlugin     메뉴 (Solo/Host/Join + 주소 입력 필드)                   (src/screens/menu.rs)
 ├─ GamePlugin     시뮬레이션 · AI · HUD · 게임오버                          (src/game/)
 ├─ NetPlugin      renet2 호스트/클라이언트 · 스냅샷 복제                     (src/net/)
 └─ RankingPlugin  랭킹 (동적 BSN 씬)                                       (src/screens/ranking.rs)
```

### 시뮬레이션 틱 (FixedUpdate 60Hz)

```text
SimSet::Steer ─▶ SimSet::Move ─▶ SimSet::Body ─▶ SimSet::Collide ─▶ SimSet::Consume
 ai_steer        move_worms      update_bodies   rebuild_cache       먹기/성장/부스트
 (원격 입력)      (고스트 보간)     머리 비주얼      check_collisions    먹이 유지/사망 변환
```

### 세션 모드 — 누가 시뮬레이션하는가

| | Solo | Host | Client |
|---|---|---|---|
| 시뮬레이션 (Steer/Move/Collide/Consume) | ✅ | ✅ | ❌ |
| Body (경로→세그먼트 배치) | ✅ | ✅ | ✅ |
| 지렁이의 출처 | 로컬 스폰 | 로컬+원격 스폰 | 서버 메시지 |
| 내 입력의 행선지 | 내 지렁이 | 내 지렁이 | 30Hz로 서버 전송 |

`run_if(is_authority)` 런 컨디션 하나로 세 모드가 같은 코드를 공유합니다
(`src/core/session.rs`). 호스트는 자기 지렁이가 죽어도 서버로서 시뮬레이션을 계속합니다
(`in_state(Running).or_else(is_host)`).

---

## 학습 포인트

### 1. slither.io 바디 모델 — "몸은 머리가 지나간 길이다"

지렁이 몸은 세그먼트를 개별 시뮬레이션하지 않습니다. 머리의 **이동 경로**(`WormBody`,
`src/game/components.rs`)를 틱마다 한 점씩 기록하고, 경로를 한 번 걸어 내려가며 일정
간격(굵기×1.1)으로 세그먼트를 배치합니다 (`sample_segments`, 단일 패스 O(경로+세그먼트)).

이 설계의 결정적 이점은 **멀티플레이**에서 드러납니다: 클라이언트는 서버에서 머리 위치
스트림만 받아 같은 경로 모델에 흘려 넣으면 몸 전체가 저절로 재구성됩니다 — 지렁이당
스냅샷 ~20바이트로 수백 개 세그먼트가 복제되는 셈입니다.

경로 점 사이를 보간하되, **차원 이동(랩) 점프를 가로지르는 보간은 금지**하고 가까운 쪽에
스냅합니다 (`is_wrap_jump`) — 몸이 맵 한가운데를 가로질러 그려지는 버그를 막는 핵심입니다.

### 2. 튜닝 곡선 (slither.io 리버스 엔지니어링 자료 기반)

`src/game/worm.rs`: 질량 → 굵기(상한 있음), 질량 → 몸 길이, **굵기 → 회전 속도 감소**
(큰 지렁이는 둔하다), 부스트 = 속도 1.8배 + 질량 6/s 소모 + 꼬리 펠릿 드랍(잃은 질량은
주울 수 있음), 사망 시 질량의 60%가 펠릿으로 환원. 모두 단위 테스트로 단조성/상한을 고정.

### 3. 카메라 — 시야 확장과 차원 이동의 공존

`src/game/camera.rs`: `Projection::Orthographic`의 `scale`을 `(굵기비)^0.55`로 키워
줌아웃하고, 위치는 `1-exp(-k·dt)` 지수 평활(프레임레이트 독립)로 추적합니다. 단, 머리가
랩 텔레포트하면 lerp가 맵 전체를 휩쓸므로 **점프 감지 시 스냅**합니다.

### 4. AI — 방향 샘플링 조향 (`src/game/ai.rs`)

0.2초마다 16개 후보 방향에 점수를 매깁니다: `먹이 밀도 − 전방 몸체 위험 − 회전 비용 + 노이즈`.
위험 항이 크면 부스트로 도주합니다. 가중치 3개로 추격/회피/배회가 모두 창발하는, 행동
트리보다 훨씬 저렴한 고전 기법입니다. 충돌 검사와 AI가 같은 `ColliderCache`(틱당 1회 재구축)를
공유하는 것도 눈여겨보세요.

### 5. 멀티플레이 — 호스트 권위 + 스냅샷 보간 (`src/net/`)

**왜 `bevy_renet2`가 아니라 `renet2` 코어인가**: bevy 래퍼 크레이트는 엔진 버전에
고정되는데 0.19은 아직 RC라 지원 크레이트가 없습니다. 코어 `renet2`/`renet2_netcode`는
bevy 의존성이 0이므로, `bevy_renet2`가 하는 일(매 프레임 transport 펌프, 리소스로 노출)을
~30줄짜리 자체 플러그인으로 직접 합니다 — 생태계가 따라오지 못하는 최신 엔진을 쓸 때의
실전 기법입니다.

프로토콜 (`src/net/protocol.rs`, postcard 직렬화):
- **신뢰-순서 채널**: 입장(Welcome=전체 월드), 스폰/사망, 먹이 생성/소멸 이벤트
- **비신뢰 채널**: 클라이언트 입력(30Hz, 조향각+부스트), 서버 스냅샷(30Hz, 머리만)
- 클라이언트는 스냅샷을 수신 시각으로 버퍼링하고 **100ms 과거를 렌더링**하며 두 스냅샷
  사이를 lerp합니다(헤딩은 최단각 보간, 랩 점프는 스냅). 예측 없음 — LAN에서는 충분합니다.
- 게임플레이가 네트워크를 모르도록 **원장(ledger) 패턴**을 씁니다: 먹이 생성/소멸과 사망이
  `FoodLedger`/`DeathLedger` 리소스에 쌓이고, 호스트의 브로드캐스터가 틱마다 비우며 전송
  (솔로 모드에서는 그냥 비움). 게임 코드에 `if multiplayer` 분기가 없습니다.

### 6. 1단계에서 유지된 패턴들

- **Message vs Event**: `FoodEaten`(Message, 다중 소비자) vs `WormDied`(Event+Observer,
  즉시 1회 반응 — 시체→먹이 변환, 플레이어면 GameOver, AI면 리스폰 예약, 원격이면 브로드캐스트).
  특히 `WormDied` 옵저버는 **클라이언트가 서버의 사망 메시지를 받을 때도 그대로 재사용**됩니다
  (권위가 아니므로 먹이 변환만 건너뜀).
- **States/SubStates**: `AppScreen` ⊃ `GamePhase`, `DespawnOnExit` 2계층 정리.
- **BSN UI**: 메뉴(Join 주소 입력 필드 추가), HUD, 게임오버, 랭킹 모두 `bsn!`.
  BSN 함정 노트는 git 히스토리의 1단계 README 참고: 공백=같은 엔티티/콤마=다른 엔티티,
  컴포넌트 경로 뒤 `{}`는 필드로 흡수, enum variant는 `VariantDefaults` derive 필요,
  `Default` 없는 컴포넌트(`DespawnOnExit`)는 `spawn_scene().insert()`로.
- **영속화**: 시스템 없는 순수 Rust `Leaderboard` + RON, unwrap 0개.

### 7. 의존성 정책

| 크레이트 | 이유 |
|---|---|
| `renet2`, `renet2_netcode` | 신뢰/비신뢰 채널을 갖춘 UDP 넷코드, **bevy 비종속** |
| `postcard` | serde 호환 초소형 바이너리 포맷 (bincode는 유지보수 중단) |
| `serde`, `ron` | 리더보드 영속화 (bevy 전이 의존성 재사용) |
| ~~rand~~ | 자체 xorshift 20줄로 대체 (`core/world.rs`) |

## 확장 아이디어

- 클라이언트 예측 + 서버 리컨실리에이션 (인터넷 플레이용)
- 스폰 보호(무적 2초), 킬 피드, 리더보드 패널(상위 5명 실시간)
- 공간 해시 그리드 (지렁이 수십 마리 스케일링)
- WASM + WebTransport (`renet2_netcode`가 지원)
