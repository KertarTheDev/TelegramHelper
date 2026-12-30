# Helper のセットアップ

[English](../setup.md) · [他の言語](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper は常時稼働の Linux サーバーで Docker Compose を使って動作します。UID の再マッピングを行わない Docker デーモンにアクセスできる非 root アカウントを使用します。Telegram と OpenAI への送信 HTTPS を許可してください。受信側のネットワーク規則は不要です。

## Telegram ボットの登録

1. BotFather を開いて `/newbot` を送信します。表示名と、末尾が bot の未使用ユーザー名を選びます。まずは専用のテスト用ボットで始めてください。トークンをパスワードマネージャーに保存し、ボットとの個別チャットを開いて `/start` を送信します。 [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. テストチャンネルのディスカッション設定からグループを関連付けます。BotFather で `/setprivacy` を使い、グループのプライバシーモードをオフにします。発言できる一般メンバーとしてボットを追加します。設定変更時にすでに参加していた場合は、いったん削除して追加し直してください。ゲストモードとボット間通信はオフのままにします。 [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI キーの取得

1. API 組織を選択し、予算と請求期間を確認します。サブスクリプションの API クレジットを利用する場合は、ChatGPT の **設定 → 請求** から特典を受け取り、API の請求設定で残高と有効期限を確認します。 [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** プロジェクトを作成し、**メンバー**からサービスアカウント `helper-bot` を作ります。表示されたプロジェクトキーを保存します。Responses、Moderation、Audio Transcriptions と、`doctor` が使うモデルの読み取りを許可します。利用できる場合は強制適用される 100 米ドルのプロジェクト上限を設定します。 [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

コンテナは認証情報を `/run/secrets` に読み取り専用でマウントします。表示された確認コードをボットとの個別チャットに送り、表示されたオーナーの数値 ID を設定に入力します。 毎月更新するには `period_start = 0` と `period_end = 0` を設定します。Unix 時刻は固定期間にのみ使います。 IANA タイムゾーン（既定は UTC）を設定し、`public_enabled = false` のままにします。3 つの上限は米セントで、合計は最大 `budget_cents` です。残高が少なければ減らしてください。任意のモデル設定項目は設定例にあります。 [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

テキストの質問、写真、音声メッセージを送ります。テスト用リマインダーを設定し、Helper を再起動して個別チャットで受信を確認します。内容の補足には `/remind task and date/time`、保留中の確認と取り消しには `/reminders` を使います。

## 個別チャットのトピックと履歴を有効にする

BotFather でボットの個別チャットのトピックを有効にします。メインチャットで質問、写真、音声メッセージを送ると、トピックが自動で作成されます。ボタンでトピックを開き、その中で続けてメッセージを送ると、同じトピックの履歴が使われます。`/help` などのコマンドへの返答は、現在のチャットまたはトピックに届きます。所有者 ID は各トピックで確認されます。トピックが無効なら、ボットはメインチャットを使います。 [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

`$HELPER_HOME/config.toml` で `private_history_messages = 30` を指定します。0〜30 の範囲で設定でき、0 で無効になります。同じトピックの直前の会話をこの件数まで使います。対象はテキスト、音声の文字起こし、Telegram が配信を確認した実質的な返信です。履歴は新たに処理したメッセージから始まり、7 日で期限切れになります。コマンド、自動通知、予約リマインダーの通知は対象外です。メインチャットの履歴は独立しています。確認済みリマインダーは元のトピック、自動のモデレーション通知はメインチャットに届きます。
所有者との個別チャットで `/image <description>` を送ると、低画質の 1024×1024 JPEG が 1 枚生成されます。写真を編集するには、キャプションに `/edit <changes>` を付けるか、同じトピック内の写真にこのコマンドで返信します。API プロジェクトで画像生成を有効にし、制限付きキーでは画像生成と編集のエンドポイントを許可します。各返信に OpenAI の概算費用が表示されます。メインの個別チャットに固定されたメッセージに Helper の個人用予算残額が表示されます。

参考画像から新規生成する場合も写真を編集する場合も、キャプションに指示を書くか、写真を送ってから同じトピックで指示します。新規生成は `/image`、編集は `/edit` を使います。参考画像なしで生成するには新しいトピックを開きます。
`/new`、トピックのボタン、またはテキストや音声で依頼します。Helper は最新情報を調べ、リンク付きで返答します。制限付きキーでは Decisions と Chat Completions を許可してください。キャプションのない写真については同じトピックで質問します。転送された音声は文字起こしの配信後に削除されます。明確なリマインダーはすぐに設定されます。依頼ごとの既定上限は個別が 10 米ドル、公開が 0.50 米ドルです。

## 公開ディスカッションを有効にする

1. Helper を停止して `docker compose run --rm --no-deps helper discover public` を実行します。表示された検証コードをテストチャンネルの投稿として公開します。コードを探す間に更新を消費するので、通常の監視を開始する前に実行し、停止時間を短くしてください。
2. 表示されたチャンネルとグループの ID を確認し、設定に入力します。`public_enabled = true` に設定し、`doctor` を再実行してサービスを開始します。実際のチャンネルを使う前に、テストグループで通常コメント、入れ子の返信、オーナーのみの承認、引用、個別通知を確認します。
3. パイロット参加者に自動処理を知らせます。公開の制御には `/pause` と `/resume`、下書きと報告の確認には `/review`、処理や配信の障害の確認には `/status` を使います。公開を一時停止してもモデレーションは続きます。 オーナーの個別チャットも使えます。承認済みの返信は期限切れになったり元のスレッドが編集されたりしない限り、公開再開まで待機します。

## 復旧と保守

- 配信が不明なメッセージは手動操作の前に Telegram で確認してください。Helper は自動再送しません。保留中のリマインダーは再起動後も残ります。ポーリングが 24 時間途切れると、Bot API から復元できない更新が発生する可能性があります。
- バックアップではコンテナを停止し、SQLite データベースと対応する `-wal`、`-shm` ファイルを保護された場所にまとめてコピーし、再起動します。復元時も停止して同じ組み合わせのファイルを戻し、`doctor` と個別チャットを確認します。保存期限はローカルの保持方針に従います。
- 認証情報を変更するには権限 0600 のファイルを置き換え、`docker compose up -d --force-recreate helper` でコンテナを作り直します。新しい OpenAI キーを確認してから古いキーを無効にします。漏えいしたボットのトークンは BotFather で再発行できます。
- `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked` を実行して Rust のビルドを検証します。
