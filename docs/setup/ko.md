# Helper 설정

[English](../setup.md) · [다른 언어](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper는 상시 가동 Linux 서버에서 Docker Compose로 실행합니다. UID 재매핑을 사용하지 않는 Docker 데몬에 접근할 수 있는 비-root 계정을 사용하세요. Telegram과 OpenAI로 나가는 HTTPS를 허용하세요. 인바운드 네트워크 규칙은 필요 없습니다.

## Telegram 봇 등록

1. BotFather를 열고 `/newbot`을 보내세요. 표시 이름과 bot으로 끝나는 사용 가능한 사용자 이름을 정하세요. 별도의 테스트 봇으로 시작하세요. 토큰을 비밀번호 관리자에 저장한 뒤 봇과 개인 채팅을 열고 `/start`를 보내세요. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. 테스트 채널의 토론 설정에서 그룹을 연결하세요. BotFather에서 `/setprivacy`로 그룹 개인정보 보호 모드를 끄세요. 봇을 메시지를 보낼 수 있는 일반 멤버로 추가하세요. 설정을 변경할 때 이미 그룹에 있었다면 삭제한 뒤 다시 추가하세요. 게스트 모드와 봇 간 통신은 끈 상태로 두세요. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI 키 발급

1. API 조직을 선택하고 예산과 결제 기간을 확인하세요. 구독 크레딧을 사용한다면 ChatGPT **설정 → 결제**에서 혜택을 신청하고 API 결제 페이지에서 잔액과 만료일을 확인하세요. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** 프로젝트를 만들고 **멤버** 설정에서 `helper-bot` 서비스 계정을 만드세요. 표시된 프로젝트 키를 저장하세요. Responses, Moderation, Audio Transcriptions와 `doctor`에 필요한 모델 읽기를 허용하세요. 설정할 수 있다면 프로젝트에 미화 100달러 상한을 적용하세요. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. 조직에 별도 구매 크레딧이나 자동 충전이 있는지 확인하세요. Helper는 할당된 크레딧 중 자체 예상 사용액을 관리합니다.

## 자격 증명을 제공하고 개인 채팅 시작

프로젝트 디렉터리에서 Bash로 실행하세요. 새 배포 셸마다 세 설정을 내보내세요. 데이터와 자격 증명 디렉터리는 빌드 컨텍스트 밖에 두세요.

```bash
export HELPER_HOME="$HOME/.config/helper"
export HELPER_UID="$(id -u)"
export HELPER_GID="$(id -g)"
(
  set -eu
  set -o noclobber
  umask 077
  install -d -m 700 "$HELPER_HOME/secrets" "$HELPER_HOME/data"
  read -rs -p 'Telegram bot token: ' helper_tg
  printf '\n'
  test -n "$helper_tg"
  printf '%s\n' "$helper_tg" > "$HELPER_HOME/secrets/telegram_bot_token"
  read -rs -p 'OpenAI project key: ' helper_oa
  printf '\n'
  test -n "$helper_oa"
  printf '%s\n' "$helper_oa" > "$HELPER_HOME/secrets/openai_api_key"
)
cp -n config.example.toml "$HELPER_HOME/config.toml"
docker compose build helper
docker compose run --rm --no-deps helper discover owner
```

컨테이너는 자격 증명을 `/run/secrets`에 읽기 전용으로 마운트합니다. 표시된 확인 코드를 봇 개인 채팅으로 보내고, 출력된 소유자의 숫자 ID를 설정에 입력하세요. 매월 갱신하려면 `period_start = 0` 및 `period_end = 0`으로 설정하세요. 고정 기간에만 Unix 시간을 사용하세요. IANA 시간대를 설정하세요(기본값 UTC). `public_enabled = false`는 유지하세요. 세 할당은 미국 센트 단위이며 총 `budget_cents`센트까지입니다. 잔액이 더 적으면 낮추세요. 선택 사항인 모델 필드는 설정 예시에 나옵니다. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

텍스트 질문, 사진, 음성 메시지를 보내세요. 테스트 알림을 예약하고 Helper를 재시작한 뒤 개인 채팅에서 알림이 오는지 보세요. 세부 내용을 보충할 때는 `/remind task and date/time`을, 대기 알림을 보거나 취소할 때는 `/reminders`를 사용하세요.

## 개인 토픽 및 대화 기록 활성화

BotFather에서 봇의 개인 채팅 토픽을 활성화하세요. 봇의 기본 채팅에서 질문, 사진 또는 음성 메시지를 보내면 토픽이 자동으로 생성됩니다. 버튼으로 토픽을 열고 그 안에서 후속 메시지를 보내면 해당 토픽의 기록을 사용합니다. `/help` 같은 명령은 현재 채팅이나 토픽에서 응답합니다. 모든 토픽에서 소유자 ID를 확인합니다. 토픽이 꺼져 있으면 봇은 기본 채팅을 사용합니다. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

`$HELPER_HOME/config.toml`에서 `private_history_messages = 30`을 설정하세요. 허용 범위는 0~30이며 0은 기록을 끕니다. Helper는 같은 토픽에서 이전 메시지를 해당 개수까지 사용합니다. 텍스트, 음성 전사, Telegram이 배달을 확인한 실제 답변이 포함됩니다. 새로 처리한 메시지부터 기록되며 7일 뒤 만료됩니다. 명령, 자동 경고, 예약 알림 통지는 포함되지 않습니다. 기본 채팅에는 독립적인 기록이 있습니다. 확인된 알림은 원래 토픽으로, 자동 운영 경고는 기본 채팅으로 전송됩니다.
소유자 개인 채팅에서 `/image <description>`을 보내면 저화질 1024×1024 JPEG 한 장이 만들어집니다. 사진을 편집하려면 캡션에 `/edit <changes>`를 넣거나 같은 토픽의 사진에 해당 명령으로 답장하세요. API 프로젝트에서 이미지 생성을 켜고 제한된 키라면 이미지 생성 및 편집 엔드포인트를 허용하세요. 각 답변에 예상 OpenAI 비용이 표시됩니다. 기본 개인 채팅의 고정 메시지에서 Helper 개인 예산 잔액을 볼 수 있습니다.

참조 이미지로 생성하거나 사진을 편집하려면 캡션에 지시를 넣거나 사진을 먼저 보내고 같은 토픽에서 지시하세요. 생성은 `/image`, 편집은 `/edit`를 사용하세요. 참조 없이 생성하려면 새 토픽을 여세요.
`/new`, 토픽 버튼, 텍스트 또는 음성으로 요청하세요. Helper는 최신 정보를 조사하고 링크와 함께 답합니다. 제한된 OpenAI 키에는 Decisions와 Chat Completions를 허용하세요. 캡션 없는 사진은 같은 토픽에서 질문하세요. 전달한 오디오는 자막이 도착한 뒤 삭제됩니다. 명확한 알림은 즉시 예약합니다. 요청당 기본 한도는 개인 US$10, 공개 US$0.50입니다.

## 공개 토론 활성화

1. Helper를 중지하고 `docker compose run --rm --no-deps helper discover public`을 실행하세요. 확인 코드를 테스트 채널에 게시하세요. 명령이 코드를 찾으며 업데이트를 소비하므로 정규 모니터링 전에 실행하고 중단 시간을 짧게 유지하세요.
2. 표시된 채널 및 그룹 ID를 확인하고 설정에 입력하세요. `public_enabled = true`로 두고 `doctor`를 다시 실행한 후 서비스를 시작하세요. 실제 채널을 연결하기 전 테스트 그룹에서 일반 댓글, 중첩 답글, 소유자만 승인하는지, 출처 표시와 개인 경고를 확인하세요.
3. 참가자에게 자동 처리 사실을 알리세요. `/pause`와 `/resume`으로 게시를 제어하고 `/review`로 초안과 신고를, `/status`로 처리 및 배달 문제를 확인하세요. 게시가 일시 중지되어도 운영 검토는 계속됩니다. 소유자의 개인 채팅도 계속 작동합니다. 이미 승인된 답변은 만료되거나 원래 대화가 수정되지 않았다면 게시가 재개될 때까지 대기합니다.

## 복구 및 유지 관리

- 직접 조치하기 전에 배달 상태가 불명확한 메시지를 Telegram에서 확인하세요. Helper가 자동으로 다시 보내지는 않습니다. 대기 중인 알림은 재시작 후에도 유지됩니다. 폴링 중단이 24시간 이상이면 Bot API에서 복구할 수 없는 업데이트가 생길 수 있습니다.
- 일관된 백업을 위해 컨테이너를 중지하고 SQLite 데이터베이스와 해당 `-wal` 및 `-shm` 파일을 보호된 위치에 함께 복사한 뒤 재시작하세요. 복원도 정지 상태에서 일치하는 파일 세트로 진행하고 `doctor`와 개인 채팅을 확인하세요. 백업을 로컬 보존 정책에 따라 정리하세요.
- 자격 증명을 바꿀 때 0600 권한으로 파일을 교체한 뒤 `docker compose up -d --force-recreate helper`로 컨테이너를 다시 만드세요. 새 OpenAI 키를 확인한 뒤 이전 키를 폐기하세요. 유출된 봇 토큰은 BotFather에서 다시 발급할 수 있습니다.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`로 Rust 빌드를 확인하세요.
