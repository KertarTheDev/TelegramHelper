# Upgrade an existing Ubuntu Compose installation to v0.2.0

Use the same Ubuntu account, Git checkout, Compose project and shell settings as the running service. These commands assume the standard [setup](setup.md) and a running Helper container. Keep the same Bash session throughout. Stop at the first unexpected result. Keep backups outside the checkout. The existing Telegram token and OpenAI key stay on the server. No GitHub token is needed to download a public release.

## 1. Identify the active installation

Run these commands inside the existing TelegramHelper Git directory. If you use a custom Compose project or directory, retain your existing settings.

```bash
export HELPER_HOME="${HELPER_HOME:-$HOME/.config/helper}"
export HELPER_UID="${HELPER_UID:-$(id -u)}"
export HELPER_GID="${HELPER_GID:-$(id -g)}"
docker compose ps
git status --short
git remote get-url origin
CID=$(docker compose ps -q helper)
docker inspect --format '{{range .Mounts}}{{println .Source "->" .Destination}}{{end}}' "$CID"
```

Confirm there is one running Helper, the working tree is clean and origin points to KertarTheDev/TelegramHelper. Confirm the config and data mounts match `$HELPER_HOME/config.toml` and `$HELPER_HOME/data`. Do not share remote URLs that contain credentials. If anything differs, resolve it before continuing.

## 2. Save the previous version and build while the old bot runs

```bash
umask 077
BACKUP=$(mktemp -d "$HOME/helper-backup-XXXXXXXX")
echo "$BACKUP"
git rev-parse HEAD > "$BACKUP/commit"
cp -p "$HELPER_HOME/config.toml" "$BACKUP/config.toml"
docker inspect --format '{{.Config.Image}}' "$CID" > "$BACKUP/image-name"
docker image tag "$(docker inspect --format '{{.Image}}' "$CID")" "helper-rollback:${BACKUP##*/}"
git fetch origin tag v0.2.0
git switch --detach v0.2.0
docker compose build helper
```

Save the printed backup path. The old container keeps running during the build. If the build fails, leave it running and investigate before continuing.

## 3. Prepare and check the new settings

```bash
cp "$BACKUP/config.toml" "$BACKUP/next.toml"
nano "$BACKUP/next.toml"
```

Change existing keys in place and add missing keys once, at the top level. Preserve IDs, timezone, public mode, model settings and per-request caps. The settings below give private requests US$50, public drafting US$35 and classification US$15 per month. Choose the actual UTC renewal day from 1 through 28. Day 1 means the first of the month. Verify available credits before enabling automatic renewal. Retain explicit start and end timestamps for a fixed grant.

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

Save with Ctrl+O, Enter, Ctrl+X. Validate the staged file. The doctor command checks Telegram and OpenAI access without starting another poller.

```bash
docker compose run --rm --no-deps \
  --volume "$BACKUP/next.toml:/etc/helper/next.toml:ro" \
  --env HELPER_CONFIG=/etc/helper/next.toml helper doctor
```

Continue only after **Telegram and OpenAI checks passed**.

## 4. Back up SQLite and switch versions

Wait for any active replies to finish. The following commands stop the poller before copying the entire data directory, including any SQLite WAL and SHM files. If the copy fails, the previous container can be restarted with `docker compose start helper` before changing the configuration.

```bash
docker compose stop helper &&
  cp -a "$HELPER_HOME/data" "$BACKUP/data" &&
  install -m 600 "$BACKUP/next.toml" "$HELPER_HOME/config.toml" &&
  docker compose up -d --no-build --force-recreate helper
docker compose ps
docker compose logs --tail=50 helper
```

Check for one running container and the startup message. In the owner DM, send `/status` and `/reminders`. Confirm the renewal date, private balance, topic window and existing reminders. Previous usage in the current period still counts. Test a short voice message and a photo follow-up in one topic. Telegram must confirm the transcript before Helper deletes the voice message.

## Roll back if needed

Use the same shell or restore the environment variables and set `BACKUP` to the saved directory. For an upgrade from the preceding 0.1.0 main revision, the database schema is unchanged. Keep current data to preserve updates and delivery decisions.

```bash
docker compose stop helper &&
  git switch --detach "$(cat "$BACKUP/commit")" &&
  docker image tag "helper-rollback:${BACKUP##*/}" "$(cat "$BACKUP/image-name")" &&
  install -m 600 "$BACKUP/config.toml" "$HELPER_HOME/config.toml" &&
  docker compose up -d --no-build --force-recreate helper
docker compose logs --tail=50 helper
```

An old expired grant may pause paid work again. Keep the backup private. Restoring the database snapshot can replay updates and lose newer decisions. Only restore a matched database file set after stopping Helper and reconciling subsequent deliveries.
