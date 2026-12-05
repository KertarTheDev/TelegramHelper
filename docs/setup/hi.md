# Helper का सेटअप

[English](../setup.md) · [अन्य भाषाएँ](../../README.md#languages)

Helper लगातार चालू रहने वाले Linux सर्वर पर Docker Compose से चलता है। ऐसा गैर-root खाता इस्तेमाल करें जिसे UID रीमैपिंग के बिना Docker डेमन का ऐक्सेस हो। Telegram और OpenAI के लिए बाहर जाने वाले HTTPS कनेक्शन की अनुमति दें। इनबाउंड नेटवर्क नियमों की ज़रूरत नहीं है।

## Telegram बॉट रजिस्टर करें

1. BotFather खोलें और `/newbot` भेजें। दिखने वाला नाम और bot पर खत्म होने वाला उपलब्ध यूज़रनेम चुनें। अलग टेस्ट बॉट से शुरुआत करें। टोकन पासवर्ड मैनेजर में सहेजें, फिर बॉट की निजी चैट में `/start` भेजें। [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. टेस्ट चैनल की चर्चा सेटिंग में समूह जोड़ें। BotFather में `/setprivacy` से समूह गोपनीयता मोड बंद करें। बॉट को संदेश भेज सकने वाले सामान्य सदस्य के रूप में जोड़ें। सेटिंग बदलते समय वह पहले से सदस्य था तो उसे हटाकर दोबारा जोड़ें। गेस्ट मोड और बॉटों के बीच संचार बंद रखें। [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI कुंजी बनाएँ

1. API संगठन चुनें और उसका बजट व बिलिंग अवधि जाँचें। सदस्यता से मिलने वाले क्रेडिट इस्तेमाल करने पर ChatGPT की **सेटिंग → बिलिंग** से लाभ लें। फिर API बिलिंग में शेष राशि और समाप्ति जाँचें। [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** प्रोजेक्ट बनाएँ और **सदस्य** सेटिंग में `helper-bot` सर्विस खाता बनाएँ। प्रोजेक्ट कुंजी दिखने पर सहेजें। Responses, Moderation, Audio Transcriptions और `doctor` के लिए मॉडल पढ़ने की अनुमति दें। उपलब्ध होने पर प्रोजेक्ट पर 25 अमेरिकी डॉलर की सख्त सीमा लगाएँ। [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. देखें कि संगठन ने अलग से क्रेडिट खरीदे हैं या ऑटो-रीचार्ज चालू है। Helper आवंटित क्रेडिट में अपने अनुमानित खर्च का हिसाब रखता है।

## क्रेडेंशियल दें और निजी चैट से शुरू करें

प्रोजेक्ट डायरेक्टरी से Bash में कमांड चलाएँ। हर नए डिप्लॉयमेंट शेल में तीनों सेटिंग एक्सपोर्ट करें। डेटा और क्रेडेंशियल को Docker बिल्ड संदर्भ से बाहर रखें।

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

कंटेनर क्रेडेंशियल को `/run/secrets` में सिर्फ़ पढ़ने के लिए माउंट करता है। जाँच कोड बॉट की निजी चैट में भेजें और मालिक की संख्यात्मक ID कॉन्फ़िगरेशन में भरें। पुष्टि की गई अवधि के लिए `period_start` और `period_end` यूनिक्स सेकंड में लिखें। IANA समय क्षेत्र सेट करें (डिफ़ॉल्ट UTC) और `public_enabled = false` रखें। तीनों राशियाँ अमेरिकी सेंट में हैं और कुल अधिकतम 2,500 हैं। कम क्रेडिट होने पर इन्हें घटाएँ। वैकल्पिक मॉडल फ़ील्ड कॉन्फ़िगरेशन के नमूने में हैं। [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

टेक्स्ट सवाल, फ़ोटो और वॉइस संदेश भेजें। टेस्ट रिमाइंडर की पुष्टि करें, Helper फिर चालू करें और निजी चैट में डिलीवरी देखें। विवरण स्पष्ट करने के लिए `/remind task and date/time` और लंबित रिमाइंडर देखने या रद्द करने के लिए `/reminders` इस्तेमाल करें।

## निजी टॉपिक और इतिहास चालू करें

BotFather में निजी चैट के टॉपिक चालू करें और विकल्प दिखे तो उपयोगकर्ताओं को टॉपिक बनाने दें। बॉट की चैट में नया टॉपिक बनाकर `/help` भेजें और उसी टॉपिक में जवाब देखें। मालिक की ID हर टॉपिक में जाँची जाती है। [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

`$HELPER_HOME/config.toml` में `private_history_messages = 10` सेट करें। सीमा 0 से 30 है और 0 इतिहास बंद करता है। Helper उसी टॉपिक के उतने पिछले संदेशों तक इस्तेमाल करता है, जिनमें टेक्स्ट, वॉइस ट्रांसक्रिप्ट और Telegram से डिलीवरी की पुष्टि वाले उपयोगी जवाब शामिल हैं। इतिहास नए प्रोसेस किए गए संदेशों से शुरू होता है और सात दिन बाद समाप्त होता है। कमांड, अपने-आप आने वाले अलर्ट और तय रिमाइंडर की सूचनाएँ शामिल नहीं हैं। मुख्य चैट का इतिहास अलग है। पुष्टि किए गए रिमाइंडर मूल टॉपिक में, और स्वचालित मॉडरेशन अलर्ट मुख्य चैट में आते हैं।

## सार्वजनिक चर्चा चालू करें

1. Helper रोकें और `docker compose run --rm --no-deps helper discover public` चलाएँ। जाँच कोड टेस्ट चैनल में पोस्ट करें। कमांड कोड खोजते समय अपडेट इस्तेमाल करती है, इसलिए इसे नियमित निगरानी से पहले चलाएँ और रुकावट कम रखें।
2. चैनल और समूह की दिखाई गई ID की पुष्टि करके कॉन्फ़िगरेशन में डालें। `public_enabled = true` करें, `doctor` फिर चलाएँ और सेवा शुरू करें। मुख्य चैनल से पहले टेस्ट समूह में सामान्य टिप्पणियाँ, थ्रेड में जवाब, सिर्फ़ मालिक की मंज़ूरी, स्रोत और निजी अलर्ट जाँचें।
3. टेस्ट समूह को स्वचालित प्रोसेसिंग की जानकारी दें। प्रकाशन के लिए `/pause` और `/resume`, मसौदों और फ़्लैग के लिए `/review`, और प्रोसेसिंग या डिलीवरी समस्याओं के लिए `/status` इस्तेमाल करें। प्रकाशन रुके होने पर भी मॉडरेशन चलता रहता है। निजी चैट भी चालू रहती है। मंज़ूर जवाब प्रकाशन फिर शुरू होने तक कतार में रहते हैं, बशर्ते उनकी अवधि पूरी न हो और मूल थ्रेड में बदलाव न हो।

## रिकवरी और रखरखाव

- किसी अनिश्चित डिलीवरी पर हाथ से कार्रवाई करने से पहले Telegram में जाँचें। Helper फिर से अपने-आप नहीं भेजता। लंबित रिमाइंडर रीस्टार्ट के बाद बने रहते हैं। पोलिंग 24 घंटे बंद रहने पर कुछ अपडेट Bot API से वापस नहीं मिल सकते।
- एक जैसे बैकअप के लिए कंटेनर रोकें और SQLite डेटाबेस को उसकी `-wal` और `-shm` फ़ाइलों के साथ सुरक्षित जगह कॉपी करके कंटेनर फिर शुरू करें। सेवा रोककर उसी सेट से रिकवर करें। `doctor` और निजी चैट टेस्ट चलाएँ। बैकअप पर स्थानीय रिटेंशन नीति लागू करें।
- क्रेडेंशियल बदलने के लिए 0600 अनुमति वाली फ़ाइल बदलें और `docker compose up -d --force-recreate helper` से कंटेनर फिर बनाएँ। नई OpenAI कुंजी जाँचने के बाद पुरानी रद्द करें। लीक होने पर BotFather नया बॉट टोकन दे सकता है।
- Rust बिल्ड की पुष्टि `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` और `cargo test --locked` से करें।
