# TelegramHelper

[Read this in another language](#languages)

TelegramHelper is a self-hosted Telegram bot written in Rust. It helps the owner
research questions, identify objects in photos, turn voice messages into notes,
and schedule reminders. It accepts requests only from the configured owner
in the bot’s private chat.

## What it does

Ask a question, send a photo or record a voice note. Helper checks current
information with web search and cites its sources. It schedules clear reminders
immediately and asks about missing details. “In five hours” counts from the
Telegram message timestamp, even across clock changes. It deletes a voice message only
after Telegram confirms delivery of the transcript.

## Telegram shortcuts

Type or speak naturally, or tap **Menu** beside Telegram’s message box.
The owner’s private chat has ten shortcuts. The same options appear on
the reply keyboard when Telegram shows it.

| | |
| --- | --- |
| 🔎 Research | 📷 Analyze photo |
| 🎨 Create image | 🖌️ Edit photo |
| 📝 Make a note | 🎙️ Transcribe |
| ⏰ Set reminder | 📋 Reminders |
| 📊 Status | 💬 New topic |

Choosing a Menu item sends a command. For example, **🎨 Create image** sends
`/image` and prompts for a description. You can also send `/image a blue boat`
directly. Reply to a prompt in the same topic, or dismiss the reply to continue
chatting. Use `/menu` to restore the reply keyboard.
Choose **🎙️ Transcribe** to get just the text of a voice message.

## Private conversations

Continue in the same topic to keep the last seven days of conversation within
a token budget. Use `/status` to see the estimated history, available photo,
model and reasoning effort. You can also check how many input tokens Helper
reused and whether [prompt caching](docs/setup.md#prompt-caching) saved money
after write costs. Reply to a photo to select it for analysis or
editing. Use `/edit` to change it. To keep the brief and corrections while
discarding an edit, ask for a fresh image from scratch in that topic.

Research, answers, photo analysis and image briefs use GPT-6.3 Astra with
medium reasoning by default. Complex research uses high effort for planning,
reasoning and review. Routing, notes and reminders use GPT-6 Luna with low effort.
Image generation and editing use GPT-Image-2.6 Sunburst at high quality. See the
[model and memory settings](docs/setup.md#models-and-topic-context) to change them.

Use `/research` or ask in your own words. For a complex question, Helper can
investigate several parts in parallel. For example, it can check competing
products, compare delivered prices and revisit a seller’s warranty terms.
The lead researcher compares cited findings, explains trade-offs and flags
gaps. A separate review checks the answer against the evidence. Helper shows
progress in the topic and carries relevant constraints into follow-ups.
[Research settings](docs/setup.md#research-and-follow-ups) control concurrency
and spending across the whole request.

Long answers are split into ordered messages. Research answers include clickable
citations and request Telegram previews for verified links. Forwarded recordings
are transcribed as reference material. Direct voice requests also get an answer.
Long transcripts arrive as text files.

## Upgrading

Follow the [Ubuntu upgrade and rollback guide](docs/upgrade.md). When upgrading
from 0.3.0, 0.4.0, 0.5.0, 0.6.0, 0.6.1 or 0.7.0 to 0.7.1, keep the existing configuration and database. Earlier
installations can use `migrate-config` to prepare a candidate configuration.
Back up SQLite before switching. New installations default to a US$50
Helper allowance within a US$100 monthly total.

## Get started

Clone the repository on an always-on Linux host with Docker Compose. Follow the
setup guide to register the bot with BotFather, create an OpenAI API project key,
and supply both credentials. Keep the credentials outside the Git checkout.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Send `/help` in the bot DM to verify that it responds. The bot uses Telegram long polling
and needs no inbound ports.

[Setup guide](docs/setup.md) · [Project documentation](docs/README.md)

## Bot avatar

<img src="assets/helper-avatar.png" width="144" alt="Smiling robot with twin antennas and coral shoulders">

Save the [full-size PNG](https://raw.githubusercontent.com/KertarTheDev/TelegramHelper/main/assets/helper-avatar.png)
and use `/setuserpic` in BotFather to upload it to your bot profile.

## Languages

[العربية](docs/readme/ar.md) · [বাংলা](docs/readme/bn.md) ·
[Deutsch](docs/readme/de.md) · [Español](docs/readme/es.md) ·
[Français](docs/readme/fr.md) · [हिन्दी](docs/readme/hi.md) ·
[Bahasa Indonesia](docs/readme/id.md) · [Italiano](docs/readme/it.md) ·
[日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) ·
[Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) ·
[Türkçe](docs/readme/tr.md) · [اردو](docs/readme/ur.md) ·
[Tiếng Việt](docs/readme/vi.md) · [简体中文](docs/readme/zh-CN.md) ·
[繁體中文](docs/readme/zh-TW.md)

Each language includes an overview and setup guide. The detailed Ubuntu upgrade guide is in English.
