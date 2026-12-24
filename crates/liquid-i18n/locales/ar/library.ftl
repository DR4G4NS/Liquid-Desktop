## Library. Missing translations use the English catalog.

library-common-cursor-stale = تغيّرت المكتبة. عُد إلى الصفحة الأولى مع الاحتفاظ بالبحث. ({ $code })

library-common-invalid-query = تحقّق من الاستعلام. الحد الأقصى للبحث 256 بايت، وحجم الصفحة من سجل واحد إلى 32 سجلًا. ({ $code })

library-common-conflict = تغيّر السجل. افحص مراجعته الحالية قبل تأكيد إجراء آخر. ({ $code })

library-common-retired = أُزيل السجل. يظل إثبات قبوله محفوظًا ويبقى الملف على القرص. ({ $code })

library-common-not-found = هذا السجل غير موجود. حدّث المكتبة واختر معرّف UUID آخر. ({ $code })

library-common-not-retirable = لا تزال هذه المهمة قابلة للتنفيذ أو الاسترداد. يمكن إزالة سجلات المهام المكتملة أو الملغاة فقط بعد توقف العامل المسؤول عنها. ({ $code })

library-common-not-in-library = استبعد عامل تصفية المكتبة هذا السجل. افحص حالته الحالية. ({ $code })

library-common-invalid-path = هذا الموقع المحلي غير مدعوم. تحقّق من نوعه ومساره المطلق. ({ $code })

library-common-missing = لم يعد الملف أو المجلد متاحًا. أعِده إلى موقعه أو افحص الوجهة. ({ $code })

library-common-access-denied = يتعذّر الوصول إلى هذا الموقع. تحقّق من الأذونات قبل طلب إجراء آخر. ({ $code })

library-common-artifact-unavailable = تعذّر التحقق من الموقع. راجع الملف ومجلّده. ({ $code })

library-common-artifact-changed = تغيّر العنصر الموجود في هذا الموقع. افحصه قبل فتحه، إذ لم يُتحقق من محتواه. ({ $code })

library-common-not-published = لا تتوفر هوية كافية لأي ملف منشور. يمكن طلب فتح المجلد في إجراء مستقل. ({ $code })

library-common-local-busy = ثمة إجراء محلي معلّق. انتظر نتيجته دون تكراره. ({ $code })

library-common-local-unavailable = العامل المحلي غير متاح. ربما أُرسل طلب الفتح المعلّق بالفعل. تجنّب إعادة المحاولة تلقائيًا. ({ $code })

library-common-local-unsupported = لم يُختبر فتح الملفات عبر النظام على هذه المنصة. استخدم خيار الفحص أو المسار المعروض في التفاصيل. ({ $code })

library-common-local-rejected = لم يقبل النظام الإجراء. تحقّق من موقعه قبل طلبه مجددًا. ({ $code })

library-common-local-service-unavailable = خدمة سطح المكتب اللازمة لهذا الإجراء غير متاحة. تحقّق من بوابة سطح المكتب أو مدير الملفات في جلستك. ({ $code })

library-common-local-cancelled = ألغت بوابة سطح المكتب الطلب. أعد إرساله فقط إذا أردت فتح الملف أو المجلد. ({ $code })

library-common-local-outcome-unknown = لم يصل تأكيد من سطح المكتب. تحقّق مما إذا كان أحد التطبيقات قد فُتح قبل تكرار الإجراء. لن يعيد Liquid المحاولة تلقائيًا. ({ $code })

library-common-public-diagnostic = { $guidance }
    الرسالة العامة: { $message }
    الإجراء المقترح: { $action }
    { $notice }

library-common-completed = مكتمل

library-common-history = السجل الزمني

library-common-date-not-recorded = لم يُسجَّل التاريخ

library-common-date-unavailable = التاريخ خارج النطاق المدعوم

library-common-recorded-utc = { $date } بالتوقيت العالمي المنسق (UTC)

library-common-open-file = فتح الملف

library-common-reveal-file = إظهار الملف في مجلده

library-common-open-directory = فتح المجلد

library-common-probe = فحص دون فتح

library-common-dispatch = إرسال إلى النظام

library-common-validated = اكتمل الفحص دون فتح أي تطبيق. لم يُتحقق من المحتوى.

library-common-submitted = أُرسل الطلب إلى النظام. لم يُؤكَّد الفتح ولم يُتحقق من المحتوى.

library-common-receipt = أُزيل السجل { $id } من المراجعة r{ $previous } إلى r{ $revision }، رقم الإيصال التسلسلي { $sequence }

library-common-receipt-scope = إيصال عملية بلا مهمة قابلة للتنفيذ أو موقع ملف. الاطلاع عليه لا يبدأ تنزيلًا ولا يفتح أي تطبيق.

library-common-local-result = إجراء محلي للسجل { $id } بالمراجعة r{ $revision }، الإجراء { $action }، الوضع { $mode }

library-cli-page = المكتبة r{ $revision }، من { $first } إلى { $last } من أصل { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = مؤشر السجلات الأقدم: { $cursor }

library-cli-newer = مؤشر السجلات الأحدث: { $cursor }

library-cli-transport = لم تُؤكَّد الاستجابة. حدّث النطاق نفسه قبل إعادة المحاولة. التفاصيل التقنية: { $detail }

library-cli-local-pending = لم تُؤكَّد نتيجة الإجراء المحلي. ربما أُرسل إلى النظام بالفعل. تجنّب إعادة المحاولة تلقائيًا.

library-cli-artifact-target = الموقع المعايَن للسجل { $id } بالمراجعة r{ $revision }: { $path }

library-cli-help-about = استعلم عن المكتبة والسجل الزمني واطلب إجراءات محلية صراحةً.

library-cli-help-list = اعرض الملفات المكتملة. يضيف الخيار --history المهام الملغاة والفاشلة والمنقطعة.

library-cli-help-inspect = افحص السجل أو إيصال إزالته دون فتح الملفات.

library-cli-help-retire = أزِل السجل وحده مع الاحتفاظ بالملف والهوية التي تثبت قبوله.

library-cli-help-open = اطلب فتح الملف المنشور. يقتصر الخيار --probe على الفحص.

library-cli-help-locate = اطلب إظهار الملف المنشور في مجلده. يقتصر الخيار --probe على الفحص.

library-cli-help-open-directory = اطلب فتح المجلد الوجهة بشكل مستقل عن فتح الملف.

library-cli-help-id = معرّف UUID المطابق تمامًا للسجل.

library-cli-help-revision = المراجعة التي عاينتها وحدّدتها صراحةً. لا تُستبدل تلقائيًا.

library-cli-help-history = أدرج السجلات الملغاة والفاشلة والمنقطعة.

library-cli-help-search = الاسم أو معرّف UUID الكامل. يعيد معرّف السجل المُزال إيصاله التقني فقط.

library-cli-help-limit = حجم الصفحة من سجل واحد إلى 32 سجلًا.

library-cli-help-cursor = مؤشر السجلات الأقدم أو الأحدث بصيغة JSON كما تعيده المكتبة. يحتفظ بالبحث والتصفية وحجم الصفحة.

library-cli-help-probe = تحقّق من الموقع دون فتح أي تطبيق أو التحقق من محتوى الملف.

library-gui-finish-pending = أكمل الإجراء المعلّق أو اختر الاحتفاظ بالسجل في نافذة التأكيد الحالية قبل فحص إيصال آخر.

library-gui-reconnected = عاد الاتصال. حدّث المكتبة قبل اتخاذ إجراء آخر. احتُفظ بالبحث والتأكيد والموضع الحالي.

library-gui-retired = أُزيل السجل وبقيت الملفات النهائية والجزئية محفوظة. حدّث النتائج للمتابعة.

library-gui-unknown-size = الحجم غير معروف

library-gui-record = سجل المكتبة

library-gui-back-results = العودة إلى النتائج

library-gui-receipt-limit = يحتفظ الإيصال بهوية العملية دون مهمة قابلة للتنفيذ أو موقع ملف. الاطلاع عليه لا يبدأ تنزيلًا آخر.

library-gui-select-record = اختر سجلًا.

library-gui-unknown = غير معروف

library-gui-integrity-history = تعود معلومات النشر والسلامة إلى وقت اكتمال التنزيل. يتحقق فحص الملف الحالي من هويته وحجمه دون إعادة حساب بصمة محتواه أو التحقق منه.

library-gui-open-file = فتح الملف

library-gui-reveal-file = إظهار الملف في مجلده

library-gui-probe-file = التحقق من الهوية والحجم

library-gui-open-directory = المجلد الوجهة

library-gui-retire = إزالة السجل…

library-gui-confirm-retirement = تأكيد إزالة السجل

library-gui-retirement-scope = ستبقى الملفات النهائية والجزئية محفوظة، وكذلك طلبات الدفعات الأصلية وإيصالاتها والمفاتيح المقبولة. قد تبقى بيانات في سجل WAL والنسخ الاحتياطية السابقة.

library-gui-retire-keep-files = إزالة هذا السجل والاحتفاظ بالملفات

library-gui-keep-record = الاحتفاظ بالسجل

library-gui-verification-none = لم تُقدَّم بصمة مرجعية خارجية. البصمة المحلية وحدها لا تثبت أصالة الملف.

library-gui-verification-pending = لم تكتمل مقارنة البصمة بالمرجع وقت التنزيل.

library-gui-verification-matched = طابقت البصمة المرجع المقدَّم عند النشر. لا تثبت المطابقة محتوى الملف الحالي أو أصالته.

library-gui-verification-mismatch = لم تتطابق البصمة مع المرجع، ولذلك لم يُنشر الناتج كملف كامل جرى التحقق منه.

library-gui-file-validated-directory = اكتمل فحص المجلد الوجهة. لم يُفحص محتوى أي ملف ولم يُرسل طلب فتح إلى النظام.

library-gui-file-validated = تم التحقق من الهوية والحجم الحاليين. لم يُفحص المحتوى ولم يُرسل طلب فتح إلى النظام.

library-gui-file-submitted = قبِل النظام الطلب الصريح. لم يُؤكَّد فتح تطبيق أو عرضه للملف، ولم يُتحقق من المحتوى.

library-gui-workspace = المكتبة

library-gui-heading = المكتبة والسجل الزمني

library-gui-search-label = البحث بالاسم أو بمعرّف UUID، بحد أقصى 256 بايت

library-gui-refresh = تحديث

library-gui-search-help = ابحث بالاسم أو بمعرّف UUID الكامل ثم اضغط Enter أو اختر تحديث. يعرض معرّف السجل المُزال إيصاله فقط. تعرض الصفحة حتى 32 سجلًا، وتبقى التواريخ التاريخية المفقودة مجهولة.

library-gui-query-draft = لم يُطبَّق تعديل البحث على هذه النتائج بعد.

library-gui-catalog-stale = قد تكون هذه النتائج تغيّرت منذ آخر قراءة. حدّث من الصفحة الأولى. سيُحتفظ بالبحث والموضع حتى تصل استجابة صالحة.

library-gui-local-pending = ثمة إجراء محلي معلّق. لن يُرسل طلب فتح آخر أثناء انتظار نتيجته.

library-gui-command-pending = في انتظار استجابة الخدمة الخلفية. يبقى الاستعلام والسجل المحدد محفوظين.

library-gui-local-slow = يستغرق النظام بعض الوقت. يظل الإجراء معلقًا، والانتقال إلى قسم آخر لا يلغيه ولا يكرره.

library-gui-results = نتائج المكتبة

library-gui-empty = لا توجد سجلات ضمن هذه النتائج. غيّر عامل التصفية أو عبارة البحث ثم حدّث النتائج.

library-gui-receipt-help = هذا إيصال تقني بلا مهمة قابلة للتنفيذ أو موقع ملف. غيّر عبارة البحث لفحص سجل آخر.

library-gui-first = الصفحة الأولى

library-gui-previous = السابق

library-gui-next = التالي

library-gui-file-scope = لا تتطابق الاستجابة المحلية مع الإجراء المطلوب. راجع النتيجة وتجنّب تكرار طلب الفتح تلقائيًا.

library-gui-page-scope = لا تتطابق استجابة المكتبة مع الاستعلام وصفحته. حدّث الصفحة الأولى. تبقى النتائج السابقة محفوظة.

library-gui-retirement-scope-error = لا يتطابق الإيصال مع السجل الذي أكدت إزالته. افحص معرّف UUID ذاك قبل اتخاذ قرار بإزالة سجل آخر.

library-gui-artifact-scope = لا تطابق الوجهة المعادة السجل المحدد. حدّث المكتبة قبل طلب إجراء محلي آخر.

library-gui-unavailable = لم تُقرأ هذه النتائج بعد. اتصل بالخدمة الخلفية واختر تحديث.

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = إزالة السجل «{ $name }» · { $id } بالمراجعة r{ $revision }

library-gui-history-order = الترتيب الزمني: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = الوجهة: { $path }

library-gui-recorded-size = الحجم المسجّل: { $size }

library-gui-hash-completion = بصمة SHA-256 عند الاكتمال: { $hash }

library-gui-hash-reference = بصمة SHA-256 المرجعية: { $hash }

library-gui-receipt = سجل مُزال · { $id } · من r{ $previous } إلى r{ $revision } · الإيصال { $sequence }

library-tui-help-pending = بانتظار العملية دون تكرار الإجراء
    Ctrl+C/q إنهاء العميل دون إلغاء إجراء النظام

library-tui-help-search = Enter بحث بالاسم أو UUID  Esc احتفاظ بالنص
    يُدرج الحرف h والفاصلة في النص أثناء الكتابة

library-tui-help-list = / بحث  t تصفية  n الأقدم  b الأحدث
    Enter فحص  o فتح  f إظهار  d المجلد  x إزالة السجل
    r تحديث الصفحة الأولى  Esc رجوع  , الإعدادات

library-tui-help-receipt = / بحث بالاسم أو UUID  r تحديث  t تصفية
    ↑/↓ تمرير  Esc رجوع  , الإعدادات
    إيصال العملية للقراءة فقط

library-tui-help-inspect = ↑/↓ تمرير  o فتح  f إظهار  d المجلد
    x إزالة السجل  r تحديث  Esc المكتبة  , الإعدادات

library-tui-help-retire = x تأكيد إزالة السجل
    Esc/Enter احتفاظ بالسجل  ↑/↓ تمرير

library-tui-help-local = Tab الوضع/إرسال/رجوع  Space تغيير الوضع
    ↑/↓ التفاصيل  Enter اختيار  Esc رجوع

library-tui-help-diagnostic = ↑/↓ تمرير  v/Esc/Enter رجوع دون تطبيق

library-tui-diagnostic-title = تشخيص المكتبة مع الاحتفاظ بالسياق

library-tui-diagnostic-open = v عرض التشخيص الكامل مع الاحتفاظ بالسياق

library-tui-search-label = بحث بالاسم أو بمعرّف UUID

library-tui-query = { $filter } | { $search }

library-tui-draft-search = مسودة البحث: { $search }{ $cursor }

library-tui-page-range = r{ $revision }، السجلات من { $first } إلى { $last } من أصل { $total }{ $stale }

library-tui-refresh-required = (يلزم التحديث)

library-tui-no-records = لا توجد سجلات مطابقة. اضغط t لتغيير عامل التصفية.

library-tui-loading = جارٍ تحميل سجلات المكتبة…

library-tui-record-retired = أُزيل السجل

library-tui-receipt-revisions = من المراجعة r{ $previous } إلى r{ $revision }

library-tui-receipt-sequence = رقم الإيصال التسلسلي: { $sequence }

library-tui-receipt-identity = يحتفظ هذا الإيصال بهوية عملية قُبلت.

library-tui-receipt-no-location = لا يحتوي الإيصال على مهمة قابلة للتنفيذ أو موقع ملف.

library-tui-receipt-no-effects = فحص الإيصال لا يبدأ تنزيلًا ولا يفتح تطبيقًا.

library-tui-receipt-other-query = ابحث بالاسم أو بمعرّف UUID الكامل لفحص سجل آخر.

library-tui-bytes = البايتات المستلمة: { $received } · المجموع بالبايت: { $total }

library-tui-unknown = غير معروف

library-tui-history-order = الترتيب الزمني { $ordinal }، التاريخ { $date }

library-tui-historical-evidence = تعود معلومات النشر والبصمات إلى وقت النشر.

library-tui-action-identity-check = يُفحص وجود الملف وهويته الحالية عند طلب إجراء صريح.

library-tui-no-content-recheck = لا يُعاد التحقق من المحتوى عند الفتح أو فحص الموقع.

library-tui-local-hash = بصمة SHA-256 المحلية: { $hash }

library-tui-reference-hash = بصمة SHA-256 المرجعية: { $hash }

library-tui-unavailable = غير متاح

library-tui-not-supplied = لم يُقدَّم

library-tui-verification = نتيجة التحقق السابقة: { $verification }

library-tui-retire-title = هل تريد إزالة سجل المكتبة؟

library-tui-retire-file-kept = سيُحتفظ بالملف الذي نزّلته.

library-tui-retire-keys-kept = ستبقى صفوف الدفعة المقبولة ومعرّفات الطلبات محفوظة.

library-tui-retire-no-erasure = لا تُزيل هذه العملية آثار السجل بأمان. قد يبقى تاريخه في النسخ الاحتياطية السابقة أو سجل WAL.

library-tui-retire-confirm = [ x إزالة هذا السجل ]

library-tui-retire-back = اضغط Esc أو Enter للاحتفاظ بالسجل.

library-tui-local-identity = تُقارَن هوية الملف بهويته المسجّلة عند طلب إجراء عليه.

library-tui-local-unverified = لا يجري التحقق من المحتويات الحالية.

library-tui-local-mode = الوضع: { $mode }

library-tui-probe-submit = [ فحص فقط دون فتح تطبيق ]

library-tui-dispatch-submit = [ إرسال إلى النظام ]

library-tui-local-back = [ رجوع والاحتفاظ بالسجل ]

library-tui-probe-result = اكتمل الفحص دون فتح تطبيق. لم يُتحقق من المحتوى الحالي.

library-tui-dispatch-result = أُرسل الطلب إلى النظام. لم يُؤكَّد الفتح ولم يُتحقق من المحتوى الحالي.

library-tui-local-delayed = تأخّر الإجراء المحلي. ربما أُرسل بالفعل. انتظر ولا تكرّره.

library-tui-retired-notice = أُزيل السجل { $id } بالمراجعة r{ $revision }. احتُفظ بالملف. حدّث الصفحة الأولى.

library-tui-page-mismatch = ورد تأكيد لصفحة غير متوقعة من المكتبة. حدّث الصفحة الأولى.

library-tui-retirement-mismatch = ورد إيصال إزالة غير متوقع. احتفظ بالسياق وافحص السجل قبل إعادة المحاولة.

library-tui-target-mismatch = ورد موقع ملف غير متوقع. حدّث سجل المكتبة.

library-tui-local-mismatch = وردت نتيجة غير متوقعة للإجراء المحلي. افحصها قبل طلب إجراء آخر.

library-tui-no-published-file = لا يوجد ملف منشور معروف الهوية وقت النشر. يمكنك فتح المجلد الوجهة بشكل مستقل بالضغط على d.

library-tui-search-limit = يقبل البحث حتى 256 بايت دون محارف تحكّم.

library-tui-cannot-retire = لا يمكن إزالة سجلات المهام إلا إذا اكتملت أو أُلغيت وتوقف العامل المسؤول عنها. ألغِ أولًا المهام القابلة للاسترداد.

library-tui-technical = تعذّر إكمال العملية. احتفظ بالسياق وافحص السجل قبل إعادة المحاولة. التفاصيل التقنية، وقد تكون مختصرة: { $detail }

library-cli-cursor-too-long = تجاوز المؤشر 1024 بايت. استخدم مؤشر JSON الذي أعادته المكتبة.

library-cli-cursor-invalid = استخدم مؤشر JSON الذي أعادته المكتبة مع الاحتفاظ بالبحث والتصفية وحجم الصفحة.

library-common-diagnostic-scroll = ↑/↓ تمرير | F5 فحص معرّف UUID نفسه | Esc رجوع

library-gui-archive-empty = ستظهر التنزيلات المكتملة هنا.

library-gui-history-empty = لا توجد تنزيلات في السجل بعد.
