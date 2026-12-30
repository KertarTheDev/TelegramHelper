# 設定 Helper

[English](../setup.md) · [其他語言](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper 透過 Docker Compose 在持續運作的 Linux 伺服器上執行。請使用可存取 Docker 常駐程式的非 root 帳號，且常駐程式不應重新對應 UID。允許連往 Telegram 與 OpenAI 的對外 HTTPS，無須設定入站網路規則。

## 註冊 Telegram 機器人

1. 開啟 BotFather 並傳送 `/newbot`。選擇顯示名稱與尚未使用、以 bot 結尾的使用者名稱。請先使用獨立的測試機器人。將權杖存入密碼管理器，開啟與機器人的私人對話並傳送 `/start`。 [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## 取得 OpenAI 金鑰

1. 選擇 API 組織並確認可用預算及帳單週期。若使用訂閱提供的 API 點數，請到 ChatGPT **設定 → 帳單**領取權益，再到 API 帳單確認餘額與到期時間。 [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. 建立 **Helper** 專案，並在**成員**中建立名為 `helper-bot` 的服務帳號。儲存畫面顯示的專案金鑰。允許 Responses、Audio Transcriptions，以及 `doctor` 所需的模型讀取權限。若可用，啟用 100 美元的強制專案上限。 [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. 檢查組織是否另購 API 點數或啟用自動加值。Helper 記錄自己的預估用量，並按分配給它的點數核算。

## 提供憑證並啟動私人對話

在專案目錄使用 Bash 執行。每次開新的部署終端機，都要匯出這三個設定。資料和憑證目錄放在 Docker 建置內容之外。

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

容器將憑證以唯讀方式掛載到 `/run/secrets`。 把驗證碼傳到機器人的私人對話，再將顯示的擁有者數字 ID 填入設定。 每月重設時請設定 `period_start = 0` 與 `period_end = 0`。 僅固定週期使用 Unix 時間。 [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

傳送文字問題、照片和語音訊息。安排測試提醒，重新啟動 Helper，然後在私人對話中確認送達。用 `/remind task and date/time` 補充資訊，用 `/reminders` 查看或取消待送出的提醒。

## 啟用私人主題和歷史紀錄

在 BotFather 中為機器人啟用私人對話主題。在主對話中傳送問題、照片或語音訊息，即可自動建立主題。點選按鈕開啟主題並在其中傳送後續訊息，以使用該主題的歷史紀錄。`/help` 等指令會在目前的對話或主題中回覆。每個主題都會驗證擁有者 ID。關閉主題時，機器人會使用主對話。 [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · 每個主題依權杖數限制最近七天的紀錄。設為 0 可關閉記憶。傳送 `/status` 查看預估用量。
在擁有者私人對話中傳送 `/image <description>`，即可產生一張高品質的 1024×1024 JPEG。要編輯照片，可在照片說明中加上 `/edit <changes>`，或用這個指令回覆同一主題中的照片。在 API 專案啟用影像生成，若金鑰受限，也請授權影像生成及編輯端點。每則回覆顯示其估計 OpenAI 費用。主要私人對話中的置頂訊息顯示 Helper 的剩餘私人預算。

要依參考圖生成或編輯照片，可以在說明中寫指令，或先傳照片再於同一主題傳送指令。生成用 `/image`，編輯用 `/edit`。 若要保留原始要求和修改意見，請在同一主題中要求從頭產生新圖。
使用 `/new`、主題按鈕，或傳送文字和語音要求。 Helper 會搜尋最新資訊並附上連結。 受限 OpenAI 金鑰須允許 Decisions 和 Chat Completions。 若照片沒有說明，請在同一主題中發問。 轉傳的音訊僅在逐字稿送達後刪除。 明確的提醒會立即安排。

## 復原與維護

- 手動處理前，先到 Telegram 核對送達情況不明的訊息。Helper 不會自動重送。待送的提醒會在重新啟動後保留。若輪詢中斷 24 小時，Bot API 可能無法補回部分更新。
- 為了備份一致，請先停止容器，將 SQLite 資料庫與對應的 `-wal` 和 `-shm` 檔案一起複製到受保護的儲存空間，再重新啟動。還原前也請停止服務，使用相符的檔案組合，執行 `doctor` 及私人對話測試。依本機保留規則清理備份。
- 更換憑證時，使用權限為 0600 的新檔取代舊檔，再執行 `docker compose up -d --force-recreate helper` 重建容器。確認新 OpenAI 金鑰有效後撤銷舊金鑰。BotFather 可替換已外洩的機器人權杖。
- 執行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings` 和 `cargo test --locked` 驗證 Rust 建置。
