# TelegramHelper

[English](../../README.md) · [Diğer diller](../../README.md#languages) · [Ubuntu](../upgrade.md)

TelegramHelper, Rust ile yazılmış ve kendi sunucunuzda çalıştırabileceğiniz bir Telegram botudur. Araştırma yapmanıza, fotoğraflardaki nesneleri tanımanıza, sesli iletileri notlara dönüştürmenize ve hatırlatıcıları planlamanıza yardımcı olur.

## Bot neler yapar?

- **Sahibin özel sohbeti.** Bir soru sorun ya da fotoğraf veya sesli ileti gönderin. Güncel bilgi gerektiğinde bot web’de arama yapıp kaynak gösterebilir. Açıkça belirtilen hatırlatıcıları hemen planlar ve eksik bilgileri sorar.

## Başlarken

Depoyu Docker Compose kurulu ve sürekli çalışan bir Linux sunucusuna klonlayın. Botu BotFather ile kaydetmek, OpenAI API proje anahtarı oluşturmak ve iki erişim bilgisini ayarlamak için kılavuzu izleyin. Bu bilgileri Git deposunun dışında saklayın.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Önce özel sohbette `/help` göndererek botun yanıt verdiğini doğrulayın.

[Kurulum kılavuzu](../setup/tr.md) · [Proje belgeleri](../README.md)
