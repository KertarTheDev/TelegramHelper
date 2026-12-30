# Helper kurulumu

[English](../setup.md) · [Diğer diller](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper, sürekli açık bir Linux sunucusunda Docker Compose ile çalışır. UID eşlemesi yapmayan bir Docker daemon’una erişimi olan, root yetkisi bulunmayan bir hesap kullanın. Telegram ve OpenAI’ye giden HTTPS trafiğine izin verin. Gelen bağlantılar için kural gerekmez.

## Telegram botunu kaydetme

1. BotFather’ı açın ve `/newbot` gönderin. Bir görünen ad ve bot ile biten boşta bir kullanıcı adı seçin. Önce ayrı bir test botu kullanın. Jetonu parola yöneticinize kaydedin, botun özel sohbetini açın ve `/start` gönderin. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Deneme kanalının Tartışma ayarlarında bir grup bağlayın. BotFather’da `/setprivacy` ile grup gizlilik modunu kapatın. Botu mesaj gönderebilen normal bir üye olarak ekleyin. Ayar değiştiğinde bot zaten üyeyse çıkarıp yeniden ekleyin. Misafir modu ve botlar arası iletişim kapalı kalsın. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI anahtarı edinme

1. Bir API kuruluşu seçin ve bütçe ile fatura dönemini doğrulayın. Aboneliğe bağlı kredi kullanıyorsanız ChatGPT **Ayarlar → Faturalandırma** bölümünden avantajı etkinleştirin. Kredi bakiyesini ve son kullanma tarihini API faturalandırmasında kontrol edin. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** projesini açın ve **Üyeler** bölümünde `helper-bot` hizmet hesabını oluşturun. Görüntülenen proje anahtarını kaydedin. Responses, Moderation, Audio Transcriptions ve `doctor` için model okuma yetkisi verin. Varsa 100 ABD doları tutarında zorunlu proje sınırı koyun. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

Kapsayıcı, erişim bilgilerini `/run/secrets` altında salt okunur olarak bağlar. Doğrulama kodunu botun özel sohbetinde gönderin ve sayısal sahip kimliklerini yapılandırmaya girin. Aylık yenileme için `period_start = 0` ve `period_end = 0` ayarlayın. Unix zamanını yalnızca sabit dönemlerde kullanın. IANA saat dilimini ayarlayın (varsayılan UTC) ve `public_enabled = false` bırakın. Üç bütçe ABD senti cinsindendir ve toplam en çok `budget_cents` değeridir. Kredi daha azsa düşürün. İsteğe bağlı model alanları örnek yapılandırmadadır. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Yazılı soru, fotoğraf ve sesli ileti gönderin. Bir deneme hatırlatıcısını planlayın, Helper’ı yeniden başlatın ve teslimi özel sohbette kontrol edin. Ayrıntıları netleştirmek için `/remind task and date/time`, bekleyen hatırlatıcıları görmek ya da iptal etmek için `/reminders` kullanın.

## Özel konuları ve geçmişi etkinleştirme

BotFather’da botun özel sohbet konularını etkinleştirin. Otomatik olarak yeni bir konu başlatmak için botun ana sohbetinde soru, fotoğraf veya sesli mesaj gönderin. Düğmeyle konuyu açın ve o konunun geçmişini kullanmak için sonraki mesajları oraya gönderin. `/help` gibi komutlar geçerli sohbette veya konuda yanıtlanır. Sahip kimliği her konuda doğrulanır. Konular kapalıysa bot ana sohbeti kullanır. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

`$HELPER_HOME/config.toml` içinde `private_history_messages = 30` ayarını kullanın. Aralık 0–30’dur ve 0 geçmişi kapatır. Helper aynı konudaki en çok bu kadar önceki iletiyi kullanır. Metin, ses dökümü ve Telegram’ın teslimini onayladığı içerikli bot yanıtları dahildir. Geçmiş yeni işlenen iletilerle başlar ve yedi gün sonra sona erer. Komutlar, kendiliğinden gelen uyarılar ve hatırlatıcı bildirimleri sayılmaz. Ana sohbetin geçmişi ayrıdır. Onaylanan hatırlatıcılar ilk konuya, kendiliğinden gelen moderasyon uyarıları ana sohbete gider.
Sahibin özel sohbetinde düşük kalitede bir 1024×1024 JPEG oluşturmak için `/image <description>` gönderin. Fotoğrafı düzenlemek için açıklamasına `/edit <changes>` yazın veya aynı konudaki fotoğrafı bu komutla yanıtlayın. API projesinde görsel üretimini açın ve anahtar kısıtlıysa üretim ve düzenleme uç noktalarına izin verin. Her yanıt tahmini OpenAI maliyetini gösterir. Ana özel sohbette sabitlenen mesajda Helper özel bütçesinin kalanı görünür.

Bir referanstan görsel üretmek veya fotoğrafı düzenlemek için açıklamaya talimat yazın ya da önce fotoğrafı, sonra talimatı aynı konuda gönderin. Üretim için `/image`, düzenleme için `/edit` kullanın. Sıfırdan üretmek için yeni konu açın.
`/new`, konu düğmeleri veya yazılı ve sesli istekler kullanın. Helper güncel bilgileri araştırır ve bağlantılarla yanıtlar. Kısıtlı anahtarlar için Decisions ve Chat Completions izinlerini açın. Açıklamasız fotoğrafı aynı konuda sorun. İletilen ses kaydı, döküm ulaştıktan sonra silinir. Açık hatırlatıcılar hemen planlanır. İstek başına sınır özel sohbette 10 ABD doları ve herkese açık sohbette 0,50 ABD dolarıdır.

## Herkese açık tartışmayı etkinleştirme

1. Helper’ı durdurun ve `docker compose run --rm --no-deps helper discover public` çalıştırın. Gösterilen kodu test kanalında paylaşın. Komut kodu ararken güncellemeleri tüketir. Normal izleme başlamadan kullanın ve kesintiyi kısa tutun.
2. Kanal ve grup kimliklerini doğrulayıp yapılandırmaya girin. `public_enabled = true` yapın, `doctor` komutunu yineleyin ve hizmeti başlatın. Normal yorumları, iç içe yanıtları, yalnızca sahibin onayını, kaynakları ve özel uyarıları test grubunda doğrulayın.
3. Pilot gruba otomatik işlemeyi bildirin. Yayın denetimi için `/pause` ve `/resume`, taslak ve işaretler için `/review`, işlem ve teslim hataları için `/status` kullanın. Moderasyon duraklama sırasında sürer. Sahibin özel sohbeti çalışmaya devam eder. Onaylı yanıtlar süresi dolmadığı veya ilk ileti dizisi düzenlenmediği sürece yayına devam edilmesini bekler.

## Kurtarma ve bakım

- Belirsiz teslimleri elle işlem yapmadan önce Telegram’da kontrol edin. Helper kendiliğinden yeniden göndermez. Bekleyen hatırlatıcılar yeniden başlatmadan etkilenmez. 24 saatlik yoklama kesintisinde Bot API’nin geri getiremediği güncellemeler kaybolabilir.
- Tutarlı yedek için kapsayıcıyı durdurun ve SQLite veritabanını ilgili `-wal` ve `-shm` dosyalarıyla korumalı bir yere kopyalayın. Yeniden başlatın. Geri yüklemeyi hizmet kapalıyken aynı dosya kümesiyle yapın. `doctor` ve özel sohbet testi çalıştırın. Yedeklere yerel saklama süresini uygulayın.
- Bir anahtarı değiştirmek için 0600 izinli dosyayı yenileyip `docker compose up -d --force-recreate helper` ile kapsayıcıyı yeniden oluşturun. Yeni OpenAI anahtarını doğruladıktan sonra eskisini iptal edin. BotFather açığa çıkan bot jetonunu yenileyebilir.
- Rust derlemesini `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` ve `cargo test --locked` ile doğrulayın.
