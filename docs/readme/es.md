# TelegramHelper

[English](../../README.md) · [Otros idiomas](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper es un bot de Telegram escrito en Rust que puedes alojar en tu propio servidor. Ayuda a la persona propietaria a investigar, identificar objetos en fotos, convertir mensajes de voz en notas y programar recordatorios.

## Qué hace

- **Chat privado con la persona propietaria.** Haz una pregunta o envía una foto o un mensaje de voz. El bot puede buscar en la web y citar fuentes cuando necesita información actualizada. Programa los recordatorios claros de inmediato y pregunta si falta algún dato.

## Primeros pasos

Clona el repositorio en un servidor Linux siempre encendido con Docker Compose. Sigue la guía para registrar el bot con BotFather, crear una clave de proyecto de la API de OpenAI y configurar ambas credenciales. Guárdalas fuera del repositorio Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Empieza por el chat privado y envía `/help` para comprobar que responde.

[Guía de configuración](../setup/es.md) · [Documentación del proyecto](../README.md)
