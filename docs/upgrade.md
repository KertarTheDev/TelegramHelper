# Upgrade an existing Ubuntu Compose installation

Use the same Ubuntu account, Git checkout, Compose project and shell settings as the running service. These commands assume the standard [setup](setup.md) and a running Helper container. Keep the same Bash session throughout. Stop at the first unexpected result. Keep backups outside the checkout. The existing Telegram token and OpenAI key stay on the server.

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
git fetch origin main tag v0.7.1 &&
  git merge --ff-only v0.7.1 &&
  test "$(git rev-parse HEAD)" = "$(git rev-parse v0.7.1^{commit})" &&
  docker compose build helper
```

Save the printed backup path. If your checkout has diverged or already contains a newer commit, stop and check the history before proceeding. The old container keeps running during the build. If the build fails, leave it running and investigate before continuing.

## 3. Verify the settings

### From 0.3.0, 0.4.0, 0.5.0, 0.6.0, 0.6.1 or 0.7.0

Keep your existing configuration. Upgrading from 0.5.0, 0.6.0, 0.6.1 or 0.7.0 preserves the database schema, cache statistics, usage and reminders. The native Menu and reply keyboard need no extra settings. Startup synchronizes the owner chat’s language-independent commands and replaces any custom Menu button there.

When upgrading from 0.3.0 or 0.4.0, the first start adds a table for cache statistics and a cleanup trigger to the existing version 5 database. Previous usage stays in the budget ledger. Cache statistics begin with this upgrade. The default [prompt cache lifetime](setup.md#prompt-caching) is 30 minutes.

Helper keeps the same request cap across all investigations. When upgrading from 0.3.0, the defaults also enable up to three simultaneous investigations and high effort for complex planning and review.

```bash
cp -p "$BACKUP/config.toml" "$BACKUP/next.toml" &&
  docker compose run --rm -T --no-deps helper doctor
```

After **Telegram and OpenAI checks passed**, continue to step 4. The copy preserves all settings, including custom models.

### From older versions

```bash
docker compose run --rm -T --no-deps helper migrate-config > "$BACKUP/next.toml" &&
  diff -u "$BACKUP/config.toml" "$BACKUP/next.toml"
```

The command reads the mounted configuration without polling Telegram or opening SQLite. It writes a new candidate with current model choices and effort settings. It preserves owner IDs, time zone, spending caps, dates, renewal day and explicit memory opt-outs. It removes obsolete options and resets custom model overrides. Review the diff locally. Exit status 1 from `diff` means the files differ. Stop if migration failed or the candidate file is empty.

Check the [model and budget settings](setup.md#models-and-topic-context) before continuing. Leave fixed grant dates in place if applicable. For recurring monthly renewal set both period timestamps to zero and verify `reset_day_utc`. Edit the candidate with `nano "$BACKUP/next.toml"` if needed.

Run the checks against the candidate file while the current bot is running.

```bash
docker compose run --rm --no-deps \
  --volume "$BACKUP/next.toml:/etc/helper/next.toml:ro" \
  --env HELPER_CONFIG=/etc/helper/next.toml helper doctor
```

Continue only after **Telegram and OpenAI checks passed**.

## 4. Back up SQLite and switch versions

Wait for any active replies to finish. The following commands stop the poller before copying the entire data directory, including any SQLite WAL and SHM files. If the copy fails, the previous container can be restarted with `docker compose start helper` before changing the configuration. For installations older than 0.3.0, the first start upgrades the schema to version 5, removes retired tables and cancels obsolete queued work. Binaries older than 0.3.0 cannot open this schema. Keep the full backup.

```bash
docker compose stop helper &&
  cp -a "$HELPER_HOME/data" "$BACKUP/data" &&
  install -m 600 "$BACKUP/next.toml" "$HELPER_HOME/config.toml" &&
  docker compose up -d --no-build --force-recreate helper
docker compose ps
docker compose logs --tail=50 helper
```

Check for one running container and the startup message. Look for `Telegram owner menu ready` in the logs. Open **Menu** beside the owner DM input and check for ten commands. Reopen Telegram if it cached the previous list. From 0.7.0, no new setup message is expected. Use `/menu` to restore the reply keyboard if needed. Tap **📊 Status**, then **📋 Reminders**. You can also use `/status` and `/reminders` directly. Confirm the renewal date, private balance, topic window and existing reminders. Previous usage in the current period still counts. Check the parallel investigation setting and the prompt cache section in `/status`. Zero cache counters are expected before the first model call. Try a short reminder such as “Remind me in five minutes to check the upgrade”. Test a short voice message and a photo follow-up in one topic. Telegram must confirm the transcript before Helper deletes the voice message.

## Check button responsiveness

Return to the chat, open Telegram’s **Menu** and select **📋 Reminders**. Open the menu again and select **📊 Status**.
Both should respond promptly, even while a longer answer is queued.
Telegram network latency and rate limits still apply. Opening these two
views uses no OpenAI credits.

## Roll back if needed

### Returning from 0.7.1 to 0.7.0

Wait for active replies to finish. Use the backup path from step 2. Both
versions use the same configuration and database schema, so keep the
current data directory and switch only the code and image.

```bash
test "$(cat "$BACKUP/commit")" = "$(git rev-parse v0.7.0^{commit})" &&
  git switch --detach "$(cat "$BACKUP/commit")" &&
  docker image tag "helper-rollback:${BACKUP##*/}" "$(cat "$BACKUP/image-name")" &&
  docker compose up -d --no-build --force-recreate helper &&
  docker compose logs --tail=10 helper
```

Telegram stores the native command list separately from the container. After rollback, use `/menu` and the reply keyboard. Some bare commands in the native Menu have no shortcut handler in 0.7.0.

After this rollback, stop here. Keep the backup for recovery.

### Restoring a complete snapshot from an older version

Use the same shell and backup directory. Stop before rolling back if new work has been delivered. Restoring the earlier snapshot can replay updates or lose newly scheduled reminders. Reconcile any intervening activity first. These commands preserve the newer data separately.

```bash
docker compose stop helper &&
  mv "$HELPER_HOME/data" "$BACKUP/data-after-upgrade" &&
  cp -a "$BACKUP/data" "$HELPER_HOME/data" &&
  git switch --detach "$(cat "$BACKUP/commit")" &&
  docker image tag "helper-rollback:${BACKUP##*/}" "$(cat "$BACKUP/image-name")" &&
  install -m 600 "$BACKUP/config.toml" "$HELPER_HOME/config.toml" &&
  docker compose up -d --no-build --force-recreate helper
docker compose logs --tail=50 helper
```

Keep the backup private and remove it after verifying the installation and completing the rollback window.
