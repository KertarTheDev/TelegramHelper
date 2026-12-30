# Helper einrichten

[English](../setup.md) · [Weitere Sprachen](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper läuft mit Docker Compose auf einem dauerhaft eingeschalteten Linux-Server. Verwende ein Konto ohne Root-Rechte mit Zugriff auf einen Docker-Daemon ohne UID-Umsetzung. Erlaube ausgehendes HTTPS zu Telegram und OpenAI. Eingehende Netzwerkregeln sind nicht erforderlich.

## Telegram einrichten

1. Öffne BotFather und sende `/newbot`. Wähle einen Anzeigenamen und einen verfügbaren Benutzernamen, der auf bot endet. Beginne mit einem separaten Testbot. Speichere das Token im Passwortmanager, öffne den Privatchat mit dem Bot und sende `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Verknüpfe zum öffentlichen Testen eine Diskussionsgruppe in den Diskussionseinstellungen des Testkanals. Deaktiviere in BotFather mit `/setprivacy` den Gruppen-Datenschutzmodus. Füge den Bot als reguläres Mitglied mit Schreibrecht hinzu. Wenn er bereits Mitglied war, entferne ihn nach der Änderung und füge ihn erneut hinzu. Lasse Gastmodus und Kommunikation zwischen Bots deaktiviert. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI-Schlüssel einrichten

1. Wähle eine API-Organisation und prüfe ihr Budget und ihren Abrechnungszeitraum. Falls du Guthaben aus einem Abonnement nutzt, aktiviere den Vorteil unter ChatGPT **Einstellungen → Abrechnung**. Prüfe Guthaben und Ablaufdatum in der API-Abrechnung. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Erstelle dort das Projekt **Helper**. Erstelle unter **Mitglieder** das Dienstkonto `helper-bot` und speichere den angezeigten Projektschlüssel. Erlaube Responses, Moderation, Audio Transcriptions und Modellabfragen für `doctor`. Stelle, falls verfügbar, ein erzwungenes Projektlimit von 100 US-Dollar ein. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Prüfe, ob die Organisation separat gekauftes Guthaben oder automatisches Aufladen nutzt. Helper erfasst seine geschätzten Kosten gegen seinen Anteil am Abonnementguthaben.

## Zugangsdaten hinterlegen und privat starten

Führe die Befehle in Bash im Projektverzeichnis aus. Exportiere die drei Einstellungen in jeder neuen Deployment-Shell. Daten und Zugangsdaten bleiben außerhalb des Docker-Build-Kontexts.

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

Der Container bindet die Zugangsdaten schreibgeschützt unter `/run/secrets` ein. Sende den angezeigten Prüfcode im Bot-Privatchat und trage die numerischen IDs in die Konfiguration ein. Für monatliche Erneuerung setze `period_start = 0` und `period_end = 0`. Unix-Zeitstempel gelten nur für feste Zeiträume. Stelle deine IANA-Zeitzone ein (Standard UTC) und lasse `public_enabled = false`. Die drei Teilbudgets stehen in US-Cent und ergeben zusammen höchstens `budget_cents`. Reduziere sie bei geringerem Guthaben. Optionale Modellnamen stehen in der Beispielkonfiguration. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Sende eine Textfrage, ein Foto und eine Sprachnachricht. Plane eine Testerinnerung, starte Helper neu und prüfe die Zustellung. Nutze `/remind task and date/time` zur Präzisierung und `/reminders` zum Anzeigen oder Stornieren ausstehender Erinnerungen.

## Private Themen und Verlauf aktivieren

Aktiviere in BotFather Themen für Privatchats des Bots. Sende eine Frage, ein Foto oder eine Sprachnachricht im Hauptchat, um automatisch ein Thema zu eröffnen. Öffne es über die Schaltfläche und sende Folgefragen dort, damit der Verlauf dieses Themas verwendet wird. Befehle wie `/help` antworten im aktuellen Chat oder Thema. Die Eigentümer-ID wird in jedem Thema geprüft. Sind Themen deaktiviert, verwendet der Bot den Hauptchat. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

Setze in `$HELPER_HOME/config.toml` `private_history_messages = 30`. Erlaubt sind 0 bis 30, wobei 0 den Verlauf deaktiviert. Helper verwendet bis zu dieser Anzahl vorangegangener Nachrichten desselben Themas, darunter Text, Transkripte und inhaltliche Bot-Antworten, deren Zustellung Telegram bestätigt hat. Der Verlauf beginnt mit neu verarbeiteten Nachrichten und läuft nach sieben Tagen ab. Befehle, unaufgeforderte Hinweise und fällige Erinnerungen werden nicht berücksichtigt. Der Hauptchat hat einen eigenen Verlauf. Bestätigte Erinnerungen gehen ins ursprüngliche Thema, automatische Moderationshinweise in den Hauptchat.
Sende im Eigentümer-Privatchat `/image <description>`, um ein JPEG mit 1024×1024 Pixeln in niedriger Qualität zu erzeugen. Zum Bearbeiten sende ein Foto mit `/edit <changes>` als Bildunterschrift oder antworte im selben Thema mit dem Befehl auf ein Foto. Aktiviere die Bilderzeugung im API-Projekt und erlaube bei einem eingeschränkten Schlüssel beide Bild-Endpunkte. Jede Antwort zeigt ihre geschätzten OpenAI-Kosten. Eine angeheftete Nachricht im privaten Hauptchat zeigt das verbleibende private Helper-Budget.

Für ein neues Bild mit Referenz oder eine Bearbeitung schreibe die Anweisungen in die Bildunterschrift oder sende sie nach dem Foto im gleichen Thema. Nutze `/image` für ein neues Bild und `/edit` zum Bearbeiten. Beginne für ein Bild ohne Referenz ein neues Thema.
Nutze `/new`, die Schaltflächen im Thema oder eine Text- oder Sprachanfrage. Helper recherchiert aktuelle Fragen und antwortet mit Links. Erlaube Decisions und Chat Completions für eingeschränkte OpenAI-Schlüssel. Frage im selben Thema nach einem Foto ohne Bildunterschrift. Weitergeleitetes Audio wird nach Zustellung des Transkripts gelöscht. Eindeutige Erinnerungen werden sofort geplant. Pro Anfrage gelten standardmäßig 10 US-Dollar privat und 0,50 US-Dollar öffentlich.

## Öffentliche Diskussion aktivieren

1. Stoppe Helper und führe `docker compose run --rm --no-deps helper discover public` aus. Veröffentliche den Prüfcode als Beitrag im Testkanal. Der Befehl verbraucht Updates auf der Suche nach dem Code. Nutze ihn vor dem normalen Betrieb und halte die Unterbrechung kurz.
2. Prüfe die angezeigten Kanal- und Gruppen-IDs und trage sie ein. Setze `public_enabled = true`, führe `doctor` erneut aus und starte den Dienst. Teste gewöhnliche Kommentare, verschachtelte Antworten, Freigabe nur durch den Betreiber, Quellen und private Meldungen in der Testgruppe.
3. Informiere die Testgruppe über die automatische Verarbeitung. Verwende `/pause` und `/resume` zum Steuern der Veröffentlichung, `/review` für ausstehende Entwürfe und Meldungen sowie `/status` für Verarbeitungs- und Zustellprobleme. Die Moderation läuft während der Pause weiter. Privatchats bleiben ebenfalls aktiv. Bereits genehmigte Antworten bleiben bis zur Fortsetzung in der Warteschlange, sofern sie nicht ablaufen oder sich der ursprüngliche Thread ändert.

## Wiederherstellung und Wartung

- Prüfe unklare Zustellungen in Telegram, bevor du manuell eingreifst. Helper sendet sie nicht automatisch erneut. Ausstehende Erinnerungen überstehen einen Neustart. Ab 24 Stunden Ausfall kann die Bot API fehlende Updates nicht nachliefern.
- Stoppe den Container für eine konsistente Sicherung. Kopiere die SQLite-Datenbank zusammen mit zugehörigen `-wal`- und `-shm`-Dateien an einen geschützten Ort und starte den Container erneut. Stelle einen zusammengehörigen Dateisatz bei gestopptem Dienst wieder her und teste `doctor` und den Privatchat. Lösche Sicherungen gemäß der lokalen Aufbewahrungsregel.
- Ersetze zum Wechseln eines Schlüssels die geschützte Datei mit Modus 0600 und erstelle den Container mit `docker compose up -d --force-recreate helper` neu. Widerrufe den alten OpenAI-Schlüssel nach dem Test des neuen. Bei einem offengelegten Telegram-Token kann BotFather ein neues ausstellen.
- Prüfe den Rust-Build mit `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` und `cargo test --locked`.
