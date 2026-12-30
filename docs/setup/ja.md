# Helper のセットアップ

[English](../setup.md) · [他の言語](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper は常時稼働の Linux サーバーで Docker Compose を使って動作します。UID の再マッピングを行わない Docker デーモンにアクセスできる非 root アカウントを使用します。Telegram と OpenAI への送信 HTTPS を許可してください。受信側のネットワーク規則は不要です。

## Telegram ボットの登録

1. BotFather を開いて `/newbot` を送信します。表示名と、末尾が bot の未使用ユーザー名を選びます。まずは専用のテスト用ボットで始めてください。トークンをパスワードマネージャーに保存し、ボットとの個別チャットを開いて `/start` を送信します。 [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## OpenAI キーの取得

1. API 組織を選択し、予算と請求期間を確認します。サブスクリプションの API クレジットを利用する場合は、ChatGPT の **設定 → 請求** から特典を受け取り、API の請求設定で残高と有効期限を確認します。 [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** プロジェクトを作成し、**メンバー**からサービスアカウント `helper-bot` を作ります。表示されたプロジェクトキーを保存します。Responses、Audio Transcriptions と、`doctor` が使うモデルの読み取りを許可します。利用できる場合は強制適用される 100 米ドルのプロジェクト上限を設定します。 [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. 別途購入したクレジットや自動チャージの有無を確認します。Helper は割り当てられたクレジット枠に対し、推定使用額を計上します。

## 認証情報を設定して個別チャットを始める

プロジェクトディレクトリで Bash を使い、次のコマンドを実行します。新しいデプロイ用シェルごとに 3 つの設定をエクスポートしてください。データと認証情報はビルドコンテキストの外に置きます。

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

コンテナは認証情報を `/run/secrets` に読み取り専用でマウントします。 表示された確認コードをボットとの個別チャットに送り、表示されたオーナーの数値 ID を設定に入力します。 毎月更新するには `period_start = 0` と `period_end = 0` を設定します。 Unix 時刻は固定期間にのみ使います。 [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

テキストの質問、写真、音声メッセージを送ります。テスト用リマインダーを設定し、Helper を再起動して個別チャットで受信を確認します。内容の補足には `/remind task and date/time`、保留中の確認と取り消しには `/reminders` を使います。

## 個別チャットのトピックと履歴を有効にする

BotFather でボットの個別チャットのトピックを有効にします。メインチャットで質問、写真、音声メッセージを送ると、トピックが自動で作成されます。ボタンでトピックを開き、その中で続けてメッセージを送ると、同じトピックの履歴が使われます。`/help` などのコマンドへの返答は、現在のチャットまたはトピックに届きます。所有者 ID は各トピックで確認されます。トピックが無効なら、ボットはメインチャットを使います。 [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · トピックごとに過去7日間の履歴をトークン数で制限します。0 で無効になります。`/status` で推定使用量を確認できます。
所有者との個別チャットで `/image <description>` を送ると、高画質の 1024×1024 JPEG が 1 枚生成されます。写真を編集するには、キャプションに `/edit <changes>` を付けるか、同じトピック内の写真にこのコマンドで返信します。API プロジェクトで画像生成を有効にし、制限付きキーでは画像生成と編集のエンドポイントを許可します。各返信に OpenAI の概算費用が表示されます。メインの個別チャットに固定されたメッセージに Helper の個人用予算残額が表示されます。

参考画像から新規生成する場合も写真を編集する場合も、キャプションに指示を書くか、写真を送ってから同じトピックで指示します。新規生成は `/image`、編集は `/edit` を使います。 題材と修正内容を引き継ぐには、同じトピックで最初から描き直すよう依頼します。
`/new`、トピックのボタン、またはテキストや音声で依頼します。 Helper は最新情報を調べ、リンク付きで返答します。 制限付きキーでは Decisions と Chat Completions を許可してください。 キャプションのない写真については同じトピックで質問します。 転送された音声は文字起こしの配信後に削除されます。 明確なリマインダーはすぐに設定されます。

## 復旧と保守

- 配信が不明なメッセージは手動操作の前に Telegram で確認してください。Helper は自動再送しません。保留中のリマインダーは再起動後も残ります。ポーリングが 24 時間途切れると、Bot API から復元できない更新が発生する可能性があります。
- バックアップではコンテナを停止し、SQLite データベースと対応する `-wal`、`-shm` ファイルを保護された場所にまとめてコピーし、再起動します。復元時も停止して同じ組み合わせのファイルを戻し、`doctor` と個別チャットを確認します。保存期限はローカルの保持方針に従います。
- 認証情報を変更するには権限 0600 のファイルを置き換え、`docker compose up -d --force-recreate helper` でコンテナを作り直します。新しい OpenAI キーを確認してから古いキーを無効にします。漏えいしたボットのトークンは BotFather で再発行できます。
- `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked` を実行して Rust のビルドを検証します。
