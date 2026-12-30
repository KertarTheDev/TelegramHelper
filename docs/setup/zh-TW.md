# 設定 Helper

[English](../setup.md) · [其他語言](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper 透過 Docker Compose 在持續運作的 Linux 伺服器上執行。請使用可存取 Docker 常駐程式的非 root 帳號，且常駐程式不應重新對應 UID。允許連往 Telegram 與 OpenAI 的對外 HTTPS，無須設定入站網路規則。

## 註冊 Telegram 機器人

1. 開啟 BotFather 並傳送 `/newbot`。選擇顯示名稱與尚未使用、以 bot 結尾的使用者名稱。請先使用獨立的測試機器人。將權杖存入密碼管理器，開啟與機器人的私人對話並傳送 `/start`。 [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. 在測試頻道的討論設定中連結一個群組。在 BotFather 使用 `/setprivacy` 關閉群組隱私模式。將機器人以可傳送訊息的一般成員身分加入。若它在變更設定前已加入，請移除後重新加入。將訪客模式和機器人間通訊保持關閉。 [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## 取得 OpenAI 金鑰

1. 選擇 API 組織並確認可用預算及帳單週期。若使用訂閱提供的 API 點數，請到 ChatGPT **設定 → 帳單**領取權益，再到 API 帳單確認餘額與到期時間。 [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. 建立 **Helper** 專案，並在**成員**中建立名為 `helper-bot` 的服務帳號。儲存畫面顯示的專案金鑰。允許 Responses、Moderation、Audio Transcriptions，以及 `doctor` 所需的模型讀取權限。若可用，啟用 100 美元的強制專案上限。 [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

容器將憑證以唯讀方式掛載到 `/run/secrets`。把驗證碼傳到機器人的私人對話，再將顯示的擁有者數字 ID 填入設定。 每月重設時請設定 `period_start = 0` 與 `period_end = 0`。僅固定週期使用 Unix 時間。 設定 IANA 時區（預設 UTC），並保留 `public_enabled = false`。三項額度均為美分，總計最多 `budget_cents` 美分。若餘額較低，請減少分配。選用的模型欄位請參考範例設定。 [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

傳送文字問題、照片和語音訊息。安排測試提醒，重新啟動 Helper，然後在私人對話中確認送達。用 `/remind task and date/time` 補充資訊，用 `/reminders` 查看或取消待送出的提醒。

## 啟用私人主題和歷史紀錄

在 BotFather 中為機器人啟用私人對話主題。在主對話中傳送問題、照片或語音訊息，即可自動建立主題。點選按鈕開啟主題並在其中傳送後續訊息，以使用該主題的歷史紀錄。`/help` 等指令會在目前的對話或主題中回覆。每個主題都會驗證擁有者 ID。關閉主題時，機器人會使用主對話。 [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

在 `$HELPER_HOME/config.toml` 設定 `private_history_messages = 30`。可填 0–30，0 會停用歷史紀錄。Helper 最多採用同一主題中指定數量的先前訊息，包括文字、語音逐字稿與 Telegram 確認送達的實質回覆。從新處理的訊息開始累積，七天後到期。指令、主動警示和排程提醒通知不計入。主對話有獨立的歷史紀錄。確認的提醒送回原主題，主動的內容管理警示則送往主對話。
在擁有者私人對話中傳送 `/image <description>`，即可產生一張低品質的 1024×1024 JPEG。要編輯照片，可在照片說明中加上 `/edit <changes>`，或用這個指令回覆同一主題中的照片。在 API 專案啟用影像生成，若金鑰受限，也請授權影像生成及編輯端點。每則回覆顯示其估計 OpenAI 費用。主要私人對話中的置頂訊息顯示 Helper 的剩餘私人預算。

要依參考圖生成或編輯照片，可以在說明中寫指令，或先傳照片再於同一主題傳送指令。生成用 `/image`，編輯用 `/edit`。從零生成時請開啟新主題。
使用 `/new`、主題按鈕，或傳送文字和語音要求。Helper 會搜尋最新資訊並附上連結。受限 OpenAI 金鑰須允許 Decisions 和 Chat Completions。若照片沒有說明，請在同一主題中發問。轉傳的音訊僅在逐字稿送達後刪除。明確的提醒會立即安排。每項要求的預設上限為私人 10 美元、公開 0.50 美元。

## 啟用公開討論

1. 停止 Helper 並執行 `docker compose run --rm --no-deps helper discover public`。將驗證碼作為測試頻道貼文發布。指令尋找驗證碼時會消耗更新，請在平常監控前執行，並縮短停機時間。
2. 核對並填入畫面顯示的頻道及群組 ID。設定 `public_enabled = true`，重新執行 `doctor` 並啟動服務。正式使用前，在測試群組確認一般留言、巢狀回覆、僅擁有者核准、來源引用和私人警示。
3. 告知試行參與者關於自動處理的資訊。用 `/pause` 和 `/resume` 控制發布，用 `/review` 查看草稿和標記，用 `/status` 查看處理及送達問題。暫停發布期間仍會進行內容管理。 擁有者的私人對話也會繼續運作。已核准回覆等待恢復發布，除非已到期或原討論串經過編輯。

## 復原與維護

- 手動處理前，先到 Telegram 核對送達情況不明的訊息。Helper 不會自動重送。待送的提醒會在重新啟動後保留。若輪詢中斷 24 小時，Bot API 可能無法補回部分更新。
- 為了備份一致，請先停止容器，將 SQLite 資料庫與對應的 `-wal` 和 `-shm` 檔案一起複製到受保護的儲存空間，再重新啟動。還原前也請停止服務，使用相符的檔案組合，執行 `doctor` 及私人對話測試。依本機保留規則清理備份。
- 更換憑證時，使用權限為 0600 的新檔取代舊檔，再執行 `docker compose up -d --force-recreate helper` 重建容器。確認新 OpenAI 金鑰有效後撤銷舊金鑰。BotFather 可替換已外洩的機器人權杖。
- 執行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings` 和 `cargo test --locked` 驗證 Rust 建置。
