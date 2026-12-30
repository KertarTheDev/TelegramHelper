# Configurare Helper

[English](../setup.md) · [Altre lingue](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper funziona con Docker Compose su un server Linux sempre acceso. Usa un account senza privilegi root con accesso a un demone Docker senza rimappatura degli UID. Consenti HTTPS in uscita verso Telegram e OpenAI. Non servono regole di rete in ingresso.

## Registrare il bot su Telegram

1. Apri BotFather e invia `/newbot`. Scegli un nome visibile e un nome utente disponibile che termini con bot. Comincia con un bot di prova. Salva il token nel gestore di password, apri la chat privata del bot e invia `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Nelle impostazioni Discussione del canale di test, collega un gruppo. In BotFather disattiva la modalità privacy dei gruppi con `/setprivacy`. Aggiungi il bot come membro normale autorizzato a scrivere. Se era già nel gruppo, rimuovilo e aggiungilo di nuovo dopo la modifica. Lascia disattivati la modalità ospite e i messaggi tra bot. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## Ottenere una chiave OpenAI

1. Scegli un’organizzazione API e verifica budget e periodo di fatturazione. Se usi crediti legati a un abbonamento, attiva il vantaggio da ChatGPT **Impostazioni → Fatturazione** e controlla saldo e scadenza nella fatturazione API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Crea il progetto **Helper** e, in **Membri**, l’account di servizio `helper-bot`. Salva la chiave di progetto quando appare. Autorizza Responses, Moderation, Audio Transcriptions e la lettura dei modelli per `doctor`. Se disponibile, imposta un limite di progetto applicato di 100 USD. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Verifica se l’organizzazione dispone di crediti acquistati a parte o di ricarica automatica. Helper tiene traccia della propria spesa stimata rispetto alla quota assegnata.

## Fornire le credenziali e avviare in privato

Esegui i comandi in Bash dalla cartella del progetto. Esporta le tre impostazioni in ogni nuova shell di distribuzione. Tieni dati e credenziali fuori dal contesto di compilazione.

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

Il contenitore monta le credenziali in sola lettura sotto `/run/secrets`. Invia il codice di verifica nella chat privata del bot e inserisci gli ID numerici del proprietario nella configurazione. Per il rinnovo mensile imposta `period_start = 0` e `period_end = 0`. Usa date Unix solo per periodi fissi. Imposta il fuso IANA (UTC predefinito) e lascia `public_enabled = false`. Le tre quote sono in centesimi di dollaro USA e sommano al massimo `budget_cents`. Riducile se il credito disponibile è minore. La configurazione di esempio elenca i campi facoltativi per i modelli. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Invia una domanda, una foto e un messaggio vocale. Programma un promemoria di test, riavvia Helper e controlla la consegna. Usa `/remind task and date/time` per chiarire i dettagli e `/reminders` per visualizzare o annullare promemoria.

## Abilitare argomenti e cronologia privati

Attiva gli argomenti per le chat private del bot in BotFather. Invia una domanda, una foto o un messaggio vocale nella chat principale per creare automaticamente un argomento. Aprilo con il pulsante e invia lì i messaggi successivi per usare lo storico di quell’argomento. I comandi come `/help` rispondono nella chat o nell’argomento corrente. L’ID del proprietario viene verificato in ogni argomento. Con gli argomenti disattivati, il bot usa la chat principale. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

Imposta `private_history_messages = 30` in `$HELPER_HOME/config.toml`. Sono ammessi i valori da 0 a 30. Il valore 0 disattiva la memoria. Helper usa fino a quel numero di messaggi precedenti dello stesso argomento, inclusi testi, trascrizioni e risposte sostanziali consegnate secondo Telegram. La cronologia parte dai nuovi messaggi elaborati e scade dopo sette giorni. Esclude comandi, avvisi spontanei e notifiche dei promemoria. La chat principale ha una cronologia separata. I promemoria confermati tornano all’argomento di origine e gli avvisi spontanei di moderazione vanno nella chat principale.
Nella chat privata del proprietario, invia `/image <description>` per generare un JPEG 1024×1024 di qualità bassa. Per modificare una foto, inviala con `/edit <changes>` nella didascalia o rispondi con quel comando a una foto nello stesso argomento. Attiva la generazione di immagini nel progetto API e autorizza gli endpoint di generazione e modifica se la chiave è limitata. Ogni risposta mostra il suo costo OpenAI stimato. Un messaggio fissato nella chat privata principale mostra il budget privato di Helper rimanente.

Per generare da un riferimento o modificare una foto, scrivi le istruzioni nella didascalia o inviale dopo la foto nello stesso argomento. Usa `/image` per creare e `/edit` per modificare. Apri un nuovo argomento per partire da zero.
Usa `/new`, i pulsanti del tema o una richiesta di testo o vocale. Helper ricerca informazioni aggiornate e risponde con link. Autorizza Decisions e Chat Completions sulle chiavi limitate. Chiedi delle foto senza didascalia nello stesso tema. L’audio inoltrato viene eliminato dopo la consegna della trascrizione. I promemoria chiari vengono programmati subito. Il limite per richiesta è di 10 USD nel privato e 0,50 USD nel pubblico.

## Abilitare la discussione pubblica

1. Ferma Helper ed esegui `docker compose run --rm --no-deps helper discover public`. Pubblica il codice di verifica nel canale di test. Il comando consuma gli aggiornamenti mentre cerca il codice. Usalo prima della normale attività e mantieni breve l’interruzione.
2. Verifica e inserisci gli ID del canale e del gruppo. Imposta `public_enabled = true`, riesegui `doctor` e avvia il servizio. Verifica commenti ordinari, risposte annidate, approvazione riservata al proprietario, citazioni e avvisi privati nel gruppo di prova.
3. Informa i partecipanti dell’elaborazione automatizzata. Usa `/pause` e `/resume` per gestire le pubblicazioni, `/review` per bozze e segnalazioni e `/status` per problemi di elaborazione e consegna. La moderazione continua durante la pausa. La chat privata rimane attiva. Le risposte già approvate restano in coda fino alla ripresa, salvo scadenza o modifica della discussione originale.

## Ripristino e manutenzione

- Controlla le consegne incerte su Telegram prima di agire. Helper non le invia di nuovo automaticamente. I promemoria in sospeso sopravvivono al riavvio. Una pausa di almeno 24 ore nel polling può perdere aggiornamenti non recuperabili tramite la Bot API.
- Per un backup coerente, ferma il contenitore e copia insieme in un archivio protetto il database SQLite e gli eventuali file `-wal` e `-shm`. Poi riavvia. Ripristina i file corrispondenti a servizio fermo, quindi esegui `doctor` e una prova privata. Gestisci la scadenza dei backup secondo la politica locale.
- Per ruotare una credenziale, sostituisci il file protetto con permessi 0600 e ricrea il contenitore con `docker compose up -d --force-recreate helper`. Revoca la vecchia chiave OpenAI dopo aver verificato quella nuova. BotFather può sostituire il token del bot se compromesso.
- Verifica la compilazione Rust con `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` e `cargo test --locked`.
