# Space Rock Breaker (Bevy Hybrid Prototype)

Bevy 기반 하이브리드 프로토타입입니다.

- 상단: Asteroids 스타일 전투/채굴 (랩어라운드 + 소행성 분할)
- 하단: Plinko 물리 가공 (핀 충돌 + 슬롯 배수)
- 경제: 크레딧/업그레이드/전리품 상자/환생
- 무기: 자동 기본탄 + 유도 미사일 + 레이저 히트스캔
- 최적화: 투사체/광물/플링코볼 엔티티 풀링

## 실행

```powershell
cd C:\Users\skql5\OneDrive\문서\Playground\space-rock-breaker
cargo run
```

## 조작

- `Enter`: 게임 시작 (메인 메뉴)
- `마우스 이동`: 기체 이동 + 기체 방향 조준
- `공격`: 근처 대상 자동 사격 (총알/미사일/레이저)
- `1`~`7`: 업그레이드 구매
  - `6`: 미사일 강화
  - `7`: 레이저 강화
- `B`: 가능한 업그레이드 최대 구매
- `C`: 상자 구매
- `L`: 상자 1개 개봉
- `O`: 상자 전부 개봉
- `P`: 환생 메뉴
- `F5`: 저장
- `F9`: 불러오기
- 환생 메뉴에서 `Y`: 확정, `Esc`: 취소

## 저장 파일

- 실행 폴더에 `savegame.json`으로 저장됩니다.

## 참고

환경에 따라 Vulkan/Overwolf 관련 경고 로그가 출력될 수 있지만, 게임 실행 자체에는 보통 영향이 없습니다.

## 에셋 출처

- `space_shooter_redux` 에셋 팩(스프라이트/배경/폰트)을 OpenGameArt에서 다운로드해 적용했습니다.
- 라이선스 파일: `assets/space_shooter_redux/license.txt`
- 에셋 경로는 코드에서 고정(`CARGO_MANIFEST_DIR/assets`)되어 `cargo run`/직접 실행 모두 동작합니다.
