## Files. Missing translations use the English catalog.

tools-files-list = عمليات نقل الملفات

tools-files-start = تنزيل ملف عبر FTP أو FTPS أو SFTP

tools-files-status = فحص المهمة

tools-files-pause = إيقاف مؤقت وإتمام كتابة الملف الجزئي على القرص

tools-files-resume = الاستئناف من نقطة الحفظ المؤكدة

tools-files-restart = بدء تنزيل الملف الجزئي مجددًا من الصفر

tools-files-retire = إزالة السجل مع الاحتفاظ بالملفات

tools-files-capabilities = فحص البروتوكولات المتاحة

tools-files-username = اسم المستخدم على الخادم (فارغ لاتصال FTP المجهول)

tools-files-pin = بصمة SHA-256 لمفتاح خادم SSH

tools-files-key = مفتاح SSH خاص محلي (اختياري)

tools-files-ca = مرجع شهادات موثوق لاتصال FTPS (اختياري)

tools-files-tls = وضع FTPS (ضمني أو صريح)

tools-files-max = الحد الأقصى لحجم هذا الملف بالبايت

tools-files-job = { $id } · { $protocol } · { $state } · البايتات المؤكدة: { $bytes }

tools-files-queued = قيد الانتظار

tools-files-running = جارٍ النقل

tools-files-paused = متوقف مؤقتًا

tools-files-interrupted = منقطع

tools-files-failed = يتطلب تدخّلًا

tools-files-ready = بانتظار النشر

tools-files-completed = مكتمل

tools-files-empty = لا توجد عمليات نقل ملفات في هذا الملف الشخصي.

tools-files-platform-available = النشر الآمن متاح

tools-files-platform-pending = لم يُتحقَّق بعد من النشر على هذه المنصة

tools-files-verified = تطابق SHA-256 مع القيمة المرجعية

tools-files-calculated = حُسبت بصمة SHA-256 محليًا

tools-files-retired = أزيل السجل

tools-files-partial = تم الاحتفاظ بالملف الجزئي على القرص

tools-files-fix-input = تحقّق من البروتوكول والمسار المطلق ووضع TLS وحقول التفويض.

tools-files-fix-host-pin-required = أدخل بصمة SHA-256 لمفتاح المضيف التي حصلت عليها من مسؤول خادم SSH.

tools-files-fix-login-required = أدخل اسم المستخدم واختر حسابًا مصرحًا له أو مفتاحًا خاصًا محليًا.

tools-files-fix-cleartext-credentials = استخدم FTPS أو SFTP لإرسال كلمة مرور إلى عنوان خارج الواجهة المحليّة الراجعة.

tools-files-fix-explicit-port = حدّد منفذ AUTH TLS في عنوان ftps://، وعادةً ما يكون 21.

tools-files-fix-backend-unavailable = تحقّق من إصدار curl في النظام ومن البروتوكولات المدرجة ضمن الإمكانات المتاحة.

tools-files-fix-platform = يتطلب النشر باستخدام مقبض الملف تحققًا على هذه المنصة.

tools-files-fix-peer-identity = تحقّق عبر قناة مستقلة من مرجع الشهادات أو اسم TLS أو بصمة مفتاح مضيف SSH.

tools-files-fix-tls = تحقّق من منفذ FTPS والوضع الضمني أو الصريح وسلسلة الشهادات.

tools-files-fix-authentication = تحقّق من اسم المستخدم والحساب أو المفتاح الخاص قبل إعادة المحاولة.

tools-files-fix-not-found = تحقّق من مسار الملف البعيد ومن أذونات المستخدم على الخادم.

tools-files-fix-resume-unsupported = رفض الخادم موضع الاستئناف. راجع ملفك الجزئي ثم أعد التنزيل من الصفر.

tools-files-fix-identity-changed = تغيّر الملف الجزئي أو المصدر. راجع المجموع الاختباري قبل البدء مجددًا.

tools-files-fix-restart-required = راجع ملفك الجزئي وأعد التنزيل من الصفر للحصول على الملف كاملًا.

tools-files-fix-sha256-mismatch = يختلف الملف المستلَم عن قيمة SHA-256 المرجعية. تحقّق من المصدر والبصمة قبل البدء مجددًا.

tools-files-fix-output-exists = احتفظ بالملف الموجود أو انقله. يعيد الاستئناف محاولة النشر دون نقل بيانات الملف مجددًا.

tools-files-fix-publication-ready = استأنف لنشر الملف الذي جرى تحضيره على القرص.

tools-files-fix-limit = تحقّق من حصة البايتات وعدد الجلسات والمهام في هذا الملف الشخصي.

tools-files-fix-storage = تحقّق من المساحة المتاحة والأذونات وسلامة دفتر عمليات الملف الشخصي.

tools-files-fix-profile-version = حدّث Liquid لفتح هذا الإصدار من دفتر عمليات الملف الشخصي.

tools-files-fix-rate-changed = تغيّر حدّ معدل النقل. استأنف بالحدّ الجديد أو ابدأ من الصفر إذا لم تتوفر قيمة مرجعية للمجموع الاختباري.

tools-files-fix-id-conflict = استخدم معرّف طلب جديدًا إذا تغيّرت المعلمات.

tools-files-fix-active = أوقف هذه الجلسة مؤقتًا قبل إزالة سجل المهمة.

tools-files-fix-job-missing = افحص قائمة عمليات نقل الملفات في هذا الملف الشخصي.

tools-files-fix-paused = افحص نقطة الحفظ للمهمة ثم استأنف عندما تصبح جاهزًا.

tools-files-fix-transport = تحقّق من الاتصال والخادم قبل الاستئناف من نقطة الحفظ.
