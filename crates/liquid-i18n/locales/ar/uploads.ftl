## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = وجهات الرفع

tools-uploads-op-add-destination = إعداد وجهة

tools-uploads-op-remove-destination = إزالة الوجهة

tools-uploads-op-start = رفع ملف محلي

tools-uploads-op-jobs = مراحل الرفع

tools-uploads-op-status = فحص عملية الرفع

tools-uploads-op-pause = إيقاف الرفع مؤقتًا

tools-uploads-op-resume = استئناف الرفع

tools-uploads-op-abort = إلغاء الرفع وتنظيف البيانات المؤقتة على الخادم

tools-uploads-op-confirm-remote = التحقق من نتيجة MOVE غير المؤكدة واعتمادها

tools-uploads-op-retire = إزالة السجل مع الاحتفاظ بالملفات

tools-uploads-op-publish-link = إنشاء نسخة مؤقتة للمشاركة

tools-uploads-op-links = روابط المشاركة

tools-uploads-op-reveal-link = إظهار رابط الوصول الذي يمنح الصلاحية لحامله

tools-uploads-op-revoke-link = إبطال الرابط وإزالة نسخته

tools-uploads-field-request-id = معرّف الطلب (اختياري)

tools-uploads-field-label = اسم الوجهة

tools-uploads-field-backend = بروتوكول التخزين

tools-uploads-field-base = عنوان URL لحاوية S3 أو لمجموعة WebDAV موجودة

tools-uploads-field-account = معرّف UUID للحساب المصرّح له على هذا الأصل

tools-uploads-field-username = اسم مستخدم WebDAV أو معرّف مفتاح الوصول إلى S3

tools-uploads-field-region = منطقة S3 (لـ S3 فقط)

tools-uploads-field-allow-links = السماح بروابط S3 القابلة للإبطال

tools-uploads-field-source = الملف المحلي

tools-uploads-field-key = مفتاح الكائن النسبي

tools-uploads-field-sha256 = قيمة SHA-256 المتوقعة (اختيارية)

tools-uploads-field-id = المعرّف

tools-uploads-field-destination = معرّف الوجهة

tools-uploads-field-expires-seconds = مدة الصلاحية بالثواني (60–86400)

tools-uploads-no-items = لا توجد سجلات

tools-uploads-total = حجم المصدر بالبايت

tools-uploads-checkpoint = البايتات التي يمكن استئناف النقل منها

tools-uploads-verified = تم التحقق من SHA-256 للكائن البعيد بقراءته مجددًا

tools-uploads-original-kept = تم الاحتفاظ بالملف المحلي

tools-uploads-state = الحالة

tools-uploads-expiry = موعد انتهاء الصلاحية (ثواني Unix بتوقيت UTC)

tools-uploads-copy-url = رابط الوصول الخاص

tools-uploads-upload = رفع

tools-uploads-queued = قيد الانتظار

tools-uploads-running = جارٍ التنفيذ

tools-uploads-paused = متوقف مؤقتًا

tools-uploads-interrupted = منقطع

tools-uploads-failed = فشل

tools-uploads-abort-pending = بانتظار التنظيف

tools-uploads-cancelled = ملغى

tools-uploads-complete = مكتمل

tools-uploads-active = نشط

tools-uploads-revoking = جارٍ الإبطال

tools-uploads-revoked = أُبطل

tools-uploads-preparing = جارٍ التحضير

tools-uploads-expired = انتهت الصلاحية

tools-uploads-recovery-ambiguous = افحص مفتاح الكائن البعيد. إذا فُقد ردّ WebDAV MOVE، فتحقّق من النتيجة بإعادة قراءة الكائن المنشور. راجع عمليات الرفع غير المكتملة في S3 إذا فُقد معرّفها.

tools-uploads-recovery-auth = فوّض الحساب لهذا الأصل وتحقّق من أذونات القراءة والكتابة.

tools-uploads-recovery-busy = افحص المرحلة واستأنفها عندما تتوفر الموارد.

tools-uploads-recovery-changed = تغيّر المصدر أو المحتوى المقروء من الوجهة. افحص النسختين وقيمة SHA-256 المتوقعة.

tools-uploads-recovery-cleanup = افحص الكائن المؤقت أو جلسة الرفع متعدد الأجزاء في خدمة التخزين. بعد إزالته أو إزالتها هناك، اطلب الإلغاء مجددًا للتحقق من اكتمال التنظيف.

tools-uploads-recovery-conflict = افحص الكائن الموجود والمراحل المرتبطة به. استخدم مفتاحًا آخر للاحتفاظ بالملفين.

tools-uploads-recovery-config = تحقّق من عنوان الخدمة والحساب ومفتاح الكائن النسبي والمنطقة وقيمة SHA-256 المرجعية.

tools-uploads-recovery-limit = اختر ملفًا مصدرًا لا يتجاوز حجمه 2 GiB أو أزل سجلات المهام المكتملة قبل المتابعة.

tools-uploads-recovery-links = تتطلب الروابط القابلة للإبطال رفعًا تم التحقق منه ووجهة S3 خاصة فُعّل فيها هذا الخيار، مع أذونات النسخ والقراءة والحذف.

tools-uploads-recovery-expiry = الرابط غير نشط أو منتهي الصلاحية. أنشئ رابطًا جديدًا لمنح إمكانية الوصول مجددًا.

tools-uploads-recovery-local = تحقّق من أن المصدر ملف عادي قابل للقراءة وأن مساره مطلق.

tools-uploads-recovery-missing = حدّث وجهات الملف الشخصي ومراحله وروابطه.

tools-uploads-recovery-network = تحقّق من الخادم ثم استأنف المرحلة نفسها من آخر إيصال محفوظ على وسيط التخزين.

tools-uploads-recovery-quota = رفضت الوجهة حجم الملف أو تجاوز الحصة أو معدل الطلبات. وفّر مساحة أو انتظر ثم استأنف.

tools-uploads-recovery-storage = احتفظ بالملف الشخصي وتحقّق من المساحة المحلية المتاحة والأذونات وإصدار قاعدة البيانات.

tools-uploads-recovery-redirect = استخدم عنوان URL النهائي لخدمة التخزين وفوّض الوصول إلى أصله قبل الاستئناف.
