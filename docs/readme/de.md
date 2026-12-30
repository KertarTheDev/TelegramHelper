# TelegramHelper

[English](../../README.md) · [Weitere Sprachen](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper ist ein selbst gehosteter Telegram-Bot in Rust. Er unterstützt den Betreiber bei Recherchen, beim Erkennen von Objekten auf Fotos und beim Erstellen von Notizen aus Sprachnachrichten. Erinnerungen stellt er zum vereinbarten Zeitpunkt zu.

## Funktionen

- **Privatchat mit dem Betreiber.** Stelle eine Frage oder sende ein Foto oder eine Sprachnachricht. Bei Bedarf recherchiert der Bot im Web und nennt Quellen. Eindeutige Erinnerungen plant der Bot sofort ein. Fehlen Angaben, fragt er nach.

## Erste Schritte

Klone das Repository auf einem dauerhaft laufenden Linux-Server mit Docker Compose. Registriere den Bot über BotFather und richte einen OpenAI-API-Projektschlüssel ein. Die Anleitung beschreibt, wie du beide Zugangsdaten hinterlegst. Bewahre sie außerhalb des Git-Arbeitsverzeichnisses auf.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Teste zuerst den Privatchat mit `/help`.

[Einrichtungsanleitung](../setup/de.md) · [Projektdokumentation](../README.md)
