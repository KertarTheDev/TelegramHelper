# TelegramHelper

[English](../../README.md) · [Autres langues](../../README.md#languages)

TelegramHelper est un bot Telegram écrit en Rust à héberger sur votre propre serveur. Il aide à faire des recherches, à identifier des objets sur des photos, à transformer les messages vocaux en notes et à programmer des rappels après confirmation.

## Fonctionnalités

- **Discussion privée avec le propriétaire.** Posez une question ou envoyez une photo ou un message vocal. Le bot peut consulter le Web et citer ses sources s’il lui faut des informations récentes. Il vous demande une confirmation avant de programmer un rappel.
- **Discussion publique.** Le bot rédige des réponses courtes en russe ou en anglais pour le groupe de discussion associé au canal. Le propriétaire approuve chaque réponse avant sa publication et reçoit les alertes de modération en privé.

## Premiers pas

Clonez le dépôt sur un serveur Linux allumé en permanence et équipé de Docker Compose. Suivez le guide pour enregistrer le bot auprès de BotFather, créer une clé de projet pour l’API OpenAI et configurer les deux identifiants. Conservez-les en dehors du dépôt Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Commencez par la discussion privée et envoyez `/help` pour vérifier que le bot répond. Vous pourrez activer la discussion publique ensuite. Le bot récupère les mises à jour de Telegram par interrogation longue et ne nécessite aucun port entrant.

[Guide de configuration en anglais](../setup.md) · [Documentation du projet](../README.md)
