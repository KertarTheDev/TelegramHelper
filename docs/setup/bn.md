# Helper সেটআপ করুন

[English](../setup.md) · [অন্যান্য ভাষা](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper সবসময় চালু থাকা Linux সার্ভারে Docker Compose দিয়ে চলে। UID পুনর্ম্যাপিং ছাড়া Docker ডিমনে প্রবেশাধিকার আছে এমন নন-root অ্যাকাউন্ট ব্যবহার করুন। Telegram ও OpenAI-তে আউটবাউন্ড HTTPS চালু রাখুন। ইনবাউন্ড নেটওয়ার্ক নিয়ম দরকার নেই।

## Telegram বট নিবন্ধন

1. BotFather খুলে `/newbot` পাঠান। দেখানোর নাম এবং bot দিয়ে শেষ হয় এমন একটি অব্যবহৃত ব্যবহারকারীর নাম বেছে নিন। আলাদা পরীক্ষামূলক বট দিয়ে শুরু করুন। টোকেনটি পাসওয়ার্ড ম্যানেজারে রাখুন, বটের ব্যক্তিগত চ্যাট খুলে `/start` পাঠান। [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## OpenAI কী পান

1. একটি API সংস্থা বেছে নিয়ে বাজেট ও বিলিং সময়সীমা যাচাই করুন। সাবস্ক্রিপশনের ক্রেডিট ব্যবহার করলে ChatGPT-এর **সেটিংস → বিলিং** থেকে সুবিধাটি সক্রিয় করুন। API বিলিংয়ে ব্যালান্স ও মেয়াদ দেখুন। [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** প্রকল্প খুলে **সদস্য** সেটিংসে `helper-bot` সার্ভিস অ্যাকাউন্ট তৈরি করুন। দেখানো প্রকল্প কী সেভ করুন। Responses, Audio Transcriptions এবং `doctor`-এর জন্য মডেল পড়ার অনুমতি দিন। সম্ভব হলে প্রকল্পে ১০০ মার্কিন ডলারের বাধ্যতামূলক সীমা দিন। [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

কনটেইনার `/run/secrets`-এ শুধু পড়ার জন্য শংসাপত্র মাউন্ট করে। ব্যক্তিগত চ্যাটে যাচাই কোড পাঠিয়ে কনফিগে মালিকের সংখ্যাসূচক আইডি বসান। মাসিক নবায়নের জন্য `period_start = 0` ও `period_end = 0` রাখুন। শুধু নির্দিষ্ট মেয়াদের জন্য Unix সময় দিন। [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

একটি প্রশ্ন, ছবি ও ভয়েস বার্তা পাঠান। পরীক্ষামূলক রিমাইন্ডার নির্ধারণ করুন, Helper আবার চালু করে ব্যক্তিগত চ্যাটে পৌঁছায় কি না দেখুন। বিস্তারিত জানাতে `/remind task and date/time` এবং অপেক্ষমাণ রিমাইন্ডার দেখতে বা বাতিল করতে `/reminders` ব্যবহার করুন।

## ব্যক্তিগত টপিক ও ইতিহাস চালু করুন

BotFather-এ বটের ব্যক্তিগত চ্যাটের টপিক চালু করুন। স্বয়ংক্রিয়ভাবে টপিক খুলতে বটের মূল চ্যাটে প্রশ্ন, ছবি বা ভয়েস বার্তা পাঠান। টপিক খোলার বোতাম ব্যবহার করে সেখানে পরের বার্তাগুলি পাঠান, যাতে ওই টপিকের ইতিহাস ব্যবহৃত হয়। `/help`-এর মতো কমান্ড বর্তমান চ্যাট বা টপিকেই উত্তর দেয়। সব টপিকে মালিকের আইডি যাচাই করা হয়। টপিক বন্ধ থাকলে মূল চ্যাট ব্যবহৃত হয়। [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · প্রতি বিষয়ের সাত দিনের ইতিহাস টোকেন দিয়ে সীমিত। 0 দিলে স্মৃতি বন্ধ হয়। আনুমানিক ব্যবহার দেখতে `/status` পাঠান।
মালিকের ব্যক্তিগত চ্যাটে একটি উচ্চ মানের 1024×1024 JPEG তৈরি করতে `/image <description>` পাঠান। ছবি সম্পাদনা করতে ক্যাপশনে `/edit <changes>` দিন বা একই টপিকে ছবির জবাবে কমান্ডটি পাঠান। API প্রকল্পে ছবি তৈরি চালু করুন এবং কী সীমাবদ্ধ হলে ছবি তৈরি ও সম্পাদনার এন্ডপয়েন্টে প্রবেশাধিকার দিন। প্রতিটি উত্তরে আনুমানিক OpenAI খরচ দেখা যায়। মূল ব্যক্তিগত চ্যাটের পিন করা বার্তায় Helper-এর অবশিষ্ট ব্যক্তিগত বাজেট দেখা যায়।

রেফারেন্স থেকে ছবি বানাতে বা ছবি সম্পাদনা করতে ক্যাপশনে নির্দেশ দিন, অথবা ছবি পাঠিয়ে একই টপিকে পরে নির্দেশ দিন। নতুন ছবির জন্য `/image` ও সম্পাদনার জন্য `/edit` ব্যবহার করুন। আগের বিবরণ ও সংশোধন রেখে নতুন ছবি চাইলে একই বিষয়ে শুরু থেকে আঁকতে বলুন।
`/new` বা টপিকের বোতাম ব্যবহার করুন, অথবা লিখে বা বলে অনুরোধ করুন। Helper বর্তমান তথ্য খুঁজে লিঙ্কসহ উত্তর দেয়। সীমাবদ্ধ OpenAI কীতে Decisions ও Chat Completions অনুমোদন করুন। ক্যাপশনহীন ছবি সম্পর্কে একই টপিকে প্রশ্ন করুন। ফরওয়ার্ড করা অডিও ট্রান্সক্রিপ্ট পৌঁছালেই মুছে যায়। স্পষ্ট রিমাইন্ডার সঙ্গে সঙ্গে নির্ধারিত হয়।

## পুনরুদ্ধার ও রক্ষণাবেক্ষণ

- অনিশ্চিত ডেলিভারি নিয়ে নিজে কিছু করার আগে Telegram-এ যাচাই করুন। Helper স্বয়ংক্রিয়ভাবে আবার পাঠায় না। রিস্টার্টেও অপেক্ষমাণ রিমাইন্ডার থাকে। পোলিং ২৪ ঘণ্টা বন্ধ থাকলে কিছু আপডেট Bot API দিয়ে ফেরত পাওয়া নাও যেতে পারে।
- কনটেইনার বন্ধ করে SQLite ডেটাবেস ও তার সঙ্গে মেলা `-wal` ও `-shm` ফাইল একসঙ্গে সুরক্ষিত স্থানে কপি করুন। কনটেইনার আবার চালু করুন। সার্ভিস বন্ধ রেখে একই সেট পুনরুদ্ধার করে `doctor` ও একটি ব্যক্তিগত চ্যাট পরীক্ষা চালান। স্থানীয় নীতি অনুযায়ী পুরনো ব্যাকআপ সরান।
- শংসাপত্র বদলাতে 0600 অনুমতির ফাইলটি প্রতিস্থাপন করে `docker compose up -d --force-recreate helper` চালান। নতুন OpenAI কী যাচাই হয়ে গেলে পুরোনোটি বাতিল করুন। টোকেন ফাঁস হলে BotFather নতুন টোকেন দিতে পারে।
- Rust বিল্ড যাচাই করতে `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` এবং `cargo test --locked` চালান।
