# TelegramHelper

[Read this in another language](#languages)

TelegramHelper is a self-hosted Telegram bot written in Rust. It helps the owner
research questions, identify objects in photos, turn voice messages into notes,
and schedule confirmed reminders. It can also draft replies and flag comments
in a public channel’s linked discussion group.

## What it does

- **Owner’s DM.** Ask a question, send a photo, or record a voice note. The bot
  can search the web and cite sources when current information is needed. It
  asks you to confirm a reminder before scheduling it.
- **Public discussion.** The bot drafts short answers in Russian or English.
  Every public reply requires the owner’s approval. Moderation alerts go to the
  owner privately.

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

The translations cover the project overview and getting started. The detailed
setup guide is in English.
