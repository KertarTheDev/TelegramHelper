# TelegramHelper

[English](../../README.md) · [Weitere Sprachen](../../README.md#languages)

TelegramHelper ist ein selbst gehosteter Telegram-Bot in Rust. Er unterstützt den Betreiber bei Recherchen, beim Erkennen von Objekten auf Fotos und beim Erstellen von Notizen aus Sprachnachrichten. Bestätigte Erinnerungen stellt er zum vereinbarten Zeitpunkt zu.

## Funktionen

- **Privatchat mit dem Betreiber.** Stelle eine Frage oder sende ein Foto oder eine Sprachnachricht. Bei Bedarf recherchiert der Bot im Web und nennt Quellen. Bevor er eine Erinnerung einplant, fragt er dich nach einer Bestätigung.
- **Öffentliche Diskussion.** Der Bot entwirft kurze Antworten auf Russisch oder Englisch für die mit dem Kanal verknüpfte Diskussionsgruppe. Jede öffentliche Antwort muss der Betreiber freigeben. Moderationshinweise erhält er privat.

## Erste Schritte

Klone das Repository auf einem dauerhaft laufenden Linux-Server mit Docker Compose. Registriere den Bot über BotFather und richte einen OpenAI-API-Projektschlüssel ein. Die Anleitung beschreibt, wie du beide Zugangsdaten hinterlegst. Bewahre sie außerhalb des Git-Arbeitsverzeichnisses auf.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Teste zuerst den Privatchat mit `/help`. Die öffentliche Diskussion kannst du später aktivieren. Der Bot nutzt Telegram-Long-Polling und benötigt keine eingehenden Ports.

[Einrichtungsanleitung auf Englisch](../setup.md) · [Projektdokumentation](../README.md)
