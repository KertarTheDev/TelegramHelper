# إعداد Helper

[English](../setup.md) · [لغات أخرى](../../README.md#languages) · [Ubuntu](../upgrade.md)

يعمل Helper عبر Docker Compose على خادم Linux يعمل باستمرار. استخدم حسابًا غير root يمكنه الوصول إلى خدمة Docker التي لا تعيد تعيين UID. اسمح باتصالات HTTPS الصادرة إلى تيليغرام وOpenAI. لا حاجة إلى قواعد للشبكة الواردة.

## تسجيل بوت تيليغرام

1. افتح BotFather وأرسل `/newbot`. اختر اسم عرض واسم مستخدم متاحًا ينتهي بـ bot. ابدأ ببوت منفصل للاختبار. احفظ رمزه في مدير كلمات المرور، ثم افتح محادثته الخاصة وأرسل `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)

## الحصول على مفتاح OpenAI

1. اختر مؤسسة API وتحقق من الميزانية ودورة الفوترة. إذا كنت تستخدم رصيد الاشتراك، ففعّل الميزة من ChatGPT **الإعدادات ← الفوترة** ثم تحقق من الرصيد وتاريخ انتهائه في فوترة API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. أنشئ مشروع **Helper**، ثم أنشئ حساب خدمة باسم `helper-bot` من إعدادات **الأعضاء**. احفظ مفتاح المشروع عند ظهوره. اسمح بخدمات Responses وAudio Transcriptions وقراءة النماذج لأمر `doctor`. إن أمكن، فعّل حدًا ملزمًا للمشروع قدره 100 دولارًا أمريكيًا. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. تحقق مما إذا كانت المؤسسة اشترت رصيدًا منفصلًا أو فعّلت الشحن التلقائي. يتتبّع Helper استخدامه المقدّر ضمن حصته من الرصيد الممنوح.

## توفير بيانات الاعتماد والبدء في المحادثة الخاصة

شغّل الأوامر في Bash من مجلد المشروع. صدّر الإعدادات الثلاثة في كل جلسة نشر جديدة. احفظ البيانات وبيانات الاعتماد خارج سياق بناء Docker.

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

تُحمّل الحاوية بيانات الاعتماد للقراءة فقط تحت `/run/secrets`. أرسل رمز التحقق في محادثة البوت الخاصة وأدخل معرّفات المالك الرقمية في الإعدادات. للتجديد الشهري، اضبط `period_start = 0` و`period_end = 0`. استخدم توقيت Unix للفترة الثابتة فقط. [config.toml](../setup.md#budget-and-upgrade-settings) · `timezone = "UTC"` · `private_cents = 5000`

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

أرسل سؤالًا نصيًا وصورة ورسالة صوتية. جدول تذكيرًا تجريبيًا، ثم أعد تشغيل Helper وتحقق من وصوله في المحادثة الخاصة. استخدم `/remind task and date/time` لتوضيح التفاصيل و`/reminders` لعرض التذكيرات المعلقة أو إلغائها.

## تفعيل المواضيع والسجل في المحادثة الخاصة

فعّل المواضيع للمحادثات الخاصة بالبوت في BotFather. أرسل سؤالاً أو صورة أو رسالة صوتية في المحادثة الرئيسية مع البوت لإنشاء موضوع تلقائيًا. استخدم زر فتح الموضوع وأرسل المتابعات هناك لاستخدام سجل ذلك الموضوع. ترد الأوامر مثل `/help` في المحادثة أو الموضوع الحالي. يُتحقق من معرّف المالك في كل موضوع. عند تعطيل المواضيع يستخدم البوت المحادثة الرئيسية. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

[`private_history_tokens = 1050000`](../setup.md#models-and-topic-context) · سجل كل موضوع محدود بعدد الرموز لمدة سبعة أيام. القيمة 0 تعطّل الذاكرة. يعرض الأمر `/status` الاستخدام التقريبي.
في المحادثة الخاصة بالمالك، أرسل `/image <description>` لإنشاء صورة JPEG واحدة بدقة 1024×1024 وبجودة عالية. لتعديل صورة، ضع `/edit <changes>` في وصفها أو استخدم الأمر ردًا على صورة في الموضوع نفسه. فعّل إنشاء الصور لمشروع API واسمح بالوصول إلى نقطتي نهاية الإنشاء والتعديل إذا كان المفتاح مقيّدًا. يعرض كل رد تكلفته التقديرية. وتعرض رسالة مثبتة في المحادثة الخاصة الرئيسية ميزانية Helper الخاصة المتبقية.

للإنشاء من صورة مرجعية أو تعديل صورة، اكتب التعليمات في وصفها أو أرسل الصورة ثم تابع في الموضوع نفسه. استخدم `/image` للإنشاء و`/edit` للتعديل. للاحتفاظ بالتفاصيل والتعديلات، اطلب إنشاء صورة جديدة من الصفر في الموضوع نفسه.
استخدم `/new` أو أزرار الموضوع، أو اطلب بالنص أو الصوت. يبحث Helper في الأسئلة الحالية قبل الرد بروابط. اسمح بـ Decisions وChat Completions للمفاتيح المقيّدة لتوجيه الطلبات والرد الصوتي. اسأل عن الصورة بلا وصف في الموضوع نفسه. يحذف التسجيل المعاد توجيهه بعد تسليم النص فقط. تُجدول التذكيرات الواضحة فورًا.

## الاسترداد والصيانة

- راجع تيليغرام قبل معالجة الرسائل التي لم يُحسم تسليمها يدويًا. لا يعيد Helper إرسالها تلقائيًا. تبقى التذكيرات المعلقة بعد إعادة التشغيل. قد يؤدي انقطاع الاستطلاع 24 ساعة إلى فقد تحديثات لا يمكن استردادها عبر Bot API.
- أوقف الحاوية وانسخ قاعدة SQLite وملفي `-wal` و`-shm` المطابقين معًا إلى مكان محمي ثم أعد التشغيل. استعد المجموعة المطابقة والخدمة متوقفة، ثم شغّل `doctor` واختبر المحادثة الخاصة. طبّق سياسة الاحتفاظ المحلية على النسخ.
- لتبديل بيانات اعتماد، استبدل ملفها المحمي بصلاحية 0600 وأعد إنشاء الحاوية بأمر `docker compose up -d --force-recreate helper`. ألغِ مفتاح OpenAI القديم بعد التحقق من الجديد. يستطيع BotFather إصدار رمز جديد إذا تسرّب رمز البوت.
- تحقق من بناء Rust عبر `cargo fmt --check` و`cargo clippy --locked --all-targets -- -D warnings` و`cargo test --locked`.
