# Helper کی ترتیب

[English](../setup.md) · [دیگر زبانیں](../../README.md#languages) · [Ubuntu](../upgrade.md)

Helper مسلسل چلنے والے Linux سرور پر Docker Compose کے ذریعے چلتا ہے۔ غیر root اکاؤنٹ استعمال کریں جسے UID کی نئی میپنگ کے بغیر Docker daemon تک رسائی ہو۔ Telegram اور OpenAI کے لیے باہر جانے والے HTTPS کنکشن کی اجازت دیں۔ اندر آنے والے کنکشن کے لیے نیٹ ورک قواعد درکار نہیں۔

## Telegram بوٹ رجسٹر کریں

1. BotFather کھولیں اور `/newbot` بھیجیں۔ دکھائی دینے والا نام اور bot پر ختم ہونے والا دستیاب صارف نام منتخب کریں۔ الگ آزمائشی بوٹ سے شروع کریں۔ اس کا ٹوکن پاس ورڈ مینیجر میں محفوظ کریں، پھر بوٹ کی نجی گفتگو کھول کر `/start` بھیجیں۔ [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## OpenAI کلید حاصل کریں

1. ایک API تنظیم منتخب کریں اور اس کا بجٹ اور بلنگ دورانیہ دیکھیں۔ سبسکرپشن کے کریڈٹس ہوں تو ChatGPT کی **ترتیبات ← بلنگ** میں فائدہ فعال کریں، پھر API بلنگ میں بیلنس اور اختتامی تاریخ دیکھیں۔ [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. **Helper** پروجیکٹ بنائیں اور **ممبرز** میں `helper-bot` سروس اکاؤنٹ بنائیں۔ سامنے آنے والی پروجیکٹ کلید محفوظ کریں۔ Responses، Audio Transcriptions اور `doctor` کے لیے ماڈل پڑھنے کی اجازت دیں۔ دستیاب ہو تو 100 امریکی ڈالر کی پروجیکٹ حد نافذ کریں۔ [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

کنٹینر اسناد کو `/run/secrets` میں صرف پڑھنے کے لیے لگاتا ہے۔ تصدیقی کوڈ بوٹ کی نجی گفتگو میں بھیجیں اور مالک کے عددی IDs ترتیب میں درج کریں۔ ماہانہ تجدید کے لیے `period_start = 0` اور `period_end = 0` رکھیں۔ یونکس وقت صرف مقررہ مدت کے لیے استعمال کریں۔ [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

تحریری سوال، تصویر اور صوتی پیغام بھیجیں۔ آزمائشی یاد دہانی مقرر کریں، Helper دوبارہ چلائیں اور نجی گفتگو میں وصولی دیکھیں۔ وضاحت کے لیے `/remind task and date/time` اور زیر التوا یاد دہانی دیکھنے یا منسوخ کرنے کے لیے `/reminders` استعمال کریں۔

## نجی موضوعات اور تاریخ فعال کریں

BotFather میں بوٹ کی نجی گفتگو کے موضوعات فعال کریں۔ خودکار طور پر موضوع بنانے کے لیے بوٹ کی مرکزی گفتگو میں سوال، تصویر یا صوتی پیغام بھیجیں۔ بٹن سے موضوع کھولیں اور اگلے پیغامات وہیں بھیجیں تاکہ اس موضوع کی تاریخ استعمال ہو۔ `/help` جیسی کمانڈ کا جواب موجودہ گفتگو یا موضوع میں آتا ہے۔ ہر موضوع میں مالک کی شناخت کی جانچ ہوتی ہے۔ موضوعات بند ہوں تو بوٹ مرکزی گفتگو استعمال کرتا ہے۔ [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · ہر موضوع کی سات دن کی تاریخ ٹوکن کی حد کے اندر رہتی ہے۔ 0 سے یادداشت بند ہوتی ہے۔ تخمینہ دیکھنے کے لیے `/status` بھیجیں۔
مالک کی نجی گفتگو میں اعلیٰ معیار کا ایک 1024×1024 JPEG بنانے کے لیے `/image <description>` بھیجیں۔ تصویر میں تبدیلی کے لیے اس کے کیپشن میں `/edit <changes>` لکھیں یا اسی موضوع میں کسی تصویر کا جواب اس کمانڈ سے دیں۔ API منصوبے میں تصویر بنانا فعال کریں اور محدود کلید کو تصاویر بنانے اور بدلنے کے اینڈ پوائنٹس کی اجازت دیں۔ ہر جواب میں اس کی تخمینی OpenAI لاگت دکھتی ہے۔ مرکزی نجی گفتگو میں پن شدہ پیغام Helper کے نجی بجٹ کا باقی حصہ دکھاتا ہے۔

حوالے سے تصویر بنانے یا تصویر بدلنے کے لیے ہدایات کیپشن میں لکھیں، یا تصویر کے بعد اسی موضوع میں بھیجیں۔ بنانے کے لیے `/image` اور تبدیل کرنے کے لیے `/edit` استعمال کریں۔ تفصیل اور اصلاحات برقرار رکھنے کے لیے اسی موضوع میں شروع سے نئی تصویر بنانے کو کہیں۔
`/new`، موضوع کے بٹن یا تحریری اور صوتی درخواست استعمال کریں۔ Helper تازہ معلومات تلاش کرکے روابط کے ساتھ جواب دیتا ہے۔ محدود کلیدوں میں Decisions اور Chat Completions کی اجازت دیں۔ بغیر کیپشن کی تصویر کے بارے میں اسی موضوع میں پوچھیں۔ آگے بھیجی گئی آواز متن پہنچنے کے بعد حذف ہوتی ہے۔ واضح یاد دہانی فوراً مقرر ہوتی ہے۔

## بحالی اور دیکھ بھال

- دستی کارروائی سے پہلے غیر یقینی ترسیل کو Telegram میں دیکھیں۔ Helper انہیں خود بخود دوبارہ نہیں بھیجتا۔ زیر التوا یاد دہانیاں دوبارہ آغاز کے بعد رہتی ہیں۔ 24 گھنٹے پولنگ رک جائے تو کچھ اپ ڈیٹس Bot API سے واپس نہیں مل سکتیں۔
- مطابقت رکھنے والی نقل کے لیے کنٹینر روک کر SQLite ڈیٹابیس اور متعلقہ `-wal` اور `-shm` فائلیں محفوظ جگہ اکٹھی نقل کریں، پھر دوبارہ چلائیں۔ بحالی کے لیے سروس بند کر کے اسی سیٹ کی فائلیں واپس رکھیں، `doctor` چلائیں اور نجی گفتگو جانچیں۔ نقل کی میعاد مقامی پالیسی کے مطابق رکھیں۔
- اسناد بدلنے کے لیے 0600 اجازت والی فائل تبدیل کریں اور `docker compose up -d --force-recreate helper` سے کنٹینر دوبارہ بنائیں۔ نئی OpenAI کلید کی جانچ کے بعد پرانی منسوخ کریں۔ ٹوکن ظاہر ہو جائے تو BotFather نیا جاری کر سکتا ہے۔
- Rust بلڈ کی جانچ `cargo fmt --check`، `cargo clippy --locked --all-targets -- -D warnings` اور `cargo test --locked` سے کریں۔
