## Queues. Missing translations use the English catalog.

queues-common-conflict = تغيّرت البيانات بعد التحديد. حدّث المراجعة أو المعاينة واحتفظ بالمسودة ثم أكّد من جديد. ({ $code })

queues-common-unavailable = لم يعد الطابور متاحًا. حدّث القائمة واختر طابورًا آخر. تبقى المهام والملفات محفوظة. ({ $code })

queues-common-protected = لا يمكن إزالة الطابور العام. يمكنك تعديله أو إنشاء طابور آخر. ({ $code })

queues-common-in-use = تستخدم هذا الطابور مهام أو صفوف معلّقة. انقل المهام أو غيّر طابور الصفوف المعلّقة قبل إزالته. ستبقى الملفات محفوظة. ({ $code })

queues-common-capacity = بلغ عدد الطوابير النشطة حدّه الأقصى، وهو 32. أزِل طابورًا غير مستخدم. يبقى الطابور العام محفوظًا. ({ $code })

queues-common-history-capacity = بلغ عدد طلبات الطوابير المحتفظ بها حدّه الأقصى، وهو 4096. استخدم ملفًا تعريفيًا آخر. ستبقى المفاتيح السابقة محفوظة. ({ $code })

queues-common-invalid = تحقّق من أن طول الاسم بين 1 و128 بايت وحدّ المهام بين 1 و64، وأن مسار المجلد مطلق. ({ $code })

queues-common-directory = راجع مجلد الوجهة أو إعداد توريثه قبل القبول. ({ $code })

queues-common-intention-conflict = هذا المفتاح مرتبط بمعلّمات أخرى. افحص الطلب السابق أو جهّز طلبًا جديدًا صراحةً. ({ $code })

queues-common-ambiguous = توجد تخصيصات عامة وأخرى لكل حقل في الوقت نفسه. استخدم صيغة تخصيص واحدة لهذه الخيارات. ({ $code })

queues-common-public-diagnostic = { $guidance }
    الرسالة العامة: { $message }
    إجراء الاسترداد: { $action }
    { $notice }

queues-common-summary = { $id } بالمراجعة r{ $revision } { $name } · النشط: { $active }/{ $limit } · في الطابور: { $waiting } · بانتظار البدء: { $held } · { $aggregate }

queues-common-heading = { $id } r{ $revision } { $name }

queues-common-admission = أولوية قبول المهام: { $priority }، الحد الأقصى للمهام النشطة: { $limit }

queues-common-directory-intent = المجلد المحدد للمهام المقبولة حديثًا: { $directory }

queues-common-profile = إعدادات النقل الأساسية: { $profile }

queues-common-global-base = عام

queues-common-inherit = موروث. افحص معاينة الإعدادات السارية

queues-common-policy-intent = قالب كل مهمة: { $mode } / عدد التدفقات: { $streams } / { $rate }

queues-common-consequences = تحدّد الأولوية وعدد المهام النشطة متى يمكن قبول مهام أخرى. ينطبق معدل القالب على كل مهمة على حدة. تتشارك جميع تنزيلات HTTP في الطابور حدّه الإجمالي، ومنها التنزيلات الجارية. لا يغيّر تعديل الحدّ قوالب هذه المهام.

queues-cli-input = { $message } ({ $code })

queues-cli-input-action = راجع معاملات الأمر ثم أعد المحاولة.

queues-cli-invalid-directory = المجلد غير صالح.

queues-cli-unavailable = الطابور غير متاح.

queues-cli-effective = السياسة الفعلية للمهام المقبولة حديثًا: { $mode } / عدد التدفقات: { $streams } / { $rate }

queues-cli-removed = أُزيل الطابور { $id } مع الاحتفاظ بالمهام والملفات

queues-cli-help-about = طوابير هذا الملف التعريفي. تستخدم جميع واجهات Liquid الخدمة الخلفية نفسها.

queues-cli-help-list = اعرض الطوابير وآخر الأعداد المقروءة.

queues-cli-help-inspect = افحص خيارات الطابور دون تغييرها.

queues-cli-help-create = أنشئ طابورًا بطلب يمكن إعادته. لن تبدأ أي مهمة.

queues-cli-help-edit = عدّل الإعدادات بتحديد المراجعة صراحةً.

queues-cli-help-remove = أزِل طابورًا خاليًا من المهام والصفوف المعلّقة مع الاحتفاظ بالملفات.

queues-cli-help-assign = غيّر طابور مهمة متوقفة أو أولويتها مع الاحتفاظ بوجهتها.

queues-cli-help-id = معرّف UUID القياسي للمهمة أو الطابور المحدد.

queues-cli-help-name = اسم الطابور من 1 إلى 128 بايت بترميز UTF-8.

queues-cli-help-revision = مراجعة الطابور أو المهمة التي عاينتها. ستبقى المسوّدة محفوظة عند حدوث تعارض.

queues-cli-help-queue-revision = مراجعة الطابور الوجهة التي عاينتها.

queues-cli-help-priority = أولوية قبول المهام: low أو normal أو high. لا تُخصّص بها حصة من عرض النطاق.

queues-cli-help-active = الحد الأقصى للمهام النشطة بين 1 و64. لا يوقف المهام التي سبق لها الحصول على موارد.

queues-cli-help-directory = مجلد المهام المقبولة حديثًا. لا ينقل الملفات المقبولة سابقًا.

queues-cli-help-profile = معرّف UUID للملف التعريفي للنقل المُستخدم كأساس.

queues-cli-help-key = معرّف UUID لطلب الإنشاء هذا. احتفظ بمعلّماته عند إعادته.

queues-cli-help-no-directory = اترك المجلد غير محدد صراحةً دون توريثه.

queues-cli-help-inherit-directory = عُد إلى توريث المجلد من الإعدادات الأساسية.

queues-cli-help-global = ألغِ ربط ملف النقل التعريفي واستخدم الإعدادات العامة أساسًا.

queues-cli-help-inherit-policy = ورّث حقول السياسة. يعيد التعيين تطبيق السياسة مع الاحتفاظ بالوجهة.

queues-cli-help-mode = الوضع القياسي auto أو sequential أو manual. تُرسَل هذه القيم كما هي.

queues-cli-help-streams = الحد الأقصى لتدفقات المهمة الواحدة بين 1 و64. يقيس الوضع auto مقدار التوازي المفيد.

queues-cli-help-rate = المعدل بالبايت في الثانية لكل مهمة. تلغي القيمة 0 حدّ المهمة الخاص، وتبقى الحدود الأعلى سارية.

queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept = طُبّق الطابور والأولوية على المهمة واحتُفظ بوجهتها.

queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie = فُحصت الحالة الحالية لكن الطلب الأصلي لا يزال غير مؤكَّد. راجع الطابور والأولوية قبل التطبيق مجددًا.

queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin = تجدد الاتصال واحتُفظ بالتحديد. افحص حالة المهمة الحالية قبل التطبيق مجددًا، فالطلب الأصلي لا يزال غير مؤكَّد.

queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to = تجدد الاتصال واحتُفظ بالمسوّدة. راجع الطابور واحفظ مجددًا لمطابقة النتيجة.

queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before = فُحصت مراجعة السجل ذي معرّف UUID المحدد. احتُفظ بالطابور والأولوية المختارين. راجعهما قبل التطبيق.

queues-gui-the-job-changed-after-the-read-or-is-still-active-selection = تغيّرت المهمة بعد قراءتها أو لا تزال نشطة. احتُفظ بالتحديد. حدّث هذا السجل بمعرّفه بعد استقرار حالته وقبل التطبيق.

queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept = أُزيل السجل ذو معرّف UUID هذا. احتُفظ بالتحديد، ولا توجد مهمة قابلة للتنفيذ يمكنها قبوله.

queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again = انتهت القراءة دون استجابة مؤكدة. حدّث السجل بمعرّفه مجددًا. احتُفظ بالطابور والأولوية ولم يُطبَّق تغيير.

queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an = لا تتضمن المعاينة مجلدًا. اختر وجهة مخصّصة أو اضبط مجلدًا يمكن توريثه.

queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft = لا تطابق المعاينة هذا التحديد. اطلبها من جديد. ستبقى المسودة محفوظة.

queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy = حُفظ الطابور. تحتفظ المهام القائمة بوجهاتها وسياساتها المطبّقة.

queues-gui-queue-removed-no-files-were-deleted = أُزيل الطابور. لم يُحذف أي ملف.

queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to = استخدم اسمًا من 1 إلى 128 بايت ومسار مجلد مطلقًا حتى 4096 بايت وحدًا للمهام النشطة من 1 إلى 64. تتطلب السياسة المخصّصة من 1 إلى 64 تدفقًا ومعدلًا بعدد صحيح من البايتات في الثانية.

queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was = لم يعد الطابور متاحًا. احتُفظ بالحقول ولم يُطبَّق أي تغيير.

queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri = حُدِّثت المراجعة والإعدادات الأساسية. احتُفظ بتعديلات الاسم والأولوية والحد الأقصى والقالب والتخصيصات. يطبّق الحفظ هذه الحقول على المراجعة الحالية.

queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept = تُقرأ مراجعة السجل ذي معرّف UUID هذا. يبقى الطابور والأولوية محفوظين.

queues-gui-edit-queue-and-inheritance = تعديل الطابور والخيارات الموروثة

queues-gui-name = الاسم

queues-gui-active-job-ceiling-1-64 = الحد الأقصى للمهام النشطة (1–64)

queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree = تؤثر الأولوية والحد الأقصى على قبول المهام اللاحقة دون إيقاف المهام النشطة. يتغير المجلد والسياسة للمهام المقبولة حديثًا أو عند طلب إعادة التطبيق صراحةً.

queues-gui-reusable-transfer-profile = ملف تعريفي للنقل قابل لإعادة الاستخدام

queues-gui-no-recipe-global-base = بلا قالب: استخدام الإعدادات العامة

queues-gui-save-queue = حفظ الطابور

queues-gui-back = رجوع

queues-gui-refresh-revision-and-base-keep-fields = تحديث المراجعة والقيم الأساسية مع الاحتفاظ بالحقول

queues-gui-admission-priority = أولوية قبول المهام

queues-gui-queues = قوائم الانتظار

queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture = تُجمع المهام في طوابير ضمن الملف التعريفي للخدمة الخلفية. يبقى الحد العام ساريًا. تُحفظ الخيارات المطبّقة وقت القبول دون إعادة تفسيرها عند تغيير الطابور لاحقًا.

queues-gui-waiting-for-daemon-confirmation-draft-kept = في انتظار تأكيد الخدمة الخلفية. احتُفظ بالمسودة.

queues-gui-remove-queue = إزالة الطابور

queues-gui-confirm-removal = تأكيد الإزالة

queues-gui-queue-changed-review-it-again-before-removal = تغيّر الطابور. راجعه مجددًا قبل إزالته.

queues-gui-new-queue = طابور جديد

queues-gui-back-to-links = العودة إلى الروابط

queues-gui-back-to-downloads = العودة إلى التنزيلات

queues-gui-transfer-profiles = ملفات النقل التعريفية…

queues-gui-no-own-cap-aggregate-ceilings-still-apply = لا يوجد حد خاص. تبقى الحدود الإجمالية سارية

queues-gui-no-default-directory = لا يوجد مجلد افتراضي

queues-gui-edit-queue = تحرير الطابور

queues-gui-apply-to-job = تطبيق على المهمة

queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before = تغيّرت مراجعة المهمة أو لم تتأكد. حدّث السجل بمعرّفه قبل التطبيق. سيبقى تحديدك محفوظًا.

queues-gui-refresh-job-revision-keep-selection = تحديث مراجعة المهمة والاحتفاظ بالتحديد

queues-gui-replace-directories-of-all-pending-entries = استبدال مجلدات جميع الصفوف المعلّقة

queues-gui-keep-every-pending-destination = الاحتفاظ بوجهة كل صف معلّق

queues-gui-destination-inherit-queue-directory = الوجهة: توريث مجلد الطابور

queues-gui-destination-custom-path = الوجهة: مسار مخصّص

queues-gui-review-selection-in-links = مراجعة التحديد ضمن الروابط

queues-gui-use-when-adding = استخدام هذه الخيارات عند الإضافة

queues-gui-general-with-explicit-options = الطابور العام بخيارات صريحة

queues-gui-row = { $name } · النشط: { $active } · في الطابور: { $waiting } · بانتظار البدء: { $held }

queues-gui-details = { $name } بالمراجعة r{ $revision } · الحد الأقصى للمهام النشطة: { $active } · أولوية الطابور: { $priority }

queues-gui-effective-policy = { $origin } · { $mode } · الحد الأقصى للتدفقات: { $streams }

queues-gui-rate = المعدل الفعلي للقالب لكل مهمة: { $rate }

queues-gui-directory-value = المجلد: { $directory }

queues-gui-remove-confirmation = إزالة الطابور «{ $name }» بالمراجعة r{ $revision }. لا يُسمح بذلك إلا إذا لم تُشِر إليه أي مهمة. لن يُحذف أي ملف.

queues-gui-assignment-scope = تطبيق على المهمة «{ $name }». يسري الحد المشترك للطابور الجديد عند عملية النقل التالية. تبقى السياسة ومصادر القيم والوجهة على حالها.

queues-gui-observation-unavailable = لا تتوفر قراءة حالية للطوابير. احتُفظ بالتعديلات المحلية. انتظر قراءة صالحة من الخدمة الخلفية قبل تطبيق التغييرات.

queues-gui-observation-last-known = تُعرض آخر طوابير وقوالب معروفة. احتُفظ بالتعديلات المحلية. انتظر قراءة حالية من الخدمة الخلفية قبل تطبيق التغييرات.

queues-tui-input-too-long-or-contains-controls = الإدخال أطول من المسموح أو يتضمن محارف تحكّم

queues-tui-revision-refreshed-visible-fields-are-kept-save = حُدِّثت المراجعة واحتُفظ بالحقول المعدّلة. راجعها ثم احفظها للتطبيق.

queues-tui-check-name-low-normal-high-priority-jobs1 = تحقّق من الاسم والأولوية low/normal/high وعدد المهام النشطة (1–64) والمجلد. يجب أن يكون القالب inherit أو custom مع قيم صالحة للوضع والتدفقات والمعدل.

queues-tui-n-new-e-edit-v-sources-p = n جديد  e تحرير  v المصادر  p ملفات النقل
    x إزالة  Ctrl+D القيم الافتراضية  d التنزيلات

queues-tui-tab-fields-save-revision-enter-apply-esc = Tab الحقول/الحفظ/المراجعة  Enter تطبيق
    Esc رجوع  Ctrl+U مسح

queues-tui-x-confirm-removal-esc-enter-back = x تأكيد الإزالة  Esc/Enter رجوع

queues-tui-up-down-scroll-esc-back = السهمان لأعلى ولأسفل للتمرير Esc رجوع

queues-tui-daemon-supplied-no-field-sources-refresh = لم تحدّد الخدمة الخلفية مصادر الحقول. حدّث البيانات.

queues-tui-admission-priority-not-bandwidth = أولوية قبول المهام، دون تخصيص عرض النطاق.

queues-tui-waiting = في الانتظار

queues-tui-waiting-for-daemon-queues = في انتظار قائمة طوابير الخدمة الخلفية…

queues-tui-remove-configuration-only-reassign-jobs-first-if = أزِل الإعدادات فقط. إذا بقيت مهام فأعِد تعيينها أولًا. سيبقى الطابور العام.

queues-tui-profile-unavailable = الملف التعريفي غير متاح

queues-tui-selected-profile = الملف التعريفي المحدد

queues-tui-arrows-cycle-none-uses-global-defaults = تنقّل بالأسهم. اختر none لاستخدام الإعدادات العامة.

queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new = الأولوية والحدّ للمهام التي ستُقبل.
    المجلد والسياسة للمهام المقبولة حديثًا.
    تستمر المهام النشطة. يرث inherit قيم القالب.

queues-tui-waiting-for-confirmation = بانتظار التأكيد…

queues-tui-queue = قائمة الانتظار

queues-tui-unavailable = غير متاح

queues-tui-priority = الأولوية

queues-tui-policy = السياسة

queues-tui-inherit-queue-values = توريث قيم الطابور

queues-tui-use-form-policy = استخدام سياسة النموذج

queues-tui-keep-applied-policy = الاحتفاظ بالسياسة المطبّقة

queues-tui-directories = المجلدات

queues-tui-replace-all-pending-directories = استبدال مجلدات جميع الصفوف المعلّقة

queues-tui-keep-every-pending-destination = الاحتفاظ بوجهة كل صف معلّق

queues-tui-destination = الوجهة

queues-tui-field-name-in-inherited-directory = الحقل لاسم الملف داخل المجلد الموروث

queues-tui-explicit-form-path = المسار المحدد في النموذج

queues-tui-destination-and-file-are-preserved = سيبقى الملف ووجهته محفوظين

queues-tui-accept-preview = [ قبول المعاينة ]

queues-tui-apply = [ تطبيق ]

queues-tui-preview = [ معاينة ]

queues-tui-refresh-revisions-keep-options = [ تحديث المراجعات والاحتفاظ بالخيارات ]

queues-tui-explicit-general-no-inheritance = [ استخدام الطابور العام صراحةً دون توريث ]

queues-tui-pending-options-confirm-afterward = خيارات معلّقة. أكّدها بعد ذلك.

queues-tui-local-capture-choosing-queue-does-not-create = إدخال محلي. اختيار الطابور لا ينشئ دفعة.

queues-tui-new-download-choosing-queue-does-not-add = تنزيل جديد. اختيار الطابور لا يضيف التنزيل.

queues-tui-preview-to-see-resolved-values-and-sources = عاين الخيارات لعرض القيم الفعلية ومصادرها.

queues-tui-custom = مخصص

queues-tui-every-pending-destination-is-kept = ستبقى وجهة كل صف معلّق محفوظة

queues-tui-no-inheritable-directory = لا يتوفر مجلد يمكن توريثه

queues-tui-enter-accept-v-sources-per-field = Enter قبول  v مصادر كل حقل

queues-tui-esc-then-o-preview-apply-reset = Esc ثم O لمعاينة التطبيق أو إعادة الضبط

queues-tui-arrows-space-changes-tab-selects-action = الأسهم/Space تغيير  Tab اختيار الإجراء

queues-tui-confirmed = تأكّد الإيصال.

queues-tui-observation-required = لا تتوفر قراءة حالية صالحة. احتفظ بالمسودة وانتظر قائمة الخدمة الخلفية قبل تحديث المراجعة.

queues-tui-catalog-current = القائمة الحالية من الخدمة الخلفية.

queues-tui-catalog-last-known = آخر قائمة معروفة. لم تُحدَّث المراجعات.

queues-tui-catalog-unavailable = القائمة غير متاحة. انتظر الخدمة الخلفية.

queues-tui-list-row = { $name }  { $active }/{ $limit }  في الانتظار: { $waiting }

queues-tui-global = عام

queues-tui-field-name = الاسم

queues-tui-field-priority = الأولوية low/normal/high

queues-tui-field-active = المهام النشطة 1–64

queues-tui-field-directory = الدليل: inherit أو none أو مسار

queues-tui-field-policy = السياسة inherit/custom

queues-tui-field-mode = الوضع: inherit/auto/sequential/manual

queues-tui-field-streams = التدفقات: inherit أو 1–64

queues-tui-field-rate = معدل المهمة: inherit أو 0 لإلغاء الحد الخاص

queues-tui-field-profile = الملف التعريفي: none أو UUID (الأسهم)

queues-tui-save = [ حفظ ]

queues-tui-refresh-revision = [ تحديث المراجعة وإبقاء الحقول ]

queues-tui-refresh-timeout = انتهت مهلة تحديث السجل. احتفظ بالتحديد وحدّث هذا المعرّف مجددًا.

queues-tui-record-retired = أُزيل السجل. احتفظ بالتحديد المعدّل وافحص الإيصال في المكتبة. التعيين معطّل.

queues-tui-refresh-mismatch = لم تتطابق نتيجة التحديث مع معرّف السجل أو مراجعته المسجّلة. احتفظ بالتحديد وحدّثه مجددًا.

queues-tui-original-unproven = فُحصت الحالة الحالية ولم يثبت قبول الطلب الأصلي. راجعها قبل التطبيق مجددًا.

queues-tui-preview-mismatch = هوية المعاينة غير متوقعة. حدّث البيانات ثم أعد المعاينة.

queues-tui-technical-error = تعذّر إكمال العملية. احتفظ بالتعديلات وافحص الحالة قبل إعادة المحاولة. تفاصيل تقنية قد تكون مختصرة: { $detail }

queues-tui-diagnostic-title = تشخيص العملية مع الاحتفاظ بالمسودة

queues-tui-diagnostic-help = ↑/↓ تمرير  v/Esc/Enter رجوع دون تطبيق

queues-tui-diagnostic-open = v عرض التشخيص الكامل والاحتفاظ بالتعديلات

queues-common-aggregate = المعدل المشترك للطابور: { $rate }

queues-common-no-queue-cap = بلا حد للطابور

queues-common-rate-entry-error = أدخل لحدّ الطابور عددًا صحيحًا من 0 إلى 1099511627776 بايت في الثانية. تلغي القيمة 0 الحد المشترك.

queues-common-invalid-rate = معدل الطابور المشترك غير صالح. أدخل قيمة من 1 إلى 1099511627776 بايت في الثانية أو ألغِ الحد. ({ $code })

queues-common-rate-field = حدّ الطابور (بايت/ث، 0 = دون حد)

queues-common-rate-scope = تتشارك جميع تنزيلات HTTP النشطة في الطابور هذا الحد. تبقى الحدود الأخرى سارية.

queues-cli-help-aggregate-rate = الحد المشترك لحمولة HTTP في هذا الطابور بالبايت في الثانية. تلغيه القيمة 0. يسري على عمليات النقل الجارية والمستقبلية.
