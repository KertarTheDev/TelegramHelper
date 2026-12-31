# Set up Helper

Helper runs in Docker Compose on an always-on Linux host. Use a non-root operator with access to a Docker daemon without UID remapping. Allow outbound HTTPS to Telegram and OpenAI. No inbound network rules are needed.

## Register Telegram

1. Open [BotFather](https://t.me/BotFather) and send `/newbot`. Choose a display name and an available username ending in `bot`. Start with a disposable test bot. Save its token in your password manager, then open its bot DM and send `/start`. [Telegram bot tutorial](https://core.telegram.org/bots/tutorial)

## Get an OpenAI key

1. Choose an API organization and confirm its available budget and billing period. If using subscription-linked API credits, claim the eligible benefit through ChatGPT **Settings → Billing**, then verify the grant balance and expiry in API billing. [API credit terms](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. In that organization, create a project named **Helper**. In its **Members** settings, create a service account named `helper-bot`. Save the project-scoped key when shown. Permit Responses (including input token counting), Audio Transcriptions, and model reads for the doctor command. If available, add a project limit matching your verified budget as an additional safeguard. [OpenAI project and key controls](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

The container mounts credentials read-only under `/run/secrets`. Paste the discovery challenge into the bot DM, then enter the numeric owner IDs in the config. Set your IANA time zone. Optional model overrides use the field names in the configuration example. [Docker Compose secrets](https://docs.docker.com/compose/how-tos/use-secrets/)

### Budget and upgrade settings

For existing installations, follow the [upgrade guide](upgrade.md). Keep the current configuration when upgrading from 0.3.0, 0.4.0, 0.5.0, 0.6.0, 0.6.1 or 0.7.0 to 0.7.1. For a new installation, edit the matching keys in `$HELPER_HOME/config.toml` and use the renewal day for your grant.

```toml
budget_cents = 10000
private_cents = 5000
private_request_cents = 1000
period_start = 0
period_end = 0
reset_day_utc = 1
private_history_tokens = 1050000
```

All amounts are US cents. Helper enforces both its own allocation and the overall cap, including recorded usage and outstanding reservations. It cannot see spending by other applications. Check your actual balance separately.

Zero timestamps enable automatic monthly renewal at midnight UTC on the configured day (1–28). For a fixed grant, supply Unix timestamps for its start and exclusive end. An expired fixed grant stays paused. A provider credit rejection pauses paid calls for an hour or until renewal, whichever comes first. Use `/status` to check the current period and usage. Rebuild the image and recreate the service after upgrading.

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d --force-recreate helper
docker compose logs --tail=50 helper
```

Send a text question, a photo, and a voice note. Schedule a test reminder, restart Helper, and check delivery in the DM. Try `/remind Water the fern in 5 hours`. The countdown starts when you send the Telegram message and runs for five elapsed hours, even across a daylight-saving change. You don’t need to specify a time zone. The receipt shows the due time in your configured zone. For a clock time such as “tomorrow at 09:00”, Helper uses `timezone` unless you specify another zone. Use `/reminders` to list or cancel pending reminders.

## Enable private topics and memory

Enable topics for the bot’s private chats in BotFather. Send a question, photo, or voice message in the main bot chat to start a topic automatically. Use the Open topic button and send follow-up messages there to continue with that topic’s history. Commands such as `/help` reply in the current chat or topic. The owner ID checks apply to every topic. With topics disabled, the bot uses the main chat. [Telegram private-chat topics](https://core.telegram.org/bots/features#topics-in-private-chats)

## Models and topic context

Edit `$HELPER_HOME/config.toml` to change the settings below. See [config.example.toml](../config.example.toml) for the complete configuration. Existing explicit settings override defaults. A legacy zero message count disables memory. Positive counts are replaced by the token limit.

| Setting | Default | Use |
| --- | --- | --- |
| `private_model` | `gpt-6.3-astra` | Answers |
| `intent_model`, `extract_model` | `gpt-6-luna` | Routing, notes and reminders |
| `vision_model`, `context_model` | `gpt-6.3-astra` | Photo analysis and image briefs |
| `research_model` | `gpt-6.3-astra` | Research lead, specialists, hosted web search and review |
| `routine_effort` | `low` | Routing, notes and reminders |
| `reasoning_effort` | `medium` | Answers, ordinary research, specialists, hosted searches, photo analysis and image briefs |
| `complex_research_effort` | `high` | Lead researcher and independent review on complex requests |
| `research_parallelism` | `3` | Maximum simultaneous specialist investigations per request |
| `image_model`, `image_quality` | `gpt-image-2.6-sunburst`, `high` | Image generation and editing |
| `decisions_enabled` | `false` | Optional Luna routing shortcut on short inputs |

Reasoning effort and image quality are independent. Each accepts `low`, `medium`, `high`, `xhigh` or `max` with the default models. Higher settings can take longer and spend more. Speech uses GPT-Audio-1.5 with Alloy and transcription uses GPT-Transcribe.

Set `private_history_tokens` between 0 (off) and 1050000 (default). [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) accepts up to 922,000 input tokens. Helper leaves space for the current request, instructions and photos. With the default models and US$10 available, a text follow-up can include up to 584,944 history tokens. Photos, a smaller remaining allocation or large new inputs can reduce this. Long-context prices apply above 272,000 input tokens per call. Monthly allocations and per-request limits still apply.

Use `/status` in the topic to see the estimated tokens, effective limit, message count and photo availability. Helper retains the newest complete messages for up to seven days, including transcripts, forwarded references, photo captions, generated image briefs and confirmed replies. Each split answer contributes its actual text. Links have no separate history quota. Helper splits the first four messages by source for previews, then groups further cited paragraphs by length. Vision and editing can use the latest eligible photo or an explicit reply to a same-topic photo. Web research receives a standalone query without the conversation. Control commands, alerts and scheduled notifications stay outside the window.

## Prompt caching

Helper sends the topic’s messages in chronological order and appends your new question. OpenAI can reuse the matching beginning of a conversation or an investigation. Each research specialist keeps its own history and shares the same API key. Changing models, trimming old messages or compacting a long investigation can reduce reuse. The seven-day topic history remains available in SQLite independently of the prompt cache.

The optional `prompt_cache_ttl` setting defaults to `"30m"`. Choose `"12h"` if you often return to long topics several hours later. The longer lifetime costs more to write. Both settings apply to eligible reusable requests. For one-off calls such as independent reviews, or if a cache write would exceed the budget, Helper can skip writes. The [OpenAI prompt caching guide](https://developers.openai.com/api/docs/guides/prompt-caching/) explains eligibility and minimum lifetimes.

Use `/status` to see how many input tokens were reused and written across all topics and research workers in the current budget period. The percentage is the share of metered Responses input tokens reused. Net savings compare the estimated input charges with ordinary uncached pricing, including the cost of writes. A topic you visit only once can add cost. Statistics begin with the upgrade and older ledger entries stay unchanged. No configuration migration is required.

## Research and follow-ups

Ask normally, use the Research button, or send `/research` followed by a question. For example, ask “Plan a morning in London for two adults on 2027-02-12. Check official opening times, avoid taxis and keep admissions under £100.” In the same topic, ask “Move it to the following Friday and finish by noon.” A tool-free routing call resolves relevant details, including dates and changes, before a web search. Helper asks for essential missing information when needed. With memory enabled, a follow-up can also use the last research job’s evidence from the same topic for up to 24 hours as leads for fresh searches.

Simple questions go straight to search. For complex questions the lead researcher can assign independent questions to specialists. Each has a separate context and can search repeatedly. For example, when comparing laptops, one specialist might check exact model variants while others compare seller offers and warranty exclusions. The lead sees cited findings, alternatives, reasons for rejecting options and gaps. It can reopen an investigation during the request, check sources itself and ask new questions. A separate review checks the answer against the evidence.

Set `research_parallelism = 1` to run investigations sequentially. Larger batches run in groups. This setting controls simultaneous work only. All specialists share one request budget with the lead and reviewer. With limited funds the lead can search directly. Use `/status` to see the model, effort and concurrency settings.

Longer requests show a temporary progress draft in the topic. It lists the stage, assignments, lookups and evidence count. Research continues if the Telegram client cannot display drafts. No fixed deadline, source count or turn count ends a research job. The configured per-request and monthly allocations still apply. Helper reserves funds before each call and leaves room to write up results, so it can finish before spending the full amount. If a further lookup no longer fits, the specialist reports its existing evidence and flags any gaps for the lead. A follow-up message starts a separate request with its own spending cap.

Check exact prices, availability and changing schedules on the linked sites before booking. A partial result identifies a problem with an investigation, its citations, synthesis or review. Helper keeps usable findings from other investigations. Existing v0.3.0 configurations pick up `complex_research_effort` and `research_parallelism` automatically. No database or configuration migration is needed for this change.

## Telegram shortcuts

Tap **Menu** beside the input field for the ten commands, even when Telegram
hides the reply keyboard. Selecting `/research` asks what to investigate.
Sending `/research <question>` starts research directly. You can still type
or speak normally.

On startup Helper checks the owner DM and synchronizes its command list and
Menu button in the background. It replaces any existing language-independent
commands or custom Web App button for that chat. Bot-wide defaults and
language-specific lists are unchanged. No BotFather changes are required.
Look for `Telegram owner menu ready` in the logs. If Telegram still shows the
previous list, reopen the chat or restart the Telegram app.

Helper sends a persistent ten-button keyboard with `/start`, new topics and
ordinary answers. When upgrading an existing chat with a delivered budget
panel, Helper sends one silent message to install the keyboard. Telegram
controls when it appears. Hide the typing keyboard or tap the keyboard icon
beside the message box. Use `/menu` or `/help` to restore missing shortcuts.

Tapping a reply keyboard shortcut sends its exact label as a message. Typing the same label
including the icon also activates it. Forwarded labels remain references.
Old inline shortcuts still work. Reminder cancellation buttons stay under
the relevant messages.
**📊 Status** shows the current topic's context at the time of the tap.
**📋 Reminders** shows upcoming reminders across topics.

Reply directly to the shortcut prompt in the same topic to choose a mode.
For example, reply to **📷 Analyze photo** with a photo alone for a description,
or include a specific question in the caption. Reply to **🎙️ Transcribe**
with a voice message for a transcript only. Reply to **📝 Make a note** with
text or a voice message to get a concise note.

Dismiss Telegram's reply bar to ask an unrelated question. A shortcut
never changes how later standalone messages are routed. Prompt replies
work while the delivery record is retained (up to 30 days). Older photos
and messages still follow the seven-day topic history rules.

## Image and voice requests

In the owner DM, send `/image <description>` to generate one 1024×1024 JPEG at the configured quality. To edit a photo, send it with `/edit <changes>` in its caption or reply to a photo in the same topic with that command. Enable Image generation for the API project and allow access to the Images generation and edit endpoints if the key is restricted. Each reply shows its estimated OpenAI cost. A pinned message in the main private chat shows Helper’s remaining private budget.

To generate from a reference or edit a photo, put the instructions in its caption, or send the photo first and follow up in the same topic. Use `/image` for a new image or `/edit` to change the photo. To keep the subject and your feedback but discard the previous image, say “Start over from scratch with my corrections” in the same topic. Start a new topic for an unrelated task.
Use `/new` or the topic buttons, or ask in text or voice. Helper researches current questions before answering with links. Allow Chat Completions for spoken replies. Decisions access is only needed for the optional routing shortcut. Ask about an uncaptioned photo in the same topic. Helper replaces voice messages and forwarded audio with transcripts after Telegram confirms delivery. Long transcripts arrive as text files. Direct voice requests also receive an answer. Forwarded recordings are reference material. Long answers arrive in order, with previews for validated research links when Telegram can display them. Clear reminders are scheduled immediately.

## Recovery and maintenance

- Review a delivery marked uncertain against Telegram before any manual action. Helper does not resend it automatically. Pending reminders survive restart. A polling outage of 24 hours can cause gaps that Telegram cannot backfill through the Bot API.
- For a consistent backup, stop the container, copy the SQLite database and any matching `-wal` and `-shm` files together to restricted storage, then restart. Restore a matched set while stopped and run `doctor` plus a private smoke test. Expire backups according to the local retention policy.
- Rotate a credential by replacing its protected file with mode 0600 and recreating the container using `docker compose up -d --force-recreate helper`. Revoke the old OpenAI key after checking the new key. BotFather can issue a new token for a compromised bot.
- Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` to verify the Rust build.
