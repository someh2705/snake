# Snake — Bevy 0.19 학습 프로젝트 (BSN 에디션)

Bevy **0.19.0-rc.2**로 만든 클래식 Snake 게임입니다. 메인 메뉴 → 게임 → 랭킹(로컬 파일 영속화)까지
완전한 게임 루프를 갖추고 있으며, **학습용**으로 설계되었습니다 — 모든 모듈이 "Bevy에서 이 문제를
전문가는 어떻게 푸는가"에 대한 답을 하나씩 담고 있습니다.

프로젝트 이름 `bsn`은 0.19의 대표 신기능인 **BSN(Bevy Scene Notation)** 에서 따왔습니다.
모든 UI 화면이 `bsn!` 매크로로 작성되어 있습니다.

## 실행

```sh
cargo run
```

> 첫 빌드는 Bevy 전체를 컴파일하므로 수 분이 걸립니다. 이후 빌드는 수 초입니다
> (`Cargo.toml`의 `[profile.dev.package."*"] opt-level = 3` 덕분에 의존성은 한 번만
> 최적화 컴파일되고 캐시됩니다).

| 조작 | 키 |
|---|---|
| 이동 | WASD / 방향키 |
| 게임오버 — 이름 입력 후 저장 | 영숫자 타이핑 + `Enter` |
| 게임오버 — 저장 생략 | `Esc` |
| 랭킹 → 메뉴 | `Esc` 또는 Back 버튼 |

랭킹은 실행 디렉터리의 `leaderboard.ron`에 저장되어 재실행 후에도 유지됩니다.

## 아키텍처 한눈에 보기

```text
main.rs  ──  플러그인 조립만 담당 (40여 줄)
 ├─ CorePlugin      상태 머신·카메라·그리드·리더보드 로드  (src/core/)
 ├─ UiPlugin        공유 위젯·버튼 호버/프레스 피드백        (src/ui/)
 ├─ MenuPlugin      메인 메뉴 화면                          (src/screens/menu.rs)
 ├─ GamePlugin      게임플레이 + HUD + 게임오버 플로우       (src/game/)
 └─ RankingPlugin   랭킹 화면                               (src/screens/ranking.rs)
```

### 상태 전이도

```text
            ┌──────────────────────────────────────┐
            ▼                                      │ Esc(저장 생략)
   ┌──────────────┐  Play   ┌─────────────────────────────┐
   │ AppScreen::  │ ──────▶ │ AppScreen::InGame           │
   │ Menu         │         │  ┌─────────┐    ┌─────────┐ │
   └──────────────┘         │  │GamePhase│충돌│GamePhase│ │
     ▲        │ Ranking     │  │Running  │──▶│GameOver │ │
     │        ▼             │  └─────────┘    └────┬────┘ │
   ┌──────────────┐         └─────────────────────│──────┘
   │ AppScreen::  │ ◀──────────────────────────────┘
   │ Ranking      │     Enter(이름 제출)
   └──────────────┘
```

### 시뮬레이션 틱 파이프라인 (FixedUpdate)

```text
입력(Update, 매 프레임)            시뮬레이션(FixedUpdate, 8Hz → 점점 가속)
┌─────────────────────┐  큐잉   ┌──────────┐   ┌────────────┐   ┌──────────────┐
│queue_direction_input│ ──────▶ │TickSet:: │──▶│ TickSet::  │──▶│ TickSet::    │
│ (DirectionQueue)    │         │Move      │   │ Collide    │   │ Consume      │
└─────────────────────┘         │move_snake│   │ 벽/자기 충돌│   │ grow_snake   │
                                └──────────┘   │ → GameOver │   │ update_score │
렌더링(Update)                                  │ 먹이 →     │   │ relocate_food│
GridPosition ──sync──▶ Transform               │ FoodEaten  │   └──────────────┘
                                               └────────────┘
```

## 디렉터리 구조

```text
src/
├── main.rs              앱 조립만. "바이너리는 플러그인의 목록이다"
├── core/                모든 화면이 공유하는 기반
│   ├── states.rs        AppScreen(States) + GamePhase(SubStates)
│   ├── theme.rs         색·폰트 크기 디자인 토큰 (단일 출처)
│   ├── grid.rs          논리 그리드, 셀→월드 좌표 변환, 자체 xorshift RNG
│   └── mod.rs           CorePlugin
├── persistence/
│   └── leaderboard.rs   RON 파일 영속화. 시스템 없는 순수 Rust + 단위 테스트
├── ui/
│   ├── widgets.rs       재사용 bsn! 위젯 함수 (screen_root, title, menu_button…)
│   └── mod.rs           버튼 Interaction 스타일링 시스템
├── screens/
│   ├── menu.rs          정적 BSN 씬 + on() 옵저버로 버튼 동작
│   └── ranking.rs       런타임 데이터로 동적 BSN 씬 생성
└── game/
    ├── mod.rs           GamePlugin — TickSet 파이프라인 배선 (아키텍처의 심장)
    ├── components.rs    SnakeHead/SnakeSegment/Food 마커, MoveDirection
    ├── resources.rs     SnakeBody, Score, DirectionQueue(+단위 테스트)
    ├── events.rs        FoodEaten(Message) vs GameOver(Event) — 의도적 대비
    ├── systems/         setup / input / movement / collision / consume / render_sync
    ├── hud.rs           HUD 씬 + 점수 텍스트 갱신
    └── game_over.rs     오버레이 씬 + 키보드 이름 입력
```

---

## Bevy 0.19 학습 포인트

### 1. States와 SubStates — 화면과 단계의 계층화

`AppScreen`(메뉴/게임/랭킹)은 최상위 `States`, `GamePhase`(Running/GameOver)는
`AppScreen::InGame`일 때만 존재하는 `SubStates`입니다 (`src/core/states.rs`).

게임오버를 SubState로 모델링한 이유:

- 죽은 뱀이 오버레이 뒤에 **계속 보입니다** — 이름을 제출하기 전까지 `InGame`을 떠나지 않으므로.
- 정리(cleanup)가 계층적으로 공짜입니다:
  - 게임 엔티티(보드/뱀/먹이/HUD) → `DespawnOnExit(AppScreen::InGame)`
  - 오버레이 → `DespawnOnExit(GamePhase::GameOver)`
- `run_if(in_state(GamePhase::Running))` 하나로 일시정지 불리언 없이 시뮬레이션 전체가 동결됩니다.

> 0.19 메모: `StateScoped`는 `DespawnOnExit`로 이름이 바뀌었고, scoped entity 정리는
> `init_state`가 **기본으로 활성화**합니다. `despawn()`은 자식까지 재귀 삭제가 기본입니다
> (`despawn_recursive`는 삭제됨).

### 2. Message vs Event(Observer) — 0.19의 이벤트 이원화

0.19에서 옛 `EventWriter/EventReader`는 사라지고 두 체계로 갈라졌습니다.
이 프로젝트는 **둘 다, 각각 맞는 자리에** 사용합니다 (`src/game/events.rs`):

| | `Message` (버퍼드) | `Event` + Observer (즉시) |
|---|---|---|
| 등록 | `app.add_message::<M>()` | `app.add_observer(시스템)` |
| 발신 | `MessageWriter<M>::write()` | `commands.trigger(...)` |
| 수신 | 각 시스템의 `MessageReader<M>` | `fn f(e: On<E>, ...)` |
| 시점 | 수신 시스템이 돌 때 (pull) | 다음 커맨드 플러시 즉시 (push) |
| 적합한 곳 | 1-생산자 N-소비자 스트림 | 드물고 즉각 반응이 필요한 사건 |
| 이 프로젝트 | `FoodEaten` → grow/score/relocate 3개 시스템이 독립적으로 소비 | `GameOver` → 옵저버가 즉시 `GamePhase` 전환 |

엔진 내장 메시지를 소비하는 예도 있습니다: 이름 입력은 `MessageReader<KeyboardInput>`로
원시 키 이벤트를 읽습니다 (`src/game/game_over.rs`).

### 3. FixedUpdate와 입력 디커플링

- 입력 샘플링은 `Update`(매 프레임) — 키를 놓치지 않습니다.
- 시뮬레이션은 `FixedUpdate`(시작 8Hz) — 프레임레이트와 무관하게 결정적입니다.
- 둘 사이를 `DirectionQueue` 리소스(최대 2턴 버퍼)가 잇습니다. 한 틱 안에 두 키를 빠르게
  눌러 목을 꺾어 자살하는 고전 버그를 큐 수준에서 차단합니다 (`src/game/resources.rs`의
  단위 테스트 참고).
- 먹이를 먹을 때마다 `Time<Fixed>::set_timestep_hz()`로 틱을 **런타임에 가속**합니다 —
  고전 Snake의 난이도 곡선을 스케줄러 설정 변경만으로 구현 (`src/game/systems/consume.rs`).

시스템 순서는 `TickSet`(Move → Collide → Consume)을 `configure_sets` + `chain()`으로
강제하고, 세트 전체에 `run_if`를 한 번만 걸었습니다 (`src/game/mod.rs`).

### 4. BSN — 0.19의 차세대 씬 시스템

모든 UI가 `bsn!`으로 작성되어 있습니다. 핵심 패턴:

**위젯 = `impl Scene`을 반환하는 함수** (`src/ui/widgets.rs`). 호출부에서 인라인 합성으로
컴포넌트·옵저버를 덧붙입니다(패칭):

```rust
( widgets::menu_button("Play")
  on(|_: On<Pointer<Press>>, mut next: ResMut<NextState<AppScreen>>| {
      next.set(AppScreen::InGame);
  }) ),
```

`on()` 클로저는 **완전한 Bevy 시스템**입니다 — 어떤 시스템 파라미터든 받을 수 있고,
`move` 캡처도 됩니다.

**런타임 데이터로 동적 씬 만들기** (`src/screens/ranking.rs`): `Vec<impl Scene>`이
`SceneList`를 구현하므로 `{rows}` 표현식으로 `Children [...]`에 그대로 끼워 넣습니다.
서로 다른 씬 타입을 섞으려면 `Vec<Box<dyn Scene>>`을 쓰면 됩니다.

**직접 부딪혀 알아낸 함정들** (소스 파서를 읽고 확인):

1. **공백 vs 콤마**: 공백으로 나열하면 *같은* 엔티티의 컴포넌트, `Children [...]` 안에서
   콤마로 나열해야 *별개* 엔티티입니다. 엔티티가 사라졌다면 콤마부터 의심하세요.
2. **컴포넌트 경로 뒤의 `{...}`는 필드 블록으로 흡수**됩니다. `Button {표현식}`이라고 쓰면
   `Button { 필드들 }`로 파싱되어 깨집니다. 표현식 컴포넌트는 엔티티 첫 항목에 두거나
   `Color::srgb(...)`처럼 괄호로 닫힌 항목 뒤에 두세요.
3. **enum variant 컴포넌트**는 `{MenuAction::Play}`가 아니라 bare path `MenuAction::Play`로
   쓰고, 해당 enum에 `#[derive(VariantDefaults)]`(`bevy::ecs::VariantDefaults`)가 필요합니다.
4. **`bsn!` 안에 들어가는 커스텀 컴포넌트는 `Clone + Default`**가 필요합니다(블랭킷
   `FromTemplate`). `DespawnOnExit`처럼 `Default`가 없는 컴포넌트는 씬에 넣을 수 없으므로
   `commands.spawn_scene(scene).insert(DespawnOnExit(...))` 패턴을 씁니다 — `spawn_scene`이
   `EntityCommands`를 반환하는 것이 바로 이 용도입니다.
5. `TextFont`의 `font` 필드를 생략하면 내장 기본 폰트가 쓰입니다. 씬 안에서 크기는
   `font_size: px(26.0)`, 일반 코드에서는 `FontSize::Px(26.0)`입니다(0.19에서 `f32` →
   `FontSize`로 변경).

> 참고: 옛 씬 시스템(`SceneRoot`, GLTF 스폰 등)은 `bevy_world_serialization`으로 이름이
> 바뀌었습니다. 0.19의 `bevy::scene`은 BSN입니다.

### 5. 리소스 vs 컴포넌트 — 데이터를 어디에 둘 것인가

`SnakeBody`(세그먼트 순서)는 컴포넌트가 아니라 **리소스**입니다. "순서 있는 컬렉션 하나"라는
사실을 엔티티마다 인덱스 컴포넌트로 흩뿌리면 이동 때마다 O(n) 재색인이 필요해집니다.
단일 소유자가 있는 전역 사실(점수, 방향 큐, 마지막 꼬리 칸)은 모두 리소스입니다
(`src/game/resources.rs` 모듈 주석 참고).

반대로 `GridPosition`은 뱀·먹이가 공유하는 **컴포넌트**이고, 렌더링과의 연결은
`Changed<GridPosition>` 필터를 단 단 하나의 동기화 시스템이 담당합니다
(`src/game/systems/render_sync.rs`) — 게임 규칙에 부동소수점이 스며들지 않습니다.

### 6. 영속화 — IO를 ECS 밖으로

`Leaderboard`(`src/persistence/leaderboard.rs`)는 시스템이 하나도 없는 순수 Rust 모듈입니다.
리소스가 ECS와 디스크 사이의 경계이고, 파일 포맷(`LeaderboardFile`)은 런타임 구조체와
분리된 DTO입니다. 모든 IO 실패는 `warn!`/`error!` 후 빈 리더보드로 우아하게 강등됩니다 —
저장 파일이 깨졌다고 게임이 죽는 일은 없습니다(`unwrap` 0개).

포맷은 RON: Bevy 생태계의 표준이고, `ron` 0.12는 이미 Bevy의 전이 의존성이라 **신규 의존성
0개**로 사용합니다. 같은 이유로 `rand` 대신 20줄짜리 xorshift(`core/grid.rs`),
`directories` 대신 CWD 상대 경로를 택했습니다 — 학습 프로젝트의 의존성은 가벼울수록 좋습니다.

### 7. 시작점이었던 stub 코드의 버그

처음 `main.rs`에 있던 코드입니다:

```rust
fn handle_movement_input(keys: Res<KeyboardInput<KeyCode>>, ...) // ❌
```

- `KeyboardInput`은 제네릭이 아니며 리소스도 아닙니다 — 버퍼드 **메시지**입니다.
- 키의 "현재 눌림 상태"가 필요하면 → `Res<ButtonInput<KeyCode>>` (이 프로젝트의
  `queue_direction_input`).
- 키 입력의 "스트림"(문자 입력 등)이 필요하면 → `MessageReader<KeyboardInput>` (이
  프로젝트의 `read_name_input`).
- `query.iter_mut().next().unwrap()`도 안티패턴입니다 — 0.19에서는 `Single<&mut T>` 시스템
  파라미터가 "정확히 하나"를 타입으로 보장하고, 없으면 시스템 실행을 건너뜁니다.

## 확장 아이디어

- `GamePhase::Paused` 추가 — SubState variant 하나와 `toggle` 시스템이면 끝납니다.
- 사운드: `AssetServer`로 먹기/사망 효과음 (`FoodEaten` 소비자를 하나 더 추가하면 됨 —
  Message fan-out의 장점을 직접 체감해 보세요).
- 장애물·아이템: `GridPosition`을 공유하므로 충돌 검사에 자연스럽게 합류합니다.
- `.bsn` 에셋 파일: 포맷이 정식 출시되면 `:"menu.bsn"` 상속으로 UI를 핫리로드할 수 있게 됩니다.
- WASM 빌드로 웹 배포.
