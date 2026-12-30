# Set up Helper

Helper runs in Docker Compose on an always-on Linux host. Use a non-root operator with access to a Docker daemon without UID remapping. Allow outbound HTTPS to Telegram and OpenAI. No inbound network rules are needed.

## Register Telegram

1. Open [BotFather](https://t.me/BotFather) and send `/newbot`. Choose a display name and an available username ending in `bot`. Start with a disposable test bot. Save its token in your password manager, then open its bot DM and send `/start`. [Telegram bot tutorial](https://core.telegram.org/bots/tutorial)
2. For public testing, link a discussion group from the test channel’s Discussion settings. In BotFather, use `/setprivacy` to disable Group Privacy Mode. Add the bot to the linked discussion group as a regular member allowed to send messages. Remove and re-add an existing membership if the privacy setting changed. Leave Guest Mode and bot-to-bot communication off. [Telegram group privacy](https://core.telegram.org/bots/features#privacy-mode)

## Get an OpenAI key

1. Choose an API organization and confirm its available budget and billing period. If using subscription-linked API credits, claim the eligible benefit through ChatGPT **Settings → Billing**, then verify the grant balance and expiry in API billing. [API credit terms](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. In that organization, create a project named **Helper**. In its **Members** settings, create a service account named `helper-bot`. Save the project-scoped key when shown. Permit Responses, Moderation, Audio Transcriptions, and model reads for the doctor command. If available, add a project limit matching your verified budget as an additional safeguard. [OpenAI project and key controls](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Check whether the organization has separately purchased credits or auto-recharge enabled. The Helper ledger controls its own estimated usage as a portion of the subscription grant.

## Provide credentials and start privately

Run in Bash from the project directory. Export these three settings in each new deployment shell. Keep the data and credential directory outside the build context.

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

The container mounts credentials read-only under `/run/secrets`. Paste the discovery challenge into the bot DM, then enter the numeric owner IDs in the config. Set your IANA time zone and keep `public_enabled = false` during testing. Optional model overrides use the field names in the configuration example. [Docker Compose secrets](https://docs.docker.com/compose/how-tos/use-secrets/)

### Budget and upgrade settings

For an existing installation, follow the [Ubuntu upgrade and rollback guide](upgrade-0.2.0.md). Existing installations keep their own configuration. In `$HELPER_HOME/config.toml`, replace the corresponding settings and add any missing ones. Keep your IDs and other settings. Choose the renewal day that matches your grant.

```toml
budget_cents = 10000
private_cents = 5000
public_cents = 3500
classification_cents = 1500
period_start = 0
period_end = 0
reset_day_utc = 1
private_history_messages = 30
```

All amounts are US cents. The three separate allocations must fit within the total. Public work cannot use the private allocation. Helper tracks its own estimated usage and outstanding reservations. Check actual credits and other apps’ usage separately.

Zero timestamps enable automatic monthly renewal at midnight UTC on the configured day (1–28). For a fixed grant, supply Unix timestamps for its start and exclusive end. An expired fixed grant stays paused. A provider credit rejection pauses paid calls for an hour or until renewal, whichever comes first. Use `/status` to check the current period and usage. Rebuild the image and recreate the service after upgrading.

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d --force-recreate helper
docker compose logs --tail=50 helper
```

Send a text question, a photo, and a voice note. Schedule a test reminder, restart Helper, and check delivery in the DM. Use `/remind task and date/time` if clarification is needed, and `/reminders` to list or cancel pending reminders.

## Enable private topics and memory

Enable topics for the bot’s private chats in BotFather. Send a question, photo, or voice message in the main bot chat to start a topic automatically. Use the Open topic button and send follow-up messages there to continue with that topic’s history. Commands such as `/help` reply in the current chat or topic. The owner ID checks apply to every topic. With topics disabled, the bot uses the main chat. [Telegram private-chat topics](https://core.telegram.org/bots/features#topics-in-private-chats)

In `$HELPER_HOME/config.toml`, set `private_history_messages = 30` to change the default window. Allowed values are 0–30 and 0 disables memory. Helper remembers up to that many preceding conversation messages in the same topic, including text, transcripts, photo captions, generated photo markers and confirmed replies such as clarification questions. Each entry retains up to 4,000 characters. Use `/status` in a topic to see the available count and photo availability. Vision and editing use the latest eligible image. Reply directly to choose a different photo in the topic. Web research receives a standalone query without history. History starts with new messages processed by Helper and expires after seven days. Control commands such as `/status`, unsolicited alerts, and scheduled reminder notifications are outside the history window. The main chat has a separate history. Confirmed reminders return to their original topic, while unsolicited moderation alerts go to the main chat.
In the owner DM, send `/image <description>` to generate one low-quality 1024×1024 JPEG. To edit a photo, send it with `/edit <changes>` in its caption or reply to a photo in the same topic with that command. Enable Image generation for the API project and allow access to the Images generation and edit endpoints if the key is restricted. Each reply shows its estimated OpenAI cost. A pinned message in the main private chat shows Helper’s remaining private budget.

To generate from a reference or edit a photo, put the instructions in its caption, or send the photo first and follow up in the same topic. Use `/image` for a new image or `/edit` to change the photo. Start a new topic to generate from scratch.
Use `/new` or the topic buttons, or ask in text or voice. Helper researches current questions before answering with links. Allow Decisions and Chat Completions on restricted OpenAI keys for automatic routing and spoken replies. Ask about an uncaptioned photo in the same topic. Helper replaces voice messages and forwarded audio with transcripts after Telegram confirms delivery. Long transcripts arrive as text files. Direct voice requests also receive an answer. Forwarded recordings are reference material. Long answers arrive in order, with previews for validated research links when Telegram can display them. Clear reminders are scheduled immediately. The per-request caps default to US$10 in private and US$0.50 in public.

## Enable the public discussion

1. Stop Helper and run `docker compose run --rm --no-deps helper discover public`. Publish its challenge as a test channel post. This setup command consumes updates while seeking the challenge, so use it before ordinary monitoring and keep the stopped window short.
2. Verify the displayed channel and group IDs and put them in the config. Set `public_enabled = true`, rerun `doctor`, and start the service. Check ordinary comments, nested replies, owner-only approval, citations, and private flags in the disposable group before using the real channel.
3. Tell the pilot community about automated processing. Use `/pause` and `/resume` for publishing control, `/review` for pending drafts and flags, and `/status` for processing and delivery incidents. Moderation and owner DMs continue while publishing is paused. Previously approved replies stay queued until publishing resumes, subject to expiry or edits to the original thread.

## Recovery and maintenance

- Review a delivery marked uncertain against Telegram before any manual action. Helper does not resend it automatically. Pending reminders survive restart. A polling outage of 24 hours can cause gaps that Telegram cannot backfill through the Bot API.
- For a consistent backup, stop the container, copy the SQLite database and any matching `-wal` and `-shm` files together to restricted storage, then restart. Restore a matched set while stopped and run `doctor` plus a private smoke test. Expire backups according to the local retention policy.
- Rotate a credential by replacing its protected file with mode 0600 and recreating the container using `docker compose up -d --force-recreate helper`. Revoke the old OpenAI key after checking the new key. BotFather can issue a new token for a compromised bot.
- Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` to verify the Rust build.
