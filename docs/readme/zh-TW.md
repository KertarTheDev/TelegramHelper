# TelegramHelper

[English](../../README.md) · [其他語言](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper 是以 Rust 撰寫、可自行架設的 Telegram 機器人。它能協助擁有者查找資料、辨識照片中的物品、將語音訊息整理成筆記，並排定提醒。

## 主要功能

- **擁有者的私人對話。** 你可以提問、傳送照片或錄製語音訊息。需要最新資訊時，機器人可以搜尋網頁並附上來源。機器人會立即排定明確的提醒，若資訊不足則會詢問詳情。

## 快速開始

請在已安裝 Docker Compose 且持續運作的 Linux 伺服器上複製此儲存庫。依照指南透過 BotFather 註冊機器人、建立 OpenAI API 專案金鑰，並設定這兩項憑證。請將憑證存放在 Git 儲存庫之外。

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

先在私人對話中傳送 `/help`，確認機器人會回覆。

[設定指南](../setup/zh-TW.md) · [專案文件](../README.md)
