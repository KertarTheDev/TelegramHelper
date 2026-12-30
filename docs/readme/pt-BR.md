# TelegramHelper

[English](../../README.md) · [Outros idiomas](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper é um bot do Telegram escrito em Rust para rodar no seu próprio servidor. Ele ajuda o proprietário a pesquisar, identificar objetos em fotos, transformar mensagens de voz em anotações e agendar lembretes.

## O que o bot faz

- **Conversa privada com o proprietário.** Faça uma pergunta ou envie uma foto ou mensagem de voz. O bot pode pesquisar na web e citar fontes quando precisa de informações atualizadas. Ele agenda lembretes claros imediatamente e pergunta pelos detalhes que faltam.

## Primeiros passos

Clone o repositório em um servidor Linux que fique sempre ligado e tenha Docker Compose. Siga o guia para registrar o bot com o BotFather, criar uma chave de projeto da API da OpenAI e configurar as duas credenciais. Guarde-as fora do repositório Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Comece pela conversa privada e envie `/help` para verificar se o bot responde.

[Guia de configuração](../setup/pt-BR.md) · [Documentação do projeto](../README.md)
