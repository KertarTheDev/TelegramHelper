# TelegramHelper

[English](../../README.md) · [Diğer diller](../../README.md#languages)

TelegramHelper, Rust ile yazılmış ve kendi sunucunuzda çalıştırabileceğiniz bir Telegram botudur. Araştırma yapmanıza, fotoğraflardaki nesneleri tanımanıza, sesli iletileri notlara dönüştürmenize ve onayladığınız hatırlatıcıları planlamanıza yardımcı olur.

## Bot neler yapar?

- **Sahibin özel sohbeti.** Bir soru sorun ya da fotoğraf veya sesli ileti gönderin. Güncel bilgi gerektiğinde bot web’de arama yapıp kaynak gösterebilir. Hatırlatıcıyı planlamadan önce onayınızı ister.
- **Herkese açık tartışma.** Bot, kanala bağlı tartışma grubu için Rusça veya İngilizce kısa yanıt taslakları hazırlar. Her yanıt yayımlanmadan önce sahibin onayından geçer. Moderasyon uyarıları sahibine özelden iletilir.

## Başlarken

Depoyu Docker Compose kurulu ve sürekli çalışan bir Linux sunucusuna klonlayın. Botu BotFather ile kaydetmek, OpenAI API proje anahtarı oluşturmak ve iki erişim bilgisini ayarlamak için kılavuzu izleyin. Bu bilgileri Git deposunun dışında saklayın.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Önce özel sohbette `/help` göndererek botun yanıt verdiğini doğrulayın. Herkese açık tartışmayı daha sonra etkinleştirebilirsiniz. Bot, Telegram güncellemelerini uzun yoklamayla aldığı için gelen bağlantılar için port açmanız gerekmez.

[İngilizce kurulum kılavuzu](../setup.md) · [Proje belgeleri](../README.md)
