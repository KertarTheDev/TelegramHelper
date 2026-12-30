# Configurer Helper

[English](../setup.md) · [Autres langues](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper fonctionne avec Docker Compose sur un serveur Linux allumé en permanence. Utilisez un compte sans privilèges root ayant accès à un démon Docker sans remappage d’UID. Autorisez les connexions HTTPS sortantes vers Telegram et OpenAI. Aucune règle entrante n’est nécessaire.

## Enregistrer le bot dans Telegram

1. Ouvrez BotFather et envoyez `/newbot`. Choisissez un nom d’affichage et un nom d’utilisateur libre qui se termine par bot. Commencez avec un bot de test. Enregistrez son jeton dans votre gestionnaire de mots de passe, puis ouvrez la discussion privée avec le bot et envoyez `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## Obtenir une clé OpenAI

1. Choisissez une organisation API et vérifiez son budget et sa période de facturation. Pour des crédits liés à un abonnement, activez l’avantage dans ChatGPT **Paramètres → Facturation**, puis vérifiez le solde et sa date d’expiration dans la facturation de l’API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Créez le projet **Helper** et un compte de service `helper-bot` dans **Membres**. Enregistrez la clé du projet lorsqu’elle s’affiche. Autorisez Responses, Audio Transcriptions et la lecture des modèles pour `doctor`. Si possible, appliquez un plafond de 100 USD au projet. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Vérifiez si l’organisation dispose de crédits achetés séparément ou du rechargement automatique. Helper comptabilise son propre coût estimé sur sa part des crédits attribués.

## Fournir les identifiants et démarrer en privé

Exécutez les commandes dans Bash depuis le répertoire du projet. Exportez les trois paramètres dans chaque nouveau terminal de déploiement. Gardez les données et identifiants hors du contexte de construction.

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

Le conteneur monte les identifiants en lecture seule sous `/run/secrets`. Envoyez le code de vérification au bot en privé, puis inscrivez les identifiants numériques du propriétaire dans la configuration. Pour le renouvellement mensuel, utilisez `period_start = 0` et `period_end = 0`. Réservez les dates Unix aux périodes fixes. [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Envoyez une question, une photo et un message vocal. Programmez un rappel de test, redémarrez Helper et vérifiez sa réception. Utilisez `/remind task and date/time` si vous devez préciser les détails et `/reminders` pour afficher ou annuler les rappels.

## Activer les sujets et l’historique privés

Activez les sujets privés du bot dans BotFather. Envoyez une question, une photo ou un message vocal dans la discussion principale pour créer automatiquement un sujet. Ouvrez-le avec le bouton et envoyez-y les messages suivants pour utiliser son historique. Les commandes comme `/help` répondent dans la discussion ou le sujet en cours. L’identifiant du propriétaire est vérifié dans chaque sujet. Si les sujets sont désactivés, le bot utilise la discussion principale. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · Le plafond de jetons couvre sept jours par sujet. La valeur 0 désactive la mémoire. Consultez l’estimation avec `/status`.
Dans le chat privé du propriétaire, envoyez `/image <description>` pour générer un JPEG de 1024×1024 en haute qualité. Pour modifier une photo, envoyez-la avec `/edit <changes>` en légende ou répondez avec cette commande à une photo du même sujet. Activez la génération d’images pour le projet API et autorisez les points de terminaison de génération et de modification si la clé est restreinte. Chaque réponse indique son coût OpenAI estimé. Un message épinglé dans le chat privé principal indique le budget privé Helper restant.

Pour créer une image à partir d’une référence ou modifier une photo, indiquez les instructions dans la légende ou envoyez-les après la photo dans le même sujet. Utilisez `/image` pour créer et `/edit` pour modifier. Pour conserver le sujet et les corrections, demandez une nouvelle image de zéro dans le même fil.
Utilisez `/new`, les boutons du sujet ou une demande par texte ou voix. Helper recherche les informations actuelles et répond avec des liens. Autorisez Decisions et Chat Completions pour une clé restreinte. Posez vos questions sur une photo sans légende dans le même sujet. L’audio transféré est supprimé après livraison de sa transcription. Les rappels clairs sont programmés immédiatement.

## Récupération et maintenance

- Vérifiez dans Telegram les envois incertains avant d’intervenir. Helper ne les renvoie pas automatiquement. Les rappels en attente survivent au redémarrage. Une interruption de 24 heures peut faire perdre des mises à jour que l’API des bots ne peut pas restaurer.
- Pour sauvegarder, arrêtez le conteneur et copiez la base SQLite avec ses éventuels fichiers `-wal` et `-shm` dans un espace protégé. Redémarrez. Restaurez le même ensemble à l’arrêt, puis lancez `doctor` et un test privé. Appliquez la politique locale de conservation aux sauvegardes.
- Pour renouveler une clé, remplacez son fichier protégé de mode 0600 puis recréez le conteneur avec `docker compose up -d --force-recreate helper`. Révoquez l’ancienne clé OpenAI après avoir testé la nouvelle. BotFather peut remplacer un jeton compromis.
- Vérifiez la compilation Rust avec `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` et `cargo test --locked`.
