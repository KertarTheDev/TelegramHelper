# TelegramHelper

[English](../../README.md) · [他の言語](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper は、Rust で書かれたセルフホスト型の Telegram ボットです。情報の調査、写真に写っている物の特定、音声メッセージのメモ化、リマインダーの設定を手伝います。

## できること

- **オーナーとの個別チャット。** 質問や写真、音声メッセージを送れます。最新の情報が必要な場合は、ボットがウェブを検索して出典を示します。内容が明確なリマインダーはすぐに設定し、不足している情報があれば質問します。

## 使い始める

Docker Compose が使える常時稼働の Linux サーバーにリポジトリをクローンします。ガイドに従って BotFather でボットを登録し、OpenAI API のプロジェクトキーを発行して、両方の認証情報を設定してください。認証情報は Git リポジトリの外に保存します。

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

まず個別チャットで `/help` を送信し、返信を確認してください。

[セットアップガイド](../setup/ja.md) · [プロジェクトドキュメント](../README.md)
