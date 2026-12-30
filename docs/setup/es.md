# Configurar Helper

[English](../setup.md) · [Otros idiomas](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper funciona con Docker Compose en un servidor Linux siempre encendido. Usa una cuenta sin privilegios de root con acceso a un demonio Docker sin reasignación de UID. Permite HTTPS saliente hacia Telegram y OpenAI. No hacen falta reglas de entrada.

## Registrar el bot en Telegram

1. Abre BotFather y envía `/newbot`. Elige un nombre visible y un nombre de usuario disponible que termine en bot. Empieza con un bot de prueba. Guarda el token en el gestor de contraseñas, abre el chat privado con el bot y envía `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Para las pruebas públicas, vincula un grupo en los ajustes de Discusión del canal de prueba. En BotFather, desactiva la privacidad de grupo con `/setprivacy`. Añade el bot como miembro normal con permiso para escribir. Si ya era miembro cuando cambió el ajuste, elimínalo y vuelve a añadirlo. Deja desactivados el modo invitado y la comunicación entre bots. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## Obtener una clave de OpenAI

1. Elige una organización de la API y comprueba su presupuesto y período de facturación. Si usas créditos de una suscripción, reclama el beneficio en ChatGPT **Configuración → Facturación** y verifica el saldo y el vencimiento en la facturación de la API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Crea el proyecto **Helper** y, en **Miembros**, la cuenta de servicio `helper-bot`. Guarda la clave de proyecto al aparecer. Permite Responses, Moderation, Audio Transcriptions y la consulta de modelos para `doctor`. Si está disponible, aplica un límite de proyecto de 100 USD. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Comprueba si la organización tiene créditos comprados aparte o recarga automática. Helper contabiliza su propio consumo estimado como parte de los créditos concedidos.

## Configurar las credenciales y arrancar en privado

Ejecuta estos comandos con Bash desde el directorio del proyecto. Exporta los tres ajustes en cada nueva sesión de despliegue. Guarda los datos y las credenciales fuera del contexto de compilación.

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

El contenedor monta las credenciales en modo de solo lectura bajo `/run/secrets`. Envía el código de verificación al bot por privado e introduce los ID numéricos del propietario en la configuración. Para renovar cada mes, usa `period_start = 0` y `period_end = 0`. Usa fechas Unix solo para períodos fijos. Ajusta la zona horaria IANA (UTC por defecto) y conserva `public_enabled = false`. Las tres asignaciones están en centavos de dólar y suman un máximo de `budget_cents`. Redúcelas si el saldo es menor. La configuración de ejemplo indica los campos opcionales para los modelos. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Envía una pregunta, una foto y un audio. Programa un recordatorio de prueba, reinicia Helper y comprueba la entrega. Usa `/remind task and date/time` para aclarar los detalles y `/reminders` para ver o cancelar recordatorios.

## Habilitar temas privados e historial

Activa los temas de chats privados del bot en BotFather. Envía una pregunta, foto o mensaje de voz en el chat principal para abrir un tema automáticamente. Usa el botón para abrirlo y envía allí los mensajes de seguimiento para aprovechar su historial. Los comandos como `/help` responden en el chat o tema actual. El ID del propietario se verifica en cada tema. Con los temas desactivados, el bot usa el chat principal. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

En `$HELPER_HOME/config.toml`, define `private_history_messages = 30`. Puedes elegir de 0 a 30. El 0 desactiva el historial. Helper usa hasta ese número de mensajes previos del mismo tema, incluidos textos, transcripciones y respuestas útiles cuya entrega haya confirmado Telegram. Solo incluye mensajes nuevos procesados por el bot y caduca a los siete días. No incluye comandos, avisos espontáneos ni notificaciones de recordatorios. El chat principal tiene su propio historial. Los recordatorios confirmados llegan al tema de origen y los avisos espontáneos de moderación al chat principal.
En el chat privado del propietario, envía `/image <description>` para generar un JPEG de 1024×1024 y calidad baja. Para editar una foto, envíala con el pie `/edit <changes>` o responde con ese comando a una foto del mismo tema. Activa la generación de imágenes en el proyecto API y autoriza los endpoints de generación y edición si la clave tiene restricciones. Cada respuesta muestra su coste estimado de OpenAI. Un mensaje fijado en el chat privado principal muestra el presupuesto privado restante de Helper.

Para generar a partir de una referencia o editar una foto, pon las instrucciones en el pie o envía la foto y luego las instrucciones en el mismo tema. Usa `/image` para crear y `/edit` para editar. Abre otro tema para generar desde cero.
Usa `/new`, los botones del tema o una petición de texto o voz. Helper investiga las preguntas actuales y responde con enlaces. Autoriza Decisions y Chat Completions en claves restringidas. Pregunta por fotos sin pie en el mismo tema. El audio reenviado se borra tras entregar la transcripción. Los recordatorios claros se programan de inmediato. El límite por petición es de US$10 en privado y US$0,50 en público.

## Habilitar la discusión pública

1. Detén Helper y ejecuta `docker compose run --rm --no-deps helper discover public`. Publica el código de verificación en el canal de prueba. Como el comando consume actualizaciones mientras busca el código, úsalo antes de activar la supervisión y mantén breve la interrupción.
2. Verifica e introduce los ID del canal y el grupo. Define `public_enabled = true`, repite `doctor` y arranca el servicio. Prueba comentarios corrientes, hilos anidados, aprobación exclusiva del propietario, citas y avisos privados antes de conectar el canal real.
3. Informa al grupo de prueba sobre el procesamiento automático. Usa `/pause` y `/resume` para controlar las publicaciones, `/review` para revisar borradores y avisos, y `/status` para consultar problemas de procesamiento o entrega. La moderación sigue activa durante la pausa. El chat privado del propietario también sigue activo. Las respuestas ya aprobadas esperan hasta que se reanude la publicación, salvo si caducan o se edita el hilo original.

## Recuperación y mantenimiento

- Comprueba en Telegram las entregas inciertas antes de intervenir. Helper no hace reenvíos automáticos. Los recordatorios pendientes sobreviven al reinicio. Si el sondeo falla durante 24 horas, la API de bots puede perder actualizaciones que luego no se pueden recuperar.
- Detén el contenedor y copia juntos la base SQLite y los archivos `-wal` y `-shm` correspondientes en un lugar protegido. Reinicia el contenedor. Para restaurar el conjunto, detén el servicio, repón los archivos y ejecuta `doctor` y una prueba privada. Aplica la política local de retención a las copias.
- Para cambiar una credencial, reemplaza su archivo protegido con permisos 0600 y vuelve a crear el contenedor con `docker compose up -d --force-recreate helper`. Revoca la clave anterior de OpenAI después de probar la nueva. BotFather puede emitir un token nuevo si el anterior quedó expuesto.
- Comprueba la compilación de Rust con `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` y `cargo test --locked`.
