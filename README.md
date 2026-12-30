# TelegramHelper

[Read this in another language](#languages)

TelegramHelper is a self-hosted Telegram bot written in Rust. It helps the owner
research questions, identify objects in photos, turn voice messages into notes,
and schedule reminders. It accepts requests only from the configured owner
in the bot’s private chat.

## What it does

Ask a question, send a photo or record a voice note. Helper checks current
information with web search and cites its sources. It schedules clear reminders
immediately and asks about missing details. It deletes a voice message only
after Telegram confirms delivery of the transcript.

## Private conversations

Continue in the same topic to keep the last seven days of conversation within
a token budget. Use `/status` to see the estimated history, available photo,
model and reasoning effort. Reply to a photo to select it for analysis or
editing. Use `/edit` to change it. To keep the brief and corrections while
discarding an edit, ask for a fresh image from scratch in that topic.

Research, answers, photo analysis and image briefs use GPT-6.3 Astra with
medium reasoning. Routing, notes and reminders use GPT-6 Luna with low effort.
Image generation and editing use GPT-Image-2.6 Sunburst at high quality. See the
[model and memory settings](docs/setup.md#models-and-topic-context) to change them.

Long answers are split into ordered messages. Research answers include clickable
citations and request Telegram previews for verified links. Forwarded recordings
are transcribed as reference material. Direct voice requests also get an answer.
Long transcripts arrive as text files.

## Upgrading

Follow the [Ubuntu upgrade and rollback guide](docs/upgrade.md). The
`migrate-config` command prepares a new file with the current model defaults
while preserving your IDs, time zone, renewal settings and budget caps. Review
it and back up SQLite before switching. New installations default to a US$50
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
