## Cli. Missing translations use the English catalog.

cli-cmd-profiles = إدارة إعدادات النقل المحفوظة التي تطبق على المهام المقبولة حديثًا.

cli-cmd-profiles-list = عرض قائمة إعدادات النقل المحفوظة.

cli-cmd-profiles-inspect = عرض حقول إعداد النقل ورقم مراجعته.

cli-cmd-profiles-create = إنشاء إعداد نقل يمكن استخدامه مجددًا.

cli-cmd-profiles-edit = تعديل الحقول المختارة في الإعداد. تحتفظ المهام المقبولة بخياراتها.

cli-cmd-profiles-remove = إزالة الإعداد المطابق لمعرّف UUID ورقم المراجعة المحدّدين.

cli-cmd-transfer-defaults = قراءة قيم النقل الافتراضية الموروثة وتغييرها.

cli-cmd-transfer-defaults-get = عرض قيم النقل الافتراضية الحالية ورقم مراجعتها.

cli-cmd-transfer-defaults-set = تحديث قيم النقل الافتراضية المحدّدة.

cli-cmd-options = معاينة خيارات مهمة متوقفة أو تطبيقها أو إعادة ضبطها.

cli-cmd-options-preview = معاينة الخيارات الفعلية ومصادرها مع إبقاء المهمة على حالها.

cli-cmd-options-apply = تطبيق التغييرات على المراجعة التي عاينتها للمهمة.

cli-cmd-options-reset = إعادة تطبيق الحقول المحدّدة من الإعداد الحالي. تبقى المهمة على حالها إذا لم تحدد أي حقل.

cli-cmd-links = تحضير دفعات الروابط ومراجعتها وقبولها.

cli-cmd-links-create = تحضير دفعة تُحفظ دون بدء التنزيل. يمكن قراءة ثمانية ملفات UTF-8 على الأكثر أو استخدام - للقراءة من الإدخال القياسي.

cli-cmd-links-list = عرض الدفعات المحفوظة في هذا الملف الشخصي.

cli-cmd-links-inspect = مراجعة العناصر والتحديد وأسباب اعتبار عنصر مكررًا والنتائج بعد حجب المعلومات الحساسة.

cli-cmd-links-queue = تغيير قائمة الانتظار والخيارات للصفوف المعلّقة. تبقى المهام المرتبطة بالصفوف المقبولة على حالها.

cli-cmd-links-edit = تغيير الوجهة أو تقديم عنوان URL جديد مع إبقاء العنوان السابق مخفيًا.

cli-cmd-links-select = تحديد الصفوف أو إلغاء تحديدها حسب المعرّف. استخدم --all لتطبيق الإجراء على الدفعة التي عاينتها بالكامل.

cli-cmd-links-submit = قبول الصفوف المحدّدة. استخدم --hold لحفظها في الانتظار أو --start لبدء النقل.

cli-cmd-links-remove = إزالة البيانات الوصفية للدفعة مع الاحتفاظ بمهامها وملفاتها.

cli-cmd-replace-source = استبدال المصدر والبدء من الصفر مع الاحتفاظ بالملف الجزئي وبقيمة SHA-256 المرجعية.

cli-cmd-renew-source = الاستئناف برابط مجدّد بعد إعادة التحقق من أن الخادم يقدّم التمثيل نفسه للمورد.

cli-cmd-policy = تعديل حقول السياسة المختارة لمهمة متوقفة أو موضوعة في قائمة الانتظار.

cli-cmd-mirrors = استبدال المصادر البديلة، بحد أقصى أربعة. اترك عناوين URL كلها فارغة لمسح القائمة.

cli-cmd-limits = قراءة الحدود المشتركة للملف الشخصي وتغييرها.

cli-cmd-limits-show = عرض حدود الموارد ومعدلات النقل للملف الشخصي.

cli-cmd-limits-set = تطبيق الحدود المحدّدة مع إبقاء الحقول الأخرى على حالها.

cli-cmd-storage = قراءة حصص التخزين المنطقية أو تغييرها حسب الفئة.

cli-cmd-storage-quotas = إدارة حدود البيانات الوصفية والحجوزات في الملف الشخصي.

cli-cmd-storage-quotas-show = عرض الحصص المنطقية والبايتات المستخدمة والحجوزات.

cli-cmd-storage-quotas-set = تحديث الحصص المنطقية المقاسة بالبايت. تبقى الحجوزات القائمة عند خفض الحصة.

cli-cmd-events = متابعة التغييرات المحفوظة بصيغة NDJSON وإعادة المزامنة عند انتهاء صلاحية المؤشر.

cli-cmd-daemon-stop = طلب إيقاف خدمة هذا الملف الشخصي بعد إتمام العمليات الجارية اللازمة للإغلاق.

cli-cmd-tui = فتح واجهة الطرفية التفاعلية للتنزيلات والروابط وقوائم الانتظار والمكتبة والإعدادات والأتمتة.

cli-arg-id = معرّف UUID للسجل المطلوب فحصه أو تغييره.

cli-arg-batch = معرّف UUID للدفعة التي راجعتها.

cli-arg-revision = رقم مراجعة السجل الذي عاينته. أعد قراءة رقم المراجعة الحالي عند التعارض.

cli-arg-name = الاسم المعروض في واجهات التطبيق.

cli-arg-directory = دليل الوجهة للمهام المقبولة حديثًا.

cli-arg-queue = معرّف UUID لقائمة الانتظار المستهدفة.

cli-arg-links-create-inherit-directory = استخدام دليل قائمة الانتظار وحفظ قيم الخيارات الموروثة عند تحضير الدفعة.

cli-arg-links-queue-inherit-directory = استبدال الدليل لكل صف معلّق، بما في ذلك الصفوف المعدّلة، مع الاحتفاظ بأسماء الملفات.

cli-arg-inputs = مسارات ملفات الروابط بترميز UTF-8، أو - وحدها للقراءة من الإدخال القياسي.

cli-arg-output = مسار الملف الوجهة.

cli-arg-url = عنوان URL للمورد عبر HTTP أو HTTPS.

cli-arg-urls = ما يصل إلى أربعة عناوين URL لمصادر يمكن التحقق من تكافؤها.

cli-arg-inherit-name = استخدام الدليل الموروث مع اسم الملف هذا.

cli-arg-options-reset-mode = إعادة تطبيق وضع النقل من الإعداد الحالي.

cli-arg-options-reset-streams = إعادة تطبيق الحد الأقصى للتدفقات من الإعداد الحالي.

cli-arg-options-reset-rate = إعادة تطبيق معدل النقل من الإعداد الحالي.

cli-arg-transfer-defaults-set-no-directory = مسح الدليل الافتراضي للملف الشخصي.

cli-arg-jobs-control-action = الإجراء المراد مراجعته أو تطبيقه على العناصر المحدّدة.

cli-arg-jobs-list-state = تصفية المهام حسب الحالة.

cli-arg-jobs-list-search = اسم أو معرّف UUID للبحث عنه حرفيًا، بحد أقصى 256 بايت.

cli-arg-jobs-list-queue = التصفية حسب معرّف UUID لقائمة الانتظار. اتركه فارغًا لتضمين كل القوائم.

cli-arg-jobs-list-limit = الحد الأقصى للسجلات في الصفحة، من 1 إلى 32.

cli-arg-jobs-list-cursor = مؤشر JSON من صفحة سابقة. احتفظ بالمرشح ونص البحث وقائمة الانتظار وحجم الصفحة نفسها.

cli-arg-row = معرّف الصف في الدفعة.

cli-arg-links-select-value = اختر yes لتحديد الصفوف أو no لإلغاء تحديدها.

cli-arg-links-select-rows = معرّفات الصفوف التي عاينتها، مفصولة بفواصل إنجليزية.

cli-arg-links-select-all = تطبيق التحديد على كل الصفوف التي عاينتها.

cli-arg-links-submit-hold = حفظ المهام المحدّدة دون بدء النقل.

cli-arg-links-submit-start = بدء نقل المهام المقبولة.

cli-arg-active-jobs = الحد الأقصى للمهام النشطة في الملف الشخصي، من 1 إلى 64. القيمة الأولية 4.

cli-arg-global-streams = الحد الأقصى للتدفقات المتزامنة في هذا الملف الشخصي.

cli-arg-host-streams = الحد الأقصى للتدفقات المتزامنة لكل مضيف.

cli-arg-volume-writers = الحد الأقصى لعمليات الكتابة المتزامنة لكل وحدة تخزين.

cli-arg-global-rate = الحد الإجمالي لمعدل نقل البيانات الفعلية بالبايت في الثانية. استخدم 0 لإلغاء الحد.

cli-arg-host-rate = حد معدل نقل البيانات الفعلية لكل مضيف بالبايت في الثانية. استخدم 0 لإلغاء الحد.

cli-arg-job-json-bytes = حصة سجلات المهام بعد تسلسلها، بالبايت.

cli-arg-metadata-bytes = حصة البيانات الوصفية المساعدة، بالبايت.

cli-arg-ledger-bytes = حصة سجلات النطاقات التي كُتبت على وسيط التخزين، بالبايت.

cli-arg-event-bytes = حصة الأحداث المحتفظ بها، بالبايت.

cli-arg-events-after = الرقم التسلسلي لآخر حدث تمت معالجته.

cli-arg-events-format = صيغة إخراج الأحداث هي ndjson.

cli-arg-events-once = القراءة مرة واحدة ثم الخروج.

cli-arg-tui-ascii = استخدام محارف وتسميات ASCII.

cli-arg-tui-screen-reader = أعد رسم كل عرض رئيسي بالكامل عند التنقل باستخدام قارئ الشاشة.

cli-shell-usage = الاستخدام:

cli-shell-commands = الأوامر

cli-shell-arguments = الوسائط

cli-shell-options = الخيارات

cli-shell-help = عرض المساعدة.

cli-shell-version = عرض الإصدار.

cli-shell-help-command = عرض مساعدة الأمر المحدد.

cli-shell-default = [القيمة الافتراضية: { $values }]

cli-shell-choices = [القيم الممكنة: { $values }]

cli-cmd-browser-plan = معاينة تسجيل مضيف المراسلة مع المتصفح لهذا الملف الشخصي.

cli-cmd-browser-apply = تسجيل المضيف باستخدام البصمة المطابقة تمامًا لما ورد في المعاينة.

cli-cmd-browser-review-removal = مراجعة هوية التثبيت الذي ستتم إزالته من هذا الملف الشخصي.

cli-cmd-browser-remove = إزالة تثبيت المستخدم المطابق لمعرّف UUID الذي راجعته.

cli-arg-intake = المسار المطلق لدليل موجود لتنزيلات المتصفح.

cli-arg-browser-apply-plan = بصمة SHA-256 التي أعادها browser plan لهذه الإعدادات.

cli-arg-installation-id = معرّف UUID الذي أعاده browser review-removal في هذا الملف الشخصي.

cli-input-preview-inherit = استخدم options apply/reset لمعاينة الحقول ووراثتها.
cli-input-choose-destination = اختر وجهة محددة صراحةً أو اسمًا موروثًا.
cli-input-queue-required = حدّد --queue لوراثة الحقول.
cli-input-output-required = حدّد --output.
cli-input-runtime = تعذّر بدء بيئة تشغيل العميل.
cli-input-destination-file = حدّد ملف الوجهة.
cli-input-current-directory = تعذّر تحديد الدليل الحالي.
cli-input-hash = قيمة SHA-256 غير صالحة.
cli-input-resource-unavailable = المورد غير متاح.
cli-input-changed-resource = تغيّر مورد HTTP أو قيمة SHA-256 المتوقعة. راجع المورد الذي جرى تحديده مجددًا.
cli-input-changed-preview = تغيّرت المعاينة. راجع نتيجة الفحص الجديد.
cli-input-selection-index = التحديد غير صالح. استخدم فهارس موجبة تبدأ من 1.
cli-input-duplicate-index = تحديد مكرّر. أدرج كل فهرس مرة واحدة.
cli-input-unknown-index = فهرس غير معروف. اختر فهرسًا من المعاينة الحالية.

cli-parse-unknown-option = الوسيطة غير معروفة.

cli-parse-unknown-command = الأمر الفرعي غير معروف.

cli-parse-command-required = اختر أمرًا فرعيًا.

cli-parse-required = أدخل الوسيطات المطلوبة.

cli-parse-conflict = لا يمكن استخدام هذه الوسيطات معًا.

cli-parse-value = تحقّق من قيمة هذه الوسيطة وعدد العناصر المدخلة لها.

cli-parse-suggestion = هل تقصد استخدام { $option }؟

cli-parse-help = أضف --help إلى هذا الأمر للاطلاع على خياراته والقيم المقبولة.

cli-cmd-appearance = عرض أو تغيير كثافة القائمة وتأكيد الإغلاق لهذا الملف الشخصي.
cli-arg-appearance-compact = استخدام قائمة مضغوطة في تطبيق سطح المكتب والطرفية.
cli-arg-appearance-confirm-exit = طلب التأكيد عند الإغلاق أثناء النقل.
cli-appearance-conflict = غيّر عميل آخر هذه الإعدادات. راجع القيم الحالية قبل الحفظ مجددًا.
cli-appearance-toggle = Tab اختيار   Enter / Space تبديل
