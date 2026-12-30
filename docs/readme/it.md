# TelegramHelper

[English](../../README.md) · [Altre lingue](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper è un bot Telegram scritto in Rust da ospitare sul proprio server. Aiuta il proprietario a fare ricerche, identificare oggetti nelle foto, trasformare i messaggi vocali in appunti e programmare promemoria.

## Funzionalità

- **Chat privata del proprietario.** Fai una domanda, invia una foto o registra un messaggio vocale. Se servono informazioni aggiornate, il bot può cercare sul web e citare le fonti. Programma subito i promemoria chiari e chiede i dettagli mancanti.

## Per iniziare

Clona il repository su un server Linux sempre acceso con Docker Compose. Segui la guida per registrare il bot con BotFather, creare una chiave di progetto per l’API OpenAI e configurare entrambe le credenziali. Conservale fuori dal repository Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Inizia dalla chat privata e invia `/help` per verificare che il bot risponda.

[Guida alla configurazione](../setup/it.md) · [Documentazione del progetto](../README.md)
