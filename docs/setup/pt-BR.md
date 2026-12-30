# Configurar o Helper

[English](../setup.md) · [Outros idiomas](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

O Helper roda com Docker Compose em um servidor Linux sempre ligado. Use uma conta sem privilégios de root com acesso a um daemon Docker sem remapeamento de UID. Permita HTTPS de saída para Telegram e OpenAI. Não são necessárias regras de entrada.

## Registrar o bot no Telegram

1. Abra o BotFather e envie `/newbot`. Escolha um nome de exibição e um nome de usuário disponível que termine em bot. Comece com um bot de teste. Salve o token no gerenciador de senhas, abra a conversa privada com o bot e envie `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Vincule um grupo nos ajustes de discussão do canal de teste. Use `/setprivacy` no BotFather para desativar a privacidade de grupos. Adicione o bot como membro comum autorizado a enviar mensagens. Se já fazia parte do grupo, remova e adicione novamente após a mudança. Mantenha desativados o modo convidado e a comunicação entre bots. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## Obter uma chave da OpenAI

1. Escolha uma organização da API e confirme o orçamento e o período de cobrança. Se usar créditos de assinatura, resgate o benefício em ChatGPT **Configurações → Cobrança** e confira o saldo e a validade na cobrança da API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Crie o projeto **Helper** e, em **Membros**, a conta de serviço `helper-bot`. Salve a chave do projeto quando ela aparecer. Autorize Responses, Moderation, Audio Transcriptions e leitura de modelos para `doctor`. Se disponível, imponha um limite de US$ 100 ao projeto. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Confira se a organização tem créditos comprados separadamente ou recarga automática. O Helper contabiliza seu próprio uso estimado dentro da parcela do crédito concedido.

## Fornecer as credenciais e iniciar em privado

Execute os comandos no Bash, a partir da pasta do projeto. Exporte as três configurações em cada nova sessão de implantação. Mantenha os dados e as credenciais fora do contexto de compilação do Docker.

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

O contêiner monta as credenciais somente para leitura em `/run/secrets`. Envie o código de verificação no chat privado do bot e informe os IDs numéricos do proprietário na configuração. Para renovação mensal, use `period_start = 0` e `period_end = 0`. Use datas Unix apenas para períodos fixos. Informe o fuso IANA (padrão UTC) e mantenha `public_enabled = false`. Os três limites estão em centavos de dólar americano e somam no máximo `budget_cents`. Reduza-os se o saldo for menor. O exemplo de configuração mostra os campos opcionais de modelos. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Envie uma pergunta escrita, uma foto e um áudio. Agende um lembrete de teste, reinicie o Helper e verifique a entrega no chat privado. Use `/remind task and date/time` para esclarecer os detalhes e `/reminders` para listar ou cancelar lembretes.

## Ativar tópicos e histórico privados

Ative os tópicos privados do bot no BotFather. Envie uma pergunta, foto ou mensagem de voz no chat principal para criar um tópico automaticamente. Use o botão para abrir o tópico e envie as próximas mensagens ali para usar o histórico daquele tópico. Comandos como `/help` respondem no chat ou tópico atual. O ID do proprietário é verificado em cada tópico. Com os tópicos desativados, o bot usa o chat principal. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

Em `$HELPER_HOME/config.toml`, ajuste `private_history_messages = 30`. O intervalo é de 0 a 30. Use 0 para desativar. O Helper usa até esse número de mensagens anteriores do mesmo tópico, incluindo textos, transcrições e respostas relevantes cuja entrega o Telegram confirmou. O histórico começa nas novas mensagens processadas e expira após sete dias. Comandos, alertas espontâneos e notificações de lembretes não entram no histórico. O chat principal tem histórico próprio. Lembretes confirmados retornam ao tópico de origem, e alertas espontâneos de moderação vão para o chat principal.
No chat privado do proprietário, envie `/image <description>` para gerar um JPEG 1024×1024 em qualidade baixa. Para editar uma foto, envie-a com `/edit <changes>` na legenda ou responda com esse comando a uma foto no mesmo tópico. Ative a geração de imagens no projeto de API e autorize os endpoints de geração e edição se a chave for restrita. Cada resposta mostra seu custo estimado da OpenAI. Uma mensagem fixada no chat privado principal mostra o saldo do orçamento privado do Helper.

Para gerar com uma referência ou editar uma foto, ponha as instruções na legenda ou envie a foto e depois as instruções no mesmo tópico. Use `/image` para gerar e `/edit` para editar. Abra outro tópico para gerar do zero.
Use `/new`, os botões do tópico ou um pedido por texto ou voz. Helper pesquisa informações atuais e responde com links. Autorize Decisions e Chat Completions nas chaves restritas. Pergunte sobre fotos sem legenda no mesmo tópico. O áudio encaminhado é excluído após a entrega da transcrição. Lembretes claros são agendados imediatamente. O limite por pedido é de US$10 no privado e US$0,50 no público.

## Ativar a discussão pública

1. Pare o Helper e execute `docker compose run --rm --no-deps helper discover public`. Publique o código de verificação no canal de teste. O comando consome atualizações ao buscar o código. Use-o antes de iniciar o monitoramento normal e mantenha a interrupção breve.
2. Verifique e informe os IDs do canal e do grupo. Defina `public_enabled = true`, repita `doctor` e inicie o serviço. No grupo de teste, verifique comentários comuns, respostas encadeadas, aprovação exclusiva do proprietário, citações e alertas privados.
3. Informe a comunidade de teste sobre o processamento automático. Use `/pause` e `/resume` para controlar a publicação, `/review` para rascunhos e sinalizações e `/status` para incidentes de processamento ou entrega. A moderação continua durante a pausa. O chat privado também continua. Respostas já aprovadas esperam a retomada, desde que não expirem e que a conversa original não seja editada.

## Recuperação e manutenção

- Confira as entregas incertas no Telegram antes de intervir. O Helper não as reenvia automaticamente. Lembretes pendentes sobrevivem à reinicialização. Uma interrupção de 24 horas pode fazer a API de bots perder atualizações sem recuperação.
- Para um backup consistente, pare o contêiner, copie o banco SQLite com os arquivos correspondentes `-wal` e `-shm` para um local protegido e reinicie. Restaure o conjunto com o serviço parado e execute `doctor` e um teste privado. Aplique o prazo local de retenção aos backups.
- Para trocar uma credencial, substitua o arquivo protegido com permissão 0600 e recrie o contêiner com `docker compose up -d --force-recreate helper`. Revogue a chave antiga da OpenAI após conferir a nova. O BotFather pode substituir um token comprometido.
- Verifique o build Rust com `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` e `cargo test --locked`.
