# TelegramHelper

[English](../../README.md) · [Outros idiomas](../../README.md#languages)

TelegramHelper é um bot do Telegram escrito em Rust para rodar no seu próprio servidor. Ele ajuda o proprietário a pesquisar, identificar objetos em fotos, transformar mensagens de voz em anotações e agendar lembretes confirmados.

## O que o bot faz

- **Conversa privada com o proprietário.** Faça uma pergunta ou envie uma foto ou mensagem de voz. O bot pode pesquisar na web e citar fontes quando precisa de informações atualizadas. Ele pede sua confirmação antes de agendar um lembrete.
- **Discussão pública.** O bot prepara respostas curtas no idioma do comentário para o grupo de discussão vinculado ao canal. O proprietário aprova cada resposta antes da publicação e recebe os alertas de moderação em particular.

## Primeiros passos

Clone o repositório em um servidor Linux que fique sempre ligado e tenha Docker Compose. Siga o guia para registrar o bot com o BotFather, criar uma chave de projeto da API da OpenAI e configurar as duas credenciais. Guarde-as fora do repositório Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Comece pela conversa privada e envie `/help` para verificar se o bot responde. Você pode ativar a discussão pública mais tarde. O bot usa long polling do Telegram e dispensa portas de entrada.

[Guia de configuração](../setup/pt-BR.md) · [Documentação do projeto](../README.md)
