# Helper का सेटअप

[English](../setup.md) · [अन्य भाषाएँ](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper लगातार चालू रहने वाले Linux सर्वर पर Docker Compose से चलता है। ऐसा गैर-root खाता इस्तेमाल करें जिसे UID रीमैपिंग के बिना Docker डेमन का ऐक्सेस हो। Telegram और OpenAI के लिए बाहर जाने वाले HTTPS कनेक्शन की अनुमति दें। इनबाउंड नेटवर्क नियमों की ज़रूरत नहीं है।

## Telegram बॉट रजिस्टर करें

1. BotFather खोलें और `/newbot` भेजें। दिखने वाला नाम और bot पर खत्म होने वाला उपलब्ध यूज़रनेम चुनें। अलग टेस्ट बॉट से शुरुआत करें। टोकन पासवर्ड मैनेजर में सहेजें, फिर बॉट की निजी चैट में `/start` भेजें। [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## OpenAI कुंजी बनाएँ

1. API संगठन चुनें और उसका बजट व बिलिंग अवधि जाँचें। सदस्यता से मिलने वाले क्रेडिट इस्तेमाल करने पर ChatGPT की **सेटिंग → बिलिंग** से लाभ लें। फिर API बिलिंग में शेष राशि और समाप्ति जाँचें। [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** प्रोजेक्ट बनाएँ और **सदस्य** सेटिंग में `helper-bot` सर्विस खाता बनाएँ। प्रोजेक्ट कुंजी दिखने पर सहेजें। Responses, Audio Transcriptions और `doctor` के लिए मॉडल पढ़ने की अनुमति दें। उपलब्ध होने पर प्रोजेक्ट पर 100 अमेरिकी डॉलर की सख्त सीमा लगाएँ। [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

कंटेनर क्रेडेंशियल को `/run/secrets` में सिर्फ़ पढ़ने के लिए माउंट करता है। जाँच कोड बॉट की निजी चैट में भेजें और मालिक की संख्यात्मक ID कॉन्फ़िगरेशन में भरें। मासिक नवीनीकरण के लिए `period_start = 0` और `period_end = 0` रखें। केवल निश्चित अवधि के लिए Unix समय दें। [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

टेक्स्ट सवाल, फ़ोटो और वॉइस संदेश भेजें। टेस्ट रिमाइंडर शेड्यूल करें, Helper फिर चालू करें और निजी चैट में डिलीवरी देखें। विवरण स्पष्ट करने के लिए `/remind task and date/time` और लंबित रिमाइंडर देखने या रद्द करने के लिए `/reminders` इस्तेमाल करें।

## निजी टॉपिक और इतिहास चालू करें

BotFather में बॉट की निजी चैट के टॉपिक चालू करें। अपने आप नया टॉपिक बनाने के लिए बॉट की मुख्य चैट में सवाल, फ़ोटो या वॉइस संदेश भेजें। टॉपिक खोलने वाले बटन से उस टॉपिक में जाएँ और आगे के संदेश वहीं भेजें, ताकि उसी का इतिहास इस्तेमाल हो। `/help` जैसे कमांड मौजूदा चैट या टॉपिक में जवाब देते हैं। हर टॉपिक में मालिक की आईडी जाँची जाती है। टॉपिक बंद होने पर बॉट मुख्य चैट का इस्तेमाल करता है। [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · हर विषय का सात दिन का इतिहास टोकन सीमा में रहता है। 0 से मेमोरी बंद होती है। अनुमान के लिए `/status` भेजें।
मालिक की निजी चैट में उच्च गुणवत्ता वाला एक 1024×1024 JPEG बनाने के लिए `/image <description>` भेजें। फ़ोटो संपादित करने के लिए कैप्शन में `/edit <changes>` लिखें या उसी टॉपिक में किसी फ़ोटो का जवाब इस कमांड से दें। API प्रोजेक्ट में इमेज बनाना चालू करें और प्रतिबंधित कुंजी के लिए इमेज बनाने और संपादित करने वाले एंडपॉइंट की अनुमति दें। हर जवाब में उसकी अनुमानित OpenAI लागत दिखती है। मुख्य निजी चैट में पिन किया गया संदेश Helper का बचा हुआ निजी बजट दिखाता है।

संदर्भ से इमेज बनाने या फ़ोटो संपादित करने के लिए कैप्शन में निर्देश दें या पहले फ़ोटो, फिर उसी टॉपिक में निर्देश भेजें। बनाने के लिए `/image` और संपादन के लिए `/edit` इस्तेमाल करें। विवरण और सुधार बनाए रखने के लिए उसी विषय में शुरुआत से नई तस्वीर बनाने को कहें।
`/new`, टॉपिक बटन या टेक्स्ट और वॉइस से अनुरोध करें। Helper ताज़ा जानकारी खोजकर लिंक के साथ जवाब देता है। प्रतिबंधित OpenAI कुंजी में Decisions और Chat Completions की अनुमति दें। बिना कैप्शन की फ़ोटो पर उसी टॉपिक में सवाल करें। फ़ॉरवर्ड किया गया ऑडियो प्रतिलेख पहुँचने के बाद मिटता है। स्पष्ट रिमाइंडर तुरंत शेड्यूल होते हैं।

## रिकवरी और रखरखाव

- किसी अनिश्चित डिलीवरी पर हाथ से कार्रवाई करने से पहले Telegram में जाँचें। Helper फिर से अपने-आप नहीं भेजता। लंबित रिमाइंडर रीस्टार्ट के बाद बने रहते हैं। पोलिंग 24 घंटे बंद रहने पर कुछ अपडेट Bot API से वापस नहीं मिल सकते।
- एक जैसे बैकअप के लिए कंटेनर रोकें और SQLite डेटाबेस को उसकी `-wal` और `-shm` फ़ाइलों के साथ सुरक्षित जगह कॉपी करके कंटेनर फिर शुरू करें। सेवा रोककर उसी सेट से रिकवर करें। `doctor` और निजी चैट टेस्ट चलाएँ। बैकअप पर स्थानीय रिटेंशन नीति लागू करें।
- क्रेडेंशियल बदलने के लिए 0600 अनुमति वाली फ़ाइल बदलें और `docker compose up -d --force-recreate helper` से कंटेनर फिर बनाएँ। नई OpenAI कुंजी जाँचने के बाद पुरानी रद्द करें। लीक होने पर BotFather नया बॉट टोकन दे सकता है।
- Rust बिल्ड की पुष्टि `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` और `cargo test --locked` से करें।
