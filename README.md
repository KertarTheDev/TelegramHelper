# TelegramHelper

[Read this in another language](#languages)

TelegramHelper is a self-hosted Telegram bot written in Rust. It helps the owner
research questions, identify objects in photos, turn voice messages into notes,
and schedule reminders. It can also draft replies and flag comments
in a public channel’s linked discussion group.

## What it does

- **Owner’s DM.** Ask a question, send a photo, or record a voice note. The bot
  can search the web and cite sources when current information is needed. It
  schedules clear reminders immediately and asks about missing details. Voice
  messages are deleted after Telegram confirms transcript delivery. Use
  `/status` to check the topic’s memory window and remaining private budget.
- **Public discussion.** The bot drafts short answers in the language of the comment.
  Every public reply requires the owner’s approval. Moderation alerts go to the
  owner privately.

## Private conversations

Start a topic and send follow-ups there. Helper uses up to 30 previous messages
from the last seven days by default. Reply to a photo to select it for analysis
or editing. Use `/image` to generate an image and `/edit` to change one.

Long answers are split into ordered messages. Research answers include clickable
citations and request Telegram previews for verified links. Forwarded recordings
are transcribed as reference material. Direct voice requests also get an answer.
Long transcripts arrive as text files.

## Upgrading to 0.2.0

Follow the [Ubuntu upgrade and rollback guide](docs/upgrade-0.2.0.md). Review the [budget and history settings](docs/setup.md#budget-and-upgrade-settings)
before restarting. Existing fixed grant dates stay in effect. For monthly renewal,
set both timestamps to zero and select your UTC renewal day. The new defaults
allocate US$50 of US$100 per month to private work and keep up to 30 previous
messages per topic.

## Get started

Clone the repository on an always-on Linux host with Docker Compose. Follow the
setup guide to register the bot with BotFather, create an OpenAI API project key,
and supply both credentials. Keep the credentials outside the Git checkout.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Start with the private DM and send `/help` to verify that it responds. You can
enable the linked public discussion later. The bot uses Telegram long polling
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
