# Helper kurulumu

[English](../setup.md) · [Diğer diller](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper, sürekli açık bir Linux sunucusunda Docker Compose ile çalışır. UID eşlemesi yapmayan bir Docker daemon’una erişimi olan, root yetkisi bulunmayan bir hesap kullanın. Telegram ve OpenAI’ye giden HTTPS trafiğine izin verin. Gelen bağlantılar için kural gerekmez.

## Telegram botunu kaydetme

1. BotFather’ı açın ve `/newbot` gönderin. Bir görünen ad ve bot ile biten boşta bir kullanıcı adı seçin. Önce ayrı bir test botu kullanın. Jetonu parola yöneticinize kaydedin, botun özel sohbetini açın ve `/start` gönderin. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## OpenAI anahtarı edinme

1. Bir API kuruluşu seçin ve bütçe ile fatura dönemini doğrulayın. Aboneliğe bağlı kredi kullanıyorsanız ChatGPT **Ayarlar → Faturalandırma** bölümünden avantajı etkinleştirin. Kredi bakiyesini ve son kullanma tarihini API faturalandırmasında kontrol edin. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** projesini açın ve **Üyeler** bölümünde `helper-bot` hizmet hesabını oluşturun. Görüntülenen proje anahtarını kaydedin. Responses, Audio Transcriptions ve `doctor` için model okuma yetkisi verin. Varsa 100 ABD doları tutarında zorunlu proje sınırı koyun. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Kuruluşun ayrı satın alınmış kredisi veya otomatik bakiye yüklemesi olup olmadığını kontrol edin. Helper, tahmini kullanımını kendisine ayrılan kredi payı içinde izler.

## Erişim bilgilerini ayarlama ve özel başlatma

Komutları proje dizininde Bash ile çalıştırın. Her yeni dağıtım oturumunda üç ayarı dışa aktarın. Verileri ve erişim bilgilerini derleme bağlamının dışında saklayın.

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

Kapsayıcı, erişim bilgilerini `/run/secrets` altında salt okunur olarak bağlar. Doğrulama kodunu botun özel sohbetinde gönderin ve sayısal sahip kimliklerini yapılandırmaya girin. Aylık yenileme için `period_start = 0` ve `period_end = 0` ayarlayın. Unix zamanını yalnızca sabit dönemlerde kullanın. [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Yazılı soru, fotoğraf ve sesli ileti gönderin. Bir deneme hatırlatıcısını planlayın, Helper’ı yeniden başlatın ve teslimi özel sohbette kontrol edin. Ayrıntıları netleştirmek için `/remind task and date/time`, bekleyen hatırlatıcıları görmek ya da iptal etmek için `/reminders` kullanın.

## Özel konuları ve geçmişi etkinleştirme

BotFather’da botun özel sohbet konularını etkinleştirin. Otomatik olarak yeni bir konu başlatmak için botun ana sohbetinde soru, fotoğraf veya sesli mesaj gönderin. Düğmeyle konuyu açın ve o konunun geçmişini kullanmak için sonraki mesajları oraya gönderin. `/help` gibi komutlar geçerli sohbette veya konuda yanıtlanır. Sahip kimliği her konuda doğrulanır. Konular kapalıysa bot ana sohbeti kullanır. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · Her konunun yedi günlük geçmişi belirteç sayısıyla sınırlıdır. 0 belleği kapatır. Tahmini kullanımı `/status` ile görebilirsiniz.
Sahibin özel sohbetinde yüksek kalitede bir 1024×1024 JPEG oluşturmak için `/image <description>` gönderin. Fotoğrafı düzenlemek için açıklamasına `/edit <changes>` yazın veya aynı konudaki fotoğrafı bu komutla yanıtlayın. API projesinde görsel üretimini açın ve anahtar kısıtlıysa üretim ve düzenleme uç noktalarına izin verin. Her yanıt tahmini OpenAI maliyetini gösterir. Ana özel sohbette sabitlenen mesajda Helper özel bütçesinin kalanı görünür.

Bir referanstan görsel üretmek veya fotoğrafı düzenlemek için açıklamaya talimat yazın ya da önce fotoğrafı, sonra talimatı aynı konuda gönderin. Üretim için `/image`, düzenleme için `/edit` kullanın. Konuyu ve düzeltmeleri korumak için aynı konuda görselin sıfırdan oluşturulmasını isteyin.
`/new`, konu düğmeleri veya yazılı ve sesli istekler kullanın. Helper güncel bilgileri araştırır ve bağlantılarla yanıtlar. Kısıtlı anahtarlar için Decisions ve Chat Completions izinlerini açın. Açıklamasız fotoğrafı aynı konuda sorun. İletilen ses kaydı, döküm ulaştıktan sonra silinir. Açık hatırlatıcılar hemen planlanır.

## Kurtarma ve bakım

- Belirsiz teslimleri elle işlem yapmadan önce Telegram’da kontrol edin. Helper kendiliğinden yeniden göndermez. Bekleyen hatırlatıcılar yeniden başlatmadan etkilenmez. 24 saatlik yoklama kesintisinde Bot API’nin geri getiremediği güncellemeler kaybolabilir.
- Tutarlı yedek için kapsayıcıyı durdurun ve SQLite veritabanını ilgili `-wal` ve `-shm` dosyalarıyla korumalı bir yere kopyalayın. Yeniden başlatın. Geri yüklemeyi hizmet kapalıyken aynı dosya kümesiyle yapın. `doctor` ve özel sohbet testi çalıştırın. Yedeklere yerel saklama süresini uygulayın.
- Bir anahtarı değiştirmek için 0600 izinli dosyayı yenileyip `docker compose up -d --force-recreate helper` ile kapsayıcıyı yeniden oluşturun. Yeni OpenAI anahtarını doğruladıktan sonra eskisini iptal edin. BotFather açığa çıkan bot jetonunu yenileyebilir.
- Rust derlemesini `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` ve `cargo test --locked` ile doğrulayın.
