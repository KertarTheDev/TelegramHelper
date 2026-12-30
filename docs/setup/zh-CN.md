# 设置 Helper

[English](../setup.md) · [其他语言](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper 通过 Docker Compose 在持续运行的 Linux 服务器上运行。请使用可访问 Docker 守护进程的非 root 帐户，且守护进程不应重映射 UID。允许到 Telegram 和 OpenAI 的出站 HTTPS，无需入站网络规则。

## 注册 Telegram 机器人

1. 打开 BotFather 并发送 `/newbot`。选择显示名称及一个尚未注册、以 bot 结尾的用户名。请先使用单独的测试机器人。将令牌保存到密码管理器，打开机器人私聊并发送 `/start`。 [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## 获取 OpenAI 密钥

1. 选择 API 组织，确认可用预算和计费周期。如果使用订阅附带的 API 额度，请在 ChatGPT **设置 → 账单**领取权益，再到 API 账单确认余额和到期时间。 [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. 创建 **Helper** 项目，在**成员**中创建名为 `helper-bot` 的服务账户。保存显示的项目密钥。允许访问 Responses、Audio Transcriptions，以及 `doctor` 所需的模型读取。若支持，请为项目设置强制执行的 100 美元上限。 [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. 检查组织是否单独购买额度或开启自动充值。Helper 记录自己的预估用量，并按分配给它的额度核算。

## 配置凭据并启动私聊

在项目目录中用 Bash 执行命令。每次新开部署终端，都要导出这三个设置。数据和凭据目录应放在 Docker 构建上下文之外。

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

容器将凭据以只读方式挂载到 `/run/secrets`。 把验证口令发送到机器人私聊，将显示的所有者数字 ID 填入配置。 每月重置时请设置 `period_start = 0` 和 `period_end = 0`。 仅固定周期使用 Unix 时间。 [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

发送文字问题、照片和语音。安排一条测试提醒，重启 Helper，然后在私聊检查是否送达。需要补充详情时使用 `/remind task and date/time`，查看或取消待发送提醒时使用 `/reminders`。

## 启用私聊话题和历史

在 BotFather 中为机器人启用私聊话题。在主聊天中发送问题、照片或语音消息，即可自动创建话题。点击按钮打开话题并在其中发送后续消息，以使用该话题的历史记录。`/help` 等命令会在当前聊天或话题中回复。每个话题都会验证所有者 ID。关闭话题后，机器人会使用主聊天。 [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · 每个话题按令牌数限制最近七天的记录。设为 0 可关闭记忆。发送 `/status` 查看估计用量。
在所有者私聊中发送 `/image <description>`，生成一张高质量的 1024×1024 JPEG。要编辑照片，请在照片说明中写入 `/edit <changes>`，或用该命令回复同一话题中的照片。在 API 项目中启用图像生成。如果密钥受限，请授予图像生成和编辑端点的访问权限。每条回复显示其预估 OpenAI 费用。主私聊中的置顶消息显示 Helper 的剩余私用预算。

要按参考图生成或编辑照片，可以在说明中写指令，或先发照片再在同一话题中发指令。生成用 `/image`，编辑用 `/edit`。 要保留原始要求和修改意见，请在同一话题中要求从头生成新图。
使用 `/new`、话题按钮，或发送文字和语音请求。 Helper 会搜索最新信息并附上链接。 受限 OpenAI 密钥需允许 Decisions 和 Chat Completions。 对没有说明的照片，请在同一话题内提问。 转发的音频仅在转录送达后删除。 明确的提醒会立即安排。

## 恢复与维护

- 手动处理前，请在 Telegram 核对送达状态不确定的消息。Helper 不会自动重发。待发送的提醒在重启后保留。轮询中断达 24 小时可能导致 Bot API 无法补回部分更新。
- 为保证备份一致性，请先停止容器，将 SQLite 数据库和对应的 `-wal`、`-shm` 文件一并复制到受保护的存储，然后重启。恢复时先停止服务，使用同一批文件，运行 `doctor` 并测试私聊。备份按本地保留策略清理。
- 更换凭据时，用权限为 0600 的文件替换旧文件，再用 `docker compose up -d --force-recreate helper` 重建容器。验证新 OpenAI 密钥后撤销旧密钥。BotFather 可以更换已泄露的机器人令牌。
- 运行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings` 和 `cargo test --locked` 验证 Rust 构建。
