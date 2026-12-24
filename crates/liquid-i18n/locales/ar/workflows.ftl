## Workflows. Missing translations use the English catalog.

tools-workflows-op-rules = القواعد المعدّة

tools-workflows-op-rule = فحص القاعدة

tools-workflows-op-preview-extract = تحضير قاعدة لفك الضغط

tools-workflows-op-preview-command = تحضير أمر يُنفّذ بعد التنزيل

tools-workflows-op-preview = تعديل سلسلة المراحل ومعاينتها

tools-workflows-op-save = تأكيد القاعدة بعد مراجعتها

tools-workflows-op-apply = تطبيق على ملف منشور

tools-workflows-op-runs = عمليات تنفيذ سلسلة المراحل

tools-workflows-op-inspect = فحص عملية التنفيذ

tools-workflows-op-password = إدخال كلمة مرور الأرشيف

tools-workflows-op-decide = حسم نتيجة المرحلة

tools-workflows-field-rule = معرّف القاعدة (أحرف وأرقام وشرطة)

tools-workflows-field-revision = رقم المراجعة الذي عاينته (0 للإنشاء)

tools-workflows-field-enabled = تفعيل القاعدة عند التأكيد

tools-workflows-field-suffix = لاحقة الملف أو *

tools-workflows-field-origin = الأصل المطابق تمامًا، مثل https://example.org

tools-workflows-field-directory = دليل المصدر المطابق تمامًا

tools-workflows-field-queue = معرّف UUID لقائمة الانتظار (حدّد دليلًا أو أصلًا أو قائمة انتظار)

tools-workflows-field-sample = معرّف UUID لملف منشور للاختبار (اختياري)

tools-workflows-field-extract-to = مجلد أب موجود لحفظ الملفات المستخرجة

tools-workflows-field-parts = عدد أجزاء الملف المقسّم (ابتداءً من ‎.001)

tools-workflows-field-max-files = العدد الأقصى للعناصر المستخرجة

tools-workflows-field-max-bytes = الحد الأقصى لحجم البيانات بعد فك الضغط بالبايت

tools-workflows-field-program = الملف التنفيذي الموثوق (مسار مطلق)

tools-workflows-field-arguments = قائمة وسائط بصيغة JSON. ضع file أو name أو sha256 أو extracted بين قوسين معقوفين

tools-workflows-field-timeout = مهلة تنفيذ الأمر بالثواني

tools-workflows-field-destination = معرّف UUID لوجهة الرفع (اختياري)

tools-workflows-field-object-key = مفتاح الكائن البعيد

tools-workflows-field-webhook = معرّف UUID لخطاف الويب الأخير (اختياري)

tools-workflows-field-review = بصمة المعاينة

tools-workflows-field-artifact = معرّف UUID للملف المنشور

tools-workflows-field-before = مؤشر الصفحة السابقة (اختياري)

tools-workflows-field-run = معرّف UUID لعملية التنفيذ

tools-workflows-field-password = كلمة مرور تُستخدم مرة واحدة

tools-workflows-field-decision = القرار بشأن أثر العملية

tools-workflows-state-queued = قيد الانتظار

tools-workflows-state-running = جارٍ التنفيذ

tools-workflows-state-parts = بانتظار نشر الأجزاء

tools-workflows-state-password = كلمة مرور الأرشيف مطلوبة

tools-workflows-state-delivery = بانتظار تأكيد الوجهة

tools-workflows-state-failed = فشلت المرحلة. تم الاحتفاظ بالملف المنزّل.

tools-workflows-state-unknown = النتيجة غير معروفة. تحقّق من آثار التنفيذ قبل إعادة المحاولة.

tools-workflows-state-completed = اكتملت المراحل

tools-workflows-state-aborted = أوقف المستخدم المراحل

tools-workflows-phase-extract = فك الضغط

tools-workflows-phase-command = تنفيذ أمر

tools-workflows-phase-upload = رفع الملف

tools-workflows-phase-notify = إرسال إشعار

tools-workflows-on = قاعدة مفعّلة

tools-workflows-off = قاعدة معطّلة

tools-workflows-no-rules = لا توجد قواعد بعد. حضّر قاعدة وراجع آثارها.

tools-workflows-no-runs = لا توجد عمليات تنفيذ لسلسلة المراحل

tools-workflows-match = ملف الاختبار يطابق هذا النطاق.

tools-workflows-miss = ملف الاختبار خارج هذا النطاق.

tools-workflows-edit = تعديل هذه القاعدة

tools-workflows-more = عرض عمليات التنفيذ الأقدم

tools-workflows-refresh = تحديث الحالة

tools-workflows-retry = إعادة محاولة هذه المرحلة

tools-workflows-accept = اعتماد أثر العملية بعد التحقق منه

tools-workflows-abort = إيقاف المراحل المتبقية

tools-workflows-line-rule = القاعدة · { $value }

tools-workflows-line-revision = المراجعة · { $value }

tools-workflows-line-suffix = اللاحقة · { $value }

tools-workflows-line-origin = الأصل · { $value }

tools-workflows-line-dir = دليل المصدر · { $value }

tools-workflows-line-queue = قائمة الانتظار · { $value }

tools-workflows-line-target = مجلد فك الضغط · { $value }

tools-workflows-line-parts = الأجزاء · { $value }

tools-workflows-line-files = الحد الأقصى لعدد العناصر · { $value }

tools-workflows-line-bytes = الحد الأقصى للبايتات · { $value }

tools-workflows-line-program = الملف التنفيذي · { $value }

tools-workflows-line-args = الوسائط · { $value }

tools-workflows-line-time = المهلة بالثواني · { $value }

tools-workflows-line-pin = بصمة SHA-256 للملف التنفيذي · { $value }

tools-workflows-line-destination = وجهة الرفع · { $value }

tools-workflows-line-key = الكائن البعيد · { $value }

tools-workflows-line-hook = خطاف الويب · { $value }

tools-workflows-line-stages = الترتيب · { $value }

tools-workflows-line-review = بصمة المعاينة · { $value }

tools-workflows-line-run = عملية التنفيذ · { $value }

tools-workflows-line-artifact = الملف الناتج · { $value }

tools-workflows-line-stage = المرحلة · { $value }

tools-workflows-line-code = السبب · { $value }

tools-workflows-op-prune = إزالة سجل عمليات الأتمتة المغلقة

tools-workflows-field-keep-days = أيام الاحتفاظ. ستُستثنى عمليات النشر الأقدم المنتظرة من الأتمتة

tools-workflows-line-pruned-runs = عمليات التنفيذ المغلقة التي أزيلت · { $value }

tools-workflows-line-pruned-artifacts = مراجع الملفات الناتجة التي أزيلت · { $value }

tools-workflows-line-cutoff = حدّ الأتمتة الزمني (مللي ثانية Unix) · { $value }

tools-workflows-op-artifacts = الملفات المنشورة

tools-workflows-no-artifacts = لا توجد ملفات منشورة

tools-workflows-line-source = الملف المنشور · { $value }

tools-workflows-line-sha = SHA-256 · { $value }

tools-workflows-preview-sample = المعاينة باستخدام · { $value }

tools-workflows-apply-sample = التطبيق على · { $value }

tools-workflows-select-artifact = اختيار ملف منشور
