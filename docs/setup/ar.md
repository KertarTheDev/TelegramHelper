# إعداد Helper

[English](../setup.md) · [لغات أخرى](../../README.md#languages)

يعمل Helper عبر Docker Compose على خادم Linux يعمل باستمرار. استخدم حسابًا غير root يمكنه الوصول إلى خدمة Docker التي لا تعيد تعيين UID. اسمح باتصالات HTTPS الصادرة إلى تيليغرام وOpenAI. لا حاجة إلى قواعد للشبكة الواردة.

## تسجيل بوت تيليغرام

1. افتح BotFather وأرسل `/newbot`. اختر اسم عرض واسم مستخدم متاحًا ينتهي بـ bot. ابدأ ببوت منفصل للاختبار. احفظ رمزه في مدير كلمات المرور، ثم افتح محادثته الخاصة وأرسل `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. اربط مجموعة من إعدادات المناقشة في قناة الاختبار. استخدم `/setprivacy` في BotFather لتعطيل خصوصية المجموعات. أضف البوت عضوًا عاديًا يستطيع إرسال الرسائل. إن كان عضوًا قبل تغيير الإعداد، فأزله ثم أضفه من جديد. أبقِ وضع الضيف والتواصل بين البوتات معطّلين. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## الحصول على مفتاح OpenAI

1. اختر مؤسسة API وتحقق من الميزانية ودورة الفوترة. إذا كنت تستخدم رصيد الاشتراك، ففعّل الميزة من ChatGPT **الإعدادات ← الفوترة** ثم تحقق من الرصيد وتاريخ انتهائه في فوترة API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. أنشئ مشروع **Helper**، ثم أنشئ حساب خدمة باسم `helper-bot` من إعدادات **الأعضاء**. احفظ مفتاح المشروع عند ظهوره. اسمح بخدمات Responses وModeration وAudio Transcriptions وقراءة النماذج لأمر `doctor`. إن أمكن، فعّل حدًا ملزمًا للمشروع قدره 25 دولارًا أمريكيًا. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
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

تُحمّل الحاوية بيانات الاعتماد للقراءة فقط تحت `/run/secrets`. أرسل رمز التحقق في محادثة البوت الخاصة وأدخل معرّفات المالك الرقمية في الإعدادات. عيّن `period_start` و`period_end` بثواني Unix للفترة المؤكدة واضبط منطقة IANA الزمنية (UTC افتراضيًا) واترك `public_enabled = false`. المخصصات الثلاثة بالسنت الأمريكي ومجموعها لا يتجاوز 2500 سنت. خفّضها إذا قلّ الرصيد. حقول النماذج الاختيارية في ملف الإعدادات النموذجي. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

أرسل سؤالًا نصيًا وصورة ورسالة صوتية. أكّد تذكيرًا تجريبيًا، ثم أعد تشغيل Helper وتحقق من وصوله في المحادثة الخاصة. استخدم `/remind task and date/time` لتوضيح التفاصيل و`/reminders` لعرض التذكيرات المعلقة أو إلغائها.

## تفعيل المواضيع والسجل في المحادثة الخاصة

فعّل المواضيع الخاصة في BotFather واسمح للمستخدمين بإنشائها إذا ظهر الخيار. أنشئ موضوعًا في محادثة البوت وأرسل `/help` للتحقق من وصول الرد إلى الموضوع نفسه. يجري التحقق من معرّفات المالك في جميع المواضيع. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

عيّن `private_history_messages = 10` في `$HELPER_HOME/config.toml`. القيم المسموحة من 0 إلى 30، والصفر يعطّل السجل. يستخدم Helper حتى هذا العدد من الرسائل السابقة في الموضوع نفسه، بما فيها النصوص والتفريغات الصوتية والردود ذات المحتوى التي أكد تيليغرام تسليمها. يبدأ السجل بالرسائل الجديدة التي يعالجها البوت وتنتهي صلاحية كل رسالة بعد سبعة أيام. لا تدخل الأوامر والتنبيهات التلقائية وإشعارات التذكير المجدولة في السجل. للمحادثة الرئيسية سجل منفصل. تصل التذكيرات المؤكدة إلى الموضوع الأصلي وتنبيهات الإشراف التلقائية إلى المحادثة الرئيسية.

## تفعيل المناقشة العامة

1. أوقف Helper وشغّل `docker compose run --rm --no-deps helper discover public`. انشر رمز التحقق في قناة الاختبار. يستهلك الأمر التحديثات أثناء البحث عن الرمز، فاستخدمه قبل المراقبة العادية وقلّل فترة التوقف.
2. تحقق من معرّفي القناة والمجموعة وأدخلهما في الإعدادات. عيّن `public_enabled = true` وأعد تشغيل `doctor` وابدأ الخدمة. اختبر التعليقات العادية والردود المتداخلة وقصر الموافقة على المالك والاستشهادات والتنبيهات الخاصة في مجموعة الاختبار قبل ربط القناة الفعلية.
3. أخبر المشاركين بالمعالجة الآلية. استخدم `/pause` و`/resume` للتحكم بالنشر، و`/review` لمراجعة المسودات والبلاغات، و`/status` لمشكلات المعالجة أو التسليم. يستمر الإشراف أثناء تعليق النشر. تظل محادثة المالك الخاصة متاحة. تبقى الردود المعتمدة في قائمة الانتظار حتى استئناف النشر ما لم تنته صلاحيتها أو يُعدَّل النقاش الأصلي.

## الاسترداد والصيانة

- راجع تيليغرام قبل معالجة الرسائل التي لم يُحسم تسليمها يدويًا. لا يعيد Helper إرسالها تلقائيًا. تبقى التذكيرات المعلقة بعد إعادة التشغيل. قد يؤدي انقطاع الاستطلاع 24 ساعة إلى فقد تحديثات لا يمكن استردادها عبر Bot API.
- أوقف الحاوية وانسخ قاعدة SQLite وملفي `-wal` و`-shm` المطابقين معًا إلى مكان محمي ثم أعد التشغيل. استعد المجموعة المطابقة والخدمة متوقفة، ثم شغّل `doctor` واختبر المحادثة الخاصة. طبّق سياسة الاحتفاظ المحلية على النسخ.
- لتبديل بيانات اعتماد، استبدل ملفها المحمي بصلاحية 0600 وأعد إنشاء الحاوية بأمر `docker compose up -d --force-recreate helper`. ألغِ مفتاح OpenAI القديم بعد التحقق من الجديد. يستطيع BotFather إصدار رمز جديد إذا تسرّب رمز البوت.
- تحقق من بناء Rust عبر `cargo fmt --check` و`cargo clippy --locked --all-targets -- -D warnings` و`cargo test --locked`.
