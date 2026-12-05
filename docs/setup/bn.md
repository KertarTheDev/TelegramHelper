# Helper সেটআপ করুন

[English](../setup.md) · [অন্যান্য ভাষা](../../README.md#languages)

Helper সবসময় চালু থাকা Linux সার্ভারে Docker Compose দিয়ে চলে। UID পুনর্ম্যাপিং ছাড়া Docker ডিমনে প্রবেশাধিকার আছে এমন নন-root অ্যাকাউন্ট ব্যবহার করুন। Telegram ও OpenAI-তে আউটবাউন্ড HTTPS চালু রাখুন। ইনবাউন্ড নেটওয়ার্ক নিয়ম দরকার নেই।

## Telegram বট নিবন্ধন

1. BotFather খুলে `/newbot` পাঠান। দেখানোর নাম এবং bot দিয়ে শেষ হয় এমন একটি অব্যবহৃত ব্যবহারকারীর নাম বেছে নিন। আলাদা পরীক্ষামূলক বট দিয়ে শুরু করুন। টোকেনটি পাসওয়ার্ড ম্যানেজারে রাখুন, বটের ব্যক্তিগত চ্যাট খুলে `/start` পাঠান। [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. পরীক্ষামূলক চ্যানেলের আলোচনা সেটিংসে একটি গ্রুপ যুক্ত করুন। BotFather-এ `/setprivacy` দিয়ে গ্রুপ প্রাইভেসি মোড বন্ধ করুন। বটকে বার্তা পাঠাতে পারে এমন সাধারণ সদস্য হিসেবে যোগ করুন। সেটিং বদলের আগে গ্রুপে থাকলে সরিয়ে আবার যোগ করুন। গেস্ট মোড ও বটের মধ্যে যোগাযোগ বন্ধ রাখুন। [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI কী পান

1. একটি API সংস্থা বেছে নিয়ে বাজেট ও বিলিং সময়সীমা যাচাই করুন। সাবস্ক্রিপশনের ক্রেডিট ব্যবহার করলে ChatGPT-এর **সেটিংস → বিলিং** থেকে সুবিধাটি সক্রিয় করুন। API বিলিংয়ে ব্যালান্স ও মেয়াদ দেখুন। [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** প্রকল্প খুলে **সদস্য** সেটিংসে `helper-bot` সার্ভিস অ্যাকাউন্ট তৈরি করুন। দেখানো প্রকল্প কী সেভ করুন। Responses, Moderation, Audio Transcriptions এবং `doctor`-এর জন্য মডেল পড়ার অনুমতি দিন। সম্ভব হলে প্রকল্পে ২৫ মার্কিন ডলারের বাধ্যতামূলক সীমা দিন। [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. সংস্থায় আলাদা কেনা ক্রেডিট বা স্বয়ংক্রিয় রিচার্জ আছে কি না দেখুন। বরাদ্দ ক্রেডিটের মধ্যে Helper নিজের আনুমানিক খরচ গণনা করে।

## শংসাপত্র দিন ও ব্যক্তিগতভাবে চালু করুন

প্রকল্পের ডিরেক্টরিতে Bash থেকে কমান্ড চালান। নতুন প্রতিটি ডিপ্লয়মেন্ট শেলে তিনটি সেটিং এক্সপোর্ট করুন। ডেটা ও শংসাপত্রের ডিরেক্টরি Docker বিল্ড কনটেক্সটের বাইরে রাখুন।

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

কনটেইনার `/run/secrets`-এ শুধু পড়ার জন্য শংসাপত্র মাউন্ট করে। ব্যক্তিগত চ্যাটে যাচাই কোড পাঠিয়ে কনফিগে মালিকের সংখ্যাসূচক আইডি বসান। নিশ্চিত ক্রেডিট সময়ের জন্য `period_start` ও `period_end` ইউনিক্স সেকেন্ডে বসান। IANA সময় অঞ্চল ঠিক করুন (ডিফল্ট UTC) এবং `public_enabled = false` রাখুন। তিনটি বরাদ্দ মার্কিন সেন্টে এবং মোট সর্বোচ্চ ২,৫০০ সেন্ট। ক্রেডিট কম হলে কমান। ঐচ্ছিক মডেল ফিল্ডগুলো নমুনা কনফিগে আছে। [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

একটি প্রশ্ন, ছবি ও ভয়েস বার্তা পাঠান। পরীক্ষামূলক রিমাইন্ডার নিশ্চিত করুন, Helper আবার চালু করে ব্যক্তিগত চ্যাটে পৌঁছায় কি না দেখুন। বিস্তারিত জানাতে `/remind task and date/time` এবং অপেক্ষমাণ রিমাইন্ডার দেখতে বা বাতিল করতে `/reminders` ব্যবহার করুন।

## সর্বজনীন আলোচনা চালু করুন

1. Helper বন্ধ করে `docker compose run --rm --no-deps helper discover public` চালান। যাচাই কোড পরীক্ষামূলক চ্যানেলে পোস্ট করুন। কোড খোঁজার সময় কমান্ডটি আপডেট গ্রহণ করে। নিয়মিত পর্যবেক্ষণের আগে এটি চালান এবং বিরতি সংক্ষিপ্ত রাখুন।
2. দেখানো চ্যানেল ও গ্রুপ আইডি যাচাই করে কনফিগে দিন। `public_enabled = true` করুন, `doctor` আবার চালিয়ে সার্ভিস শুরু করুন। আসল চ্যানেলে যাওয়ার আগে পরীক্ষামূলক গ্রুপে সাধারণ মন্তব্য, থ্রেডে উত্তর, শুধু মালিকের অনুমোদন, সূত্র ও ব্যক্তিগত সতর্কতা যাচাই করুন।
3. পরীক্ষার অংশগ্রহণকারীদের স্বয়ংক্রিয় প্রক্রিয়াকরণ সম্পর্কে বলুন। প্রকাশনা নিয়ন্ত্রণে `/pause` ও `/resume`, খসড়া ও রিপোর্টের জন্য `/review`, সমস্যা দেখতে `/status` ব্যবহার করুন। বিরতির সময় মডারেশন চলতে থাকে।

## পুনরুদ্ধার ও রক্ষণাবেক্ষণ

- অনিশ্চিত ডেলিভারি নিয়ে নিজে কিছু করার আগে Telegram-এ যাচাই করুন। Helper স্বয়ংক্রিয়ভাবে আবার পাঠায় না। রিস্টার্টেও অপেক্ষমাণ রিমাইন্ডার থাকে। পোলিং ২৪ ঘণ্টা বন্ধ থাকলে কিছু আপডেট Bot API দিয়ে ফেরত পাওয়া নাও যেতে পারে।
- কনটেইনার বন্ধ করে SQLite ডেটাবেস ও তার সঙ্গে মেলা `-wal` ও `-shm` ফাইল একসঙ্গে সুরক্ষিত স্থানে কপি করুন। কনটেইনার আবার চালু করুন। সার্ভিস বন্ধ রেখে একই সেট পুনরুদ্ধার করে `doctor` ও একটি ব্যক্তিগত চ্যাট পরীক্ষা চালান। স্থানীয় নীতি অনুযায়ী পুরনো ব্যাকআপ সরান।
- শংসাপত্র বদলাতে 0600 অনুমতির ফাইলটি প্রতিস্থাপন করে `docker compose up -d --force-recreate helper` চালান। নতুন OpenAI কী যাচাই হয়ে গেলে পুরোনোটি বাতিল করুন। টোকেন ফাঁস হলে BotFather নতুন টোকেন দিতে পারে।
- Rust বিল্ড যাচাই করতে `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` এবং `cargo test --locked` চালান।
