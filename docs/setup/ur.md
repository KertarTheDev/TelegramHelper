# Helper کی ترتیب

[English](../setup.md) · [دیگر زبانیں](../../README.md#languages)

Helper مسلسل چلنے والے Linux سرور پر Docker Compose کے ذریعے چلتا ہے۔ غیر root اکاؤنٹ استعمال کریں جسے UID کی نئی میپنگ کے بغیر Docker daemon تک رسائی ہو۔ Telegram اور OpenAI کے لیے باہر جانے والے HTTPS کنکشن کی اجازت دیں۔ اندر آنے والے کنکشن کے لیے نیٹ ورک قواعد درکار نہیں۔

## Telegram بوٹ رجسٹر کریں

1. BotFather کھولیں اور `/newbot` بھیجیں۔ دکھائی دینے والا نام اور bot پر ختم ہونے والا دستیاب صارف نام منتخب کریں۔ الگ آزمائشی بوٹ سے شروع کریں۔ اس کا ٹوکن پاس ورڈ مینیجر میں محفوظ کریں، پھر بوٹ کی نجی گفتگو کھول کر `/start` بھیجیں۔ [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. آزمائشی چینل کی گفتگو کی ترتیبات میں گروپ منسلک کریں۔ BotFather میں `/setprivacy` سے گروپ پرائیویسی موڈ بند کریں۔ بوٹ کو عام رکن کے طور پر شامل کریں اور پیغام بھیجنے کی اجازت دیں۔ اگر ترتیب بدلتے وقت وہ پہلے سے رکن تھا تو اسے ہٹا کر دوبارہ شامل کریں۔ مہمان موڈ اور بوٹس کے درمیان رابطہ بند رکھیں۔ [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## OpenAI کلید حاصل کریں

1. ایک API تنظیم منتخب کریں اور اس کا بجٹ اور بلنگ دورانیہ دیکھیں۔ سبسکرپشن کے کریڈٹس ہوں تو ChatGPT کی **ترتیبات ← بلنگ** میں فائدہ فعال کریں، پھر API بلنگ میں بیلنس اور اختتامی تاریخ دیکھیں۔ [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** پروجیکٹ بنائیں اور **ممبرز** میں `helper-bot` سروس اکاؤنٹ بنائیں۔ سامنے آنے والی پروجیکٹ کلید محفوظ کریں۔ Responses، Moderation، Audio Transcriptions اور `doctor` کے لیے ماڈل پڑھنے کی اجازت دیں۔ دستیاب ہو تو 25 امریکی ڈالر کی پروجیکٹ حد نافذ کریں۔ [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. دیکھیں کہ تنظیم کے پاس الگ سے خریدے ہوئے کریڈٹس یا خودکار ری چارج موجود ہیں۔ Helper مختص کریڈٹ میں اپنے اندازاً استعمال کا حساب رکھتا ہے۔

## اسناد مہیا کریں اور نجی گفتگو شروع کریں

کمانڈز پروجیکٹ ڈائریکٹری میں Bash سے چلائیں۔ ہر نئی تعیناتی شیل میں تینوں ترتیبات ایکسپورٹ کریں۔ ڈیٹا اور اسناد کی ڈائریکٹری کو Docker کے بلڈ سیاق سے باہر رکھیں۔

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

کنٹینر اسناد کو `/run/secrets` میں صرف پڑھنے کے لیے لگاتا ہے۔ تصدیقی کوڈ بوٹ کی نجی گفتگو میں بھیجیں اور مالک کے عددی IDs ترتیب میں درج کریں۔ تصدیق شدہ مدت کے لیے `period_start` اور `period_end` یونکس سیکنڈ میں لکھیں، IANA ٹائم زون منتخب کریں (طے شدہ UTC)، اور `public_enabled = false` رکھیں۔ تینوں مختص رقوم امریکی سینٹ میں ہیں اور کل زیادہ سے زیادہ 2,500 ہیں۔ بیلنس کم ہو تو انہیں کم کریں۔ اختیاری ماڈل فیلڈز نمونہ ترتیب میں ہیں۔ [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

تحریری سوال، تصویر اور صوتی پیغام بھیجیں۔ آزمائشی یاد دہانی کی تصدیق کریں، Helper دوبارہ چلائیں اور نجی گفتگو میں وصولی دیکھیں۔ وضاحت کے لیے `/remind task and date/time` اور زیر التوا یاد دہانی دیکھنے یا منسوخ کرنے کے لیے `/reminders` استعمال کریں۔

## نجی موضوعات اور تاریخ فعال کریں

BotFather میں نجی گفتگو کے موضوعات فعال کریں اور آپشن دکھائی دے تو صارفین کو موضوع بنانے دیں۔ بوٹ کی گفتگو میں موضوع بنا کر `/help` بھیجیں اور اسی موضوع میں جواب دیکھیں۔ مالک کے IDs کی جانچ ہر موضوع پر ہوتی ہے۔ [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

`$HELPER_HOME/config.toml` میں `private_history_messages = 10` مقرر کریں۔ حد 0 سے 30 ہے اور صفر تاریخ بند کرتا ہے۔ Helper اسی موضوع کے اتنے سابقہ پیغامات تک استعمال کرتا ہے، جیسے متن، صوتی نقل اور وہ مفید جوابات جن کی ترسیل Telegram نے تصدیق کی۔ تاریخ نئے پراسیس شدہ پیغامات سے شروع ہوتی ہے اور سات دن بعد ختم ہوتی ہے۔ کمانڈز، خودکار انتباہات اور طے شدہ یاد دہانی کی اطلاعات شامل نہیں۔ مرکزی گفتگو کی تاریخ الگ ہے۔ تصدیق شدہ یاد دہانیاں اصل موضوع میں اور خودکار نگرانی انتباہات مرکزی گفتگو میں آتے ہیں۔

## عوامی گفتگو فعال کریں

1. Helper روکیں اور `docker compose run --rm --no-deps helper discover public` چلائیں۔ تصدیقی کوڈ آزمائشی چینل میں پوسٹ کریں۔ کمانڈ کوڈ ڈھونڈنے کے دوران اپ ڈیٹس استعمال کرتی ہے، اس لیے اسے معمول کی نگرانی سے پہلے چلائیں اور وقفہ مختصر رکھیں۔
2. دکھائے گئے چینل اور گروپ IDs کی تصدیق کر کے انہیں ترتیب میں درج کریں۔ `public_enabled = true` رکھیں، `doctor` دوبارہ چلائیں اور سروس شروع کریں۔ اصل چینل سے پہلے آزمائشی گروپ میں عام تبصرے، جوابات کی شاخیں، صرف مالک کی منظوری، حوالہ جات اور نجی انتباہات جانچیں۔
3. شرکا کو خودکار پراسیسنگ بتائیں۔ اشاعت کے لیے `/pause` اور `/resume`، مسودوں اور رپورٹس کے لیے `/review`، اور پراسیسنگ یا ترسیل کے مسئلوں کے لیے `/status` استعمال کریں۔ وقفے کے دوران نگرانی جاری رہتی ہے۔ مالک کی نجی گفتگو بھی چلتی رہتی ہے۔ منظور شدہ جوابات دوبارہ اشاعت تک قطار میں رہتے ہیں، بشرطیکہ میعاد باقی ہو اور اصل گفتگو میں ترمیم نہ ہوئی ہو۔

## بحالی اور دیکھ بھال

- دستی کارروائی سے پہلے غیر یقینی ترسیل کو Telegram میں دیکھیں۔ Helper انہیں خود بخود دوبارہ نہیں بھیجتا۔ زیر التوا یاد دہانیاں دوبارہ آغاز کے بعد رہتی ہیں۔ 24 گھنٹے پولنگ رک جائے تو کچھ اپ ڈیٹس Bot API سے واپس نہیں مل سکتیں۔
- مطابقت رکھنے والی نقل کے لیے کنٹینر روک کر SQLite ڈیٹابیس اور متعلقہ `-wal` اور `-shm` فائلیں محفوظ جگہ اکٹھی نقل کریں، پھر دوبارہ چلائیں۔ بحالی کے لیے سروس بند کر کے اسی سیٹ کی فائلیں واپس رکھیں، `doctor` چلائیں اور نجی گفتگو جانچیں۔ نقل کی میعاد مقامی پالیسی کے مطابق رکھیں۔
- اسناد بدلنے کے لیے 0600 اجازت والی فائل تبدیل کریں اور `docker compose up -d --force-recreate helper` سے کنٹینر دوبارہ بنائیں۔ نئی OpenAI کلید کی جانچ کے بعد پرانی منسوخ کریں۔ ٹوکن ظاہر ہو جائے تو BotFather نیا جاری کر سکتا ہے۔
- Rust بلڈ کی جانچ `cargo fmt --check`، `cargo clippy --locked --all-targets -- -D warnings` اور `cargo test --locked` سے کریں۔
