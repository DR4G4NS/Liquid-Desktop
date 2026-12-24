## Links. Missing translations use the English catalog.

links-common-conflict = تغيّرت الدفعة. حدّث مراجعتها واحتفظ بالمسودة ثم أكّد من جديد. ({ $code })

links-common-invalid-batch = راجع الاسم والمجلد والقائمة. الحد الأقصى 64 KiB و128 سطرًا غير فارغ. ({ $code })

links-common-invalid-url = استخدم رابط HTTP أو HTTPS مباشرًا يخلو عنوانه من بيانات الاعتماد. راجع صفّه قبل القبول. ({ $code })

links-common-invalid-edit = تعذّر تطبيق التعديل. حدّث الدفعة وراجع صفوفها المعلّقة. ({ $code })

links-common-unavailable = لم تعد الدفعة متاحة. حدّث القائمة. تبقى المهام المقبولة محفوظة. ({ $code })

links-common-capacity = بلغ عدد الدفعات أو الطلبات المحتفظ بها الحد المسموح. راجع الدفعات المحفوظة قبل إنشاء أخرى. ({ $code })

links-common-entry-accepted = لهذا الصف مهمة مقبولة بالفعل. افتحها للتحكم فيها. ستبقى إعداداتها وقت القبول محفوظة. ({ $code })

links-common-empty-selection = حدّد صفًا معلّقًا واحدًا على الأقل قبل قبول الدفعة. ({ $code })

links-common-destination-conflict = تتشارك عدة عناصر الوجهة نفسها. أعد تسمية أحدها أو ألغِ تحديده. لن تُستبدل الملفات. ({ $code })

links-common-reference = تعذّر إثبات المرجع المقبول. حدّث الدفعة وتجنّب إنشاء مهمة بديلة. ({ $code })

links-common-queue-unavailable = لم يعد الطابور متاحًا. اختر طابورًا آخر وراجع الخيارات قبل تطبيقها. ({ $code })

links-common-input-selection = اختر من ملف نصي واحد إلى 8 ملفات نصية بترميز UTF-8.

links-common-input-path = اختر ملفًا بمسار أقصر، بحد أقصى 4096 بايت.

links-common-input-regular = اختر ملفًا عاديًا. يتعذّر استيراد المجلدات والوصلات الرمزية والأجهزة والأنابيب.

links-common-input-size = تجاوز الإدخال 64 KiB. قسّم الملف أو مجموعة الملفات المحددة.

links-common-input-utf8 = احفظ القائمة كنص بترميز UTF-8. يمكن أن تبدأ بعلامة ترتيب البايتات (BOM).

links-common-input-controls = ضع رابطًا واحدًا في كل سطر، وتجنّب محارف التحكم عدا CR وLF.

links-common-input-lines = تجاوز الإدخال 128 سطرًا غير فارغ. قسّم القائمة.

links-common-input-empty = لا توجد في هذا الإدخال أسطر تحتوي على روابط. اختر قائمة أخرى.

links-common-input-read = تعذّرت قراءة الإدخال كاملًا دون أن يتغيّر. تحقّق من إمكان الوصول إليه ثم أعد المحاولة.

links-common-input-cancelled = أُلغي الاستيراد.

links-common-input-busy = ما زالت عملية استيراد توشك على الاكتمال. انتظر قبل بدء أخرى.

links-common-input-file = الملف { $index }: { $message }

links-common-status-accepted = محفوظ في قائمة الانتظار

links-common-status-started = قُبل طلب البدء

links-common-status-already-accepted = مقبول بالفعل

links-common-status-rejected = مرفوض

links-common-duplicate-url = عنوان URL المُدخل نفسه حرفيًا

links-common-duplicate-destination = الوجهة نفسها

links-common-duplicate-entry = الصف { $id }

links-common-duplicate-job = المهمة { $id }

links-common-duplicate = { $kind }: { $target }

links-common-public-diagnostic = { $guidance }
    الرسالة العامة: { $message }
    إجراء الاسترداد: { $action }
    { $notice }

links-common-diagnostic-abbreviated = اختُصر التشخيص العام واحتُفظ بالسجل الخاص.

links-cli-input = { $message } ({ $code })

links-cli-queue-required = حدّد --queue لتخصيص خيارات الدفعة.

links-cli-invalid-directory = المجلد غير صالح.

links-cli-directory-choice = حدّد --directory أو --inherit-directory.

links-cli-directory-required = حدّد --directory.

links-cli-input-worker = تعذّرت قراءة الإدخال ضمن الحد المسموح. تحقّق من إمكان الوصول إليه ثم أعد المحاولة.

links-cli-edit-required = حدّد --output أو --url.

links-cli-list-empty = لا توجد دفعات. استخدم الأمر links create أو افتح قسم الروابط في واجهة الطرفية.

links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }

links-cli-batch = { $id }  r{ $revision }  { $name }

links-cli-snapshot = لقطة الدفعة: { $queue } بالمراجعة r{ $revision } / { $mode } / { $streams } / { $origin }

links-cli-directory = المجلد: { $path }

links-cli-retired = إيصال قبول سجل مُزال: { $id } بالمراجعة r{ $revision }. حُفظت إعداداته وقت القبول، ولم يعد مهمة حالية.

links-cli-pending-options-only = تصف إعدادات الدفعة الحالية الصفوف المعلّقة فقط. لمعرفة خيارات مهمة مقبولة راجع الإعدادات المسجّلة عند القبول.

links-cli-pending-queue = الطابور المطبّق على الصف المعلّق: { $queue } / { $priority }

links-cli-origins = السياسة: { $policy }، المجلد: { $directory }

links-cli-entry = { $id } [{ $selected }] { $name }  { $source }

links-cli-size-unknown = الحجم غير معروف

links-cli-size = الحجم المعايَن بالبايت: { $bytes }

links-cli-job = المهمة المقبولة: { $id }

links-cli-current = المهمة الحالية: { $id } بالمراجعة r{ $revision } / { $state }

links-cli-current-options = الخيارات الحالية: { $mode } / { $streams } / { $rate }

links-cli-current-queue = الطابور الحالي: { $queue } / { $priority }

links-cli-current-unavailable = الخيارات الحالية غير متاحة، ولقطة الإعدادات الأصلية لا تثبت أن الخيارات لا تزال كما كانت.

links-cli-result = الصف { $id }: { $status }

links-cli-removed = أُزيلت الدفعة { $id } وبقيت المهام والملفات محفوظة

links-cli-capture-path = الوجهة الأصلية المسجّلة عند القبول: { $path }

links-cli-current-path = الوجهة الحالية: { $path }

links-cli-pending-path = وجهة الصف المعلّق: { $path }

links-gui-one-link-per-line-pasting-does-not-start-downloads = ضع رابطًا واحدًا في كل سطر. لصق الروابط لا يبدأ التنزيلات.

links-gui-package-name = اسم الدفعة

links-gui-existing-destination-directory = مجلد الوجهة الموجود

links-gui-utf-8-file-path = مسار الملف النصي بترميز UTF-8

links-gui-leave-empty-to-keep-the-private-link = اتركه فارغًا للاحتفاظ بالرابط الخاص

links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = تقبل الدفعة حتى 64 KiB من النص الخالي من محارف NUL. قلّل حجم الإدخال.

links-gui-batch-prepared-for-review-no-downloads-have-been-started = جُهّزت الدفعة للمراجعة ولم تبدأ أي تنزيلات.

links-gui-review-changes-saved = حُفظت تعديلات المراجعة.

links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = حُفظت خيارات الصفوف المعلّقة. تحتفظ المهام المقبولة بإعداداتها.

links-gui-batch-restored-from-the-daemon = استُعيدت الدفعة من الخدمة الخلفية.

links-gui-batch-removed-jobs-and-files-are-kept = أُزيلت الدفعة واحتُفظ بالمهام والملفات.

links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = لم تُعد الخدمة الخلفية المراجعة المتوقعة. أعد تحميل الدفعة.

links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = انتظر اكتمال العملية الحالية أو احفظ التعديل أو تجاهله قبل الاستيراد. سيبقى الإدخال محفوظًا.

links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = اختر ثمانية ملفات روابط بترميز UTF-8 على الأكثر. لم يُحمّل أي ملف.

links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = تُقرأ الملفات في الخلفية. يجهّز الاستيراد النص فقط، وعند اختيار المراجعة تُحفظ الدفعة.

links-gui-enter-a-utf-8-file-path-with-one-link-per-line = أدخل مسار قائمة روابط بترميز UTF-8 أو ملف Metalink 4.

links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = أكّد خيارات الدفعة أو ألغها قبل الاستيراد. سيبقى الإدخال محفوظًا.

links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = احفظ تعديل الصف أو تجاهله قبل الاستيراد. سيبقى الإدخال محفوظًا.

links-gui-import-utf-8-link-files = استيراد ملفات روابط بترميز UTF-8

links-gui-could-not-open-the-picker-use-enter-path-to-load-a = تعذّر فتح نافذة اختيار الملفات. استخدم «إدخال مسار» لتحميل الملف.

links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = أُلغي الاستيراد ويمكنك تحرير الإدخال. إن كان النظام لا يزال يقرأ الملفات، فانتظر قبل الاستيراد مجددًا.

links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = تغيّر الإدخال أثناء القراءة. احتُفظ بالتغيير، فأعد الاستيراد لمراجعته.

links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = انتظر اكتمال الطلب أو احفظ التعديل الحالي أو تجاهله قبل لصق قائمة أخرى.

links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = يستخدم الإدخال الموجود طابورًا أو توريثًا أو سياسة مختلفة وسيُحتفظ به. راجع الروابط مجددًا ضمن خيارات الإضافة.

links-gui-paste-prepared-for-review-the-single-download-form-is-kept = جُهّز النص الملصق للمراجعة. بقي نموذج التنزيل المفرد محفوظًا.

links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = تجاوز الإدخال المجمّع 64 KiB. احتُفظ بالنص السابق. قلّل حجم النص أو استبدله في قسم الروابط.

links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = يتضمن الصف تغييرات غير محفوظة. احفظ التعديل أو تجاهله قبل المغادرة.

links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = أدخل روابط واسمًا للدفعة ومجلدًا موجودًا. الحد الأقصى للنص 64 KiB.

links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = لم تبقَ صفوف معلّقة أو تغيّرت هوية الدفعة. احتُفظ بالتحديد المعدّل دون تطبيق أي خيارات.

links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = احتُفظ بالتحديد محليًا. عند المراجعة ستُثبَّت قيمه لدى الخدمة الخلفية. لم يبدأ أي تنزيل بعد.

links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = تغيّرت الدفعة أثناء التحديد. أعد فتحها ومراجعتها. لم تُطبَّق أي خيارات.

links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = اختر الطابور العام أو طابورًا آخر لإعادة الضبط. ستبقى المراجعة السابقة محفوظة.

links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = لم يعد التأكيد يطابق الدفعة أو لم تبقَ صفوف معلّقة. أعد مراجعتها.

links-gui-save-or-discard-the-edit-before-changing-entries = احفظ التعديل أو تجاهله قبل الانتقال إلى صف آخر.

links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = أدخل اسم ملف خاليًا من فواصل المسارات وحدّد مجلدًا موجودًا. ستفحص الخدمة الخلفية الوجهة.

links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = احفظ تعديل الصف أو تجاهله قبل قبول الدفعة.

links-gui-save-or-discard-the-edit-before-removing-the-batch = احفظ التعديل أو تجاهله قبل إزالة الدفعة.

links-gui-custom-policy-for-pending-entries = سياسة مخصّصة للصفوف المعلّقة

links-gui-stream-ceiling-1-64 = الحد الأقصى لعدد التدفقات (1–64)

links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = المعدل بالبايت في الثانية (اتركه فارغًا أو أدخل 0 لإلغاء الحد الخاص)

links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = السياسة المخصّصة غير مكتملة أو غير صالحة. صحّح الحقول قبل التأكيد.

links-gui-custom-policy = سياسة مخصّصة

links-gui-confirm-pending-entry-options = تأكيد خيارات الصفوف المعلّقة

links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = غيّر عميل آخر الدفعة. احتفظ بالخيارات السابقة وأعد تحميل المراجعة ثم اختر من جديد. لن يُطبَّق هذا التأكيد.

links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = ستُستبدل مجلدات جميع الصفوف المعلّقة بما فيها المجلدات المخصّصة، مع الاحتفاظ بأسماء الملفات. ستحتفظ الصفوف المقبولة وملفاتها بحالتها الحالية.

links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = يُحتفظ بوجهة كل صف ومصدر اختيارها. سيقتصر التغيير على طابور الصفوف المعلّقة وأولويتها وسياستها.

links-gui-no-directory-choose-again = لم يُحدّد مجلد. اختر مجددًا

links-gui-keep-previous-options = الاحتفاظ بالخيارات السابقة

links-gui-refresh-revision-preview-keep-fields = تحديث المراجعة والمعاينة مع الاحتفاظ بالحقول

links-gui-import-files = استيراد ملفات…

links-gui-enter-path = إدخال مسار

links-gui-append-to-capture = إلحاق بالإدخال الحالي

links-gui-replace-capture = استبدال الإدخال الحالي

links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = استورد قوائم روابط بترميز UTF-8 أو مستند Metalink 4 واحدًا. الحد الأقصى 64 KiB و128 عنصرًا.

links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = عند اكتمال التحميل يحل النص الجديد محل الإدخال الحالي. يبقى النص السابق محفوظًا عند الإلغاء أو الخطأ.

links-gui-link-file = ملف روابط

links-gui-load-file = تحميل الملف

links-gui-no-directory = لم يُحدّد مجلد

links-gui-destination-directory = المجلد الوجهة

links-gui-prepare-a-batch = إعداد دفعة

links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = ألصق رابطًا واحدًا في كل سطر، بحد أقصى 128 عنصرًا و64 KiB. تحفظ المراجعة المسوّدة دون بدء التنزيل. لا تزال الأحجام مجهولة.

links-gui-package = الدفعة

links-gui-batch-links-one-per-line = روابط الدفعة، رابط واحد في كل سطر

links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = تجاوز النص الملصق 64 KiB أو احتوى على محرف NUL. لم يُدرج أي نص. قلّل حجم الإدخال.

links-gui-review-batch = مراجعة الدفعة

links-gui-batch-queue-and-inheritance = طابور الدفعة والخيارات الموروثة…

links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = تغيّر الطابور أو القالب أو الإعداد الأساسي العام. اطلب معاينة جديدة. يبقى النص والاسم والمجلد ومفتاح إعادة المحاولة محفوظة.

links-gui-saved-batches = الدفعات المحفوظة

links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = تظهر الدفعات التي جُهّزت هنا. يمكنك فتحها مجددًا من أي عميل يستخدم الملف التعريفي نفسه.

links-gui-reopen = فتح مجددًا

links-gui-record-not-observed-reload = لم يُقرأ السجل. أعد التحميل

links-gui-unknown-size = الحجم غير معروف

links-gui-edit = تحرير

links-gui-batch-entries = صفوف الدفعة

links-gui-edit-selected-entry = تحرير الصف المحدد

links-gui-back-to-entries = العودة إلى الصفوف

links-gui-invalid-origin-correct-this-entry-s-link = الأصل غير صالح. صحّح رابط هذا الصف.

links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = تطابقت القيم المدخلة حرفيًا، وهذا لا يثبت تطابق المحتوى. يمكنك الاحتفاظ بالعنصرين بتعيين وجهة مختلفة لكل منهما. لن يُتخطَّ أي عنصر تلقائيًا.

links-gui-replace-link-optional = استبدال الرابط (اختياري)

links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = اتركه فارغًا للاحتفاظ بالرابط الخاص. ستفحص الخدمة الخلفية الرابط البديل، ويُعرض هنا الأصل الحالي فقط.

links-gui-save-entry-changes = حفظ تغييرات الصف

links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = توجد تغييرات غير محفوظة. يعتمد قبول الدفعة على آخر مراجعة محفوظة فقط.

links-gui-discard-local-edit = تجاهل التعديل المحلي

links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = أُزيل سجل المهمة. تعرض الحقول القيم الأصلية التي حفظتها الدفعة. احتُفظ بالملفات، ولا يؤدي فتح هذا الإيصال إلى بدء مهمة أو استردادها.

links-gui-view-receipt-in-library = عرض الإيصال في المكتبة

links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = لهذا الصف مهمة بالفعل. تغيير مراجعة الدفعة لا يعدّل ملف المهمة ولا ينشئ نسخة منه.

links-gui-open-job-in-downloads = فتح المهمة في التنزيلات

links-gui-job-record = سجل المهمة

links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = افحص المهمة بمعرّف UUID أو أعد تحميل الدفعة لعرض سجلها الحالي. يبقى الإدخال الأصلي محفوظًا ولن يبدأ تنزيل آخر.

links-gui-batches-new = الدفعات / جديد

links-gui-save-or-discard-the-edit-before-returning-to-batches = احفظ التعديل أو تجاهله قبل العودة إلى الدفعات.

links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = هذه الخيارات محفوظة. تعديل الطابور لا يغيّر الدفعة. تعتمد إعادة الضبط مراجعة جديدة للصفوف المعلّقة فقط.

links-gui-select-all = تحديد الكل

links-gui-deselect-all = إلغاء تحديد الكل

links-gui-remove-batch = إزالة الدفعة…

links-gui-reconfigure-pending-queue-and-options = تغيير طابور الصفوف المعلّقة وخياراتها…

links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = غيّر عميل آخر الدفعة. احتُفظ بالتعديلات المحلية. إعادة التحميل تستبدل قيم الحقول بتلك الواردة في المراجعة الحالية.

links-gui-confirm-remove-this-batch = تأكيد إزالة هذه الدفعة

links-gui-keep-batch = الاحتفاظ بالدفعة

links-gui-save-selected-in-queue = حفظ العناصر المحددة في الطابور

links-gui-add-and-start-selected = إضافة العناصر المحددة وبدؤها

links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = يحفظ هذا الخيار العناصر الجديدة دون بدئها. يبدأ خيار الإضافة والبدء أيضًا مهام العناصر المحددة التي سبق قبولها وهي تنتظر البدء، ويترك سائر المهام المقبولة على حالها.

links-gui-links-and-batches = الروابط والدفعات

links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = في انتظار تأكيد الخدمة الخلفية. الطلب محفوظ، فتجنّب إرسال عملية أخرى.

links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = القراءة المحلية جارية. يمكنك الانتقال إلى التنزيلات والتحكّم في المهام، وسيظل الإدخال محفوظًا حتى انتهاء القراءة.

links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = ينهي النظام القراءة الملغاة. يمكنك تحرير الإدخال. سينتظر الاستيراد التالي انتهاءها.

links-gui-cancel-read = إلغاء القراءة

links-gui-retry-the-same-request = إعادة محاولة الطلب نفسه

links-gui-pending-entry-options = خيارات الصفوف المعلّقة

links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = الطابور العام · الخيارات الصريحة المحفوظة للصفوف المعلّقة. هذه القيم لا تثبت الخيارات السابقة للمهام المقبولة

links-gui-review-updated = حُدّثت المراجعة.

links-gui-included = مُدرج

links-gui-excluded = مُستبعَد

links-gui-included-2 = مُدرج

links-gui-include = إدراج

links-gui-captured-file-name = اسم الملف عند حفظ الإدخال

links-gui-file-name = اسم الملف

links-gui-captured-directory = المجلد عند حفظ الإدخال

links-gui-this-entry-s-directory = مجلد هذا الصف

links-gui-discard-edit-and-reload = تجاهل التعديل وإعادة التحميل

links-gui-reload-review = إعادة تحميل المراجعة

links-gui-import-complete = { $files ->
        [zero] لم يُستورد أي ملف.
        [one] استُورد ملف واحد.
        [two] استُورد ملفان.
        [few] استُوردت { $files } ملفات.
        [many] استُورد { $files } ملفًا.
       *[other] عدد الملفات المستوردة: { $files }.
    } راجع النص واختر «مراجعة الدفعة». لم تبدأ أي تنزيلات.

links-gui-submission-summary = المقبول حديثًا: { $accepted } · ما بدأ: { $started } · المقبول سابقًا: { $existing } · ما يحتاج إلى تصحيح: { $rejected }

links-gui-no-own-cap-aggregate = لا يوجد حد خاص. تبقى الحدود الإجمالية سارية

links-gui-policy-summary = { $mode } · الحد الأقصى للتدفقات: { $streams } · { $rate }

links-gui-retired-receipt = سجل مُزال · { $id } · من r{ $previous } إلى r{ $revision } · الإيصال { $sequence }

links-gui-job-details = سجل المهمة r{ $revision } · { $state } · { $policy } · { $destination }

links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }

links-gui-with-sources = { $summary } · { $sources }

links-gui-batch-placement = خيارات الصفوف المعلّقة · { $queue } · مراجعة الصفوف المعلّقة r{ $revision } · { $priority } · { $origin } · { $policy } · المجلد: { $directory }

links-gui-retired-provenance = { $receipt } · احتُفظ بالرابط والوجهة وقت القبول. يتعذر التحقق من الطابور والسياسة المطبّقين سابقًا.

links-gui-unobserved-provenance = معرّف UUID { $id } · احتُفظ بالرابط والوجهة وقت القبول. يلزم السجل الحالي للتحقق من الطابور والسياسة المطبّقين. افحص المعرّف أو أعد التحميل.

links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · السياسة: { $policy } · الوجهة: { $directory }

links-gui-reconfigure-title = إعادة ضبط الدفعة «{ $name }» بالمراجعة r{ $revision }

links-gui-configure-scope = عدد الصفوف المعلّقة المشمولة: { $pending }، سواء كانت محددة أم لا. عدد الصفوف المقبولة: { $accepted }. تبقى مهامها وخياراتها محفوظة.

links-gui-new-directory-value = المجلد الجديد: { $directory }

links-gui-apply-pending = تطبيق على الصفوف المعلّقة وعددها { $pending }

links-gui-inherited-directory-value = المجلد الموروث من الطابور: { $directory }

links-gui-batch-counts = عدد الصفوف: { $entries } · المقبول: { $accepted }

links-gui-reopen-name = إعادة فتح الدفعة { $name }

links-gui-state-size = { $state } · { $size }

links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }

links-gui-toggle-row = تبديل إدراج الصف { $id }

links-gui-source-destination = { $source } · { $destination }

links-gui-entry-heading = الصف { $id }

links-gui-captured-origin-value = الأصل المحفوظ: { $origin }

links-gui-origin-value = الأصل: { $origin }

links-gui-selected-count = عدد الصفوف المحددة: { $selected } من { $total } · المساحة الإجمالية غير معروفة

links-gui-remove-title = إزالة الدفعة «{ $name }»

links-gui-remove-consequence = عدد المهام المقبولة التي ستُحفظ: { $accepted }. سيُزال سجل الدفعة وحده، وتبقى المهام والملفات محفوظة.

links-gui-observation-unavailable = لا تتوفر قراءة حالية للروابط. الإدخال المحلي محفوظ. انتظر قراءة صالحة من الخدمة الخلفية قبل المراجعة أو تطبيق التغييرات.

links-gui-observation-last-known = تُعرض آخر دفعات وطوابير معروفة. يبقى الإدخال والتعديلات محفوظة. انتظر قراءة حالية من الخدمة الخلفية قبل تطبيق التغييرات.

links-tui-the-capture-changed-loaded-text-was-not = تغيّر الإدخال، فلم يُطبَّق النص المحمّل. أعد الاستيراد.

links-tui-tab-action-arrows-space-change-enter-apply = Tab الإجراء | الأسهم/Space تغيير
    Enter تطبيق | Esc رجوع

links-tui-reading-esc-cancel-d-downloads-ctrl-c = القراءة جارية  Esc إلغاء | d التنزيلات
    Ctrl+C خروج

links-tui-waiting-esc-downloads-ctrl-c-quit = في الانتظار  Esc التنزيلات | Ctrl+C خروج

links-tui-f2-esc-back-up-down-scroll = F2/Esc رجوع | ↑/↓ تمرير

links-tui-up-down-pageup-pagedown-scroll-j-job = ↑/↓ وPageUp/PageDown للتمرير
    j المهمة | Esc/Enter رجوع

links-tui-g-confirm-pending-options-esc-enter-back = g تأكيد خيارات الصفوف المعلّقة
    Esc/Enter رجوع دون تطبيق

links-tui-n-new-f-import-enter-open-d = n جديد | f استيراد | Enter فتح
    d التنزيلات

links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter الحقل التالي | Ctrl+G الطابور
    Ctrl+O السياسة  F2 المصادر  Esc الدفعات

links-tui-tab-action-enter-line-button-esc-back = Tab الإجراء | Enter تأكيد السطر أو الزر
    Esc رجوع | Ctrl+U مسح المسارات

links-tui-space-mark-all-none-e-edit-v = Space تحديد  */- الكل/لا شيء  e تحرير  v الخيارات
    Ctrl+G الطابور  Ctrl+O السياسة  f استيراد
    h حفظ  i بدء  j المهمة  x إزالة  H المكتبة

links-tui-tab-field-enter-apply-blank-url-keeps = Tab الحقل | Enter تطبيق | URL فارغ للاحتفاظ بالرابط | Esc رجوع

links-tui-h-confirm-save-esc-back = h تأكيد الحفظ | Esc رجوع

links-tui-i-confirm-start-esc-back = i تأكيد البدء | Esc رجوع

links-tui-x-confirm-remove-batch-only-esc-back = x تأكيد إزالة الدفعة وحدها | Esc رجوع

links-tui-capture-values-and-sources = قيم الإدخال ومصادرها

links-tui-last-preview-draft-changed = آخر معاينة. تغيّرت المسوّدة

links-tui-no-daemon-values-ctrl-g-previews = لا توجد قيم من الخدمة الخلفية. اضغط Ctrl+G للمعاينة.

links-tui-0-no-job-cap-global-host-caps = يلغي 0 حدّ المهمة الخاص. تبقى الحدود العامة وحدود المضيف والطابور سارية.

links-tui-all-pending-including-edited-paths-names-kept = يشمل جميع الصفوف المعلّقة بما فيها المسارات المعدّلة.
    تُحفظ الأسماء والصفوف المقبولة.
    ويحل مجلد الطابور محل مجلد الصفوف المعلّقة.

links-tui-options-of-all-pending-entries-only-each = تتغير خيارات جميع الصفوف المعلّقة فقط.
    تُحفظ كل وجهة ومصدر اختيارها.
    تُحفظ الصفوف المقبولة ومهامها.

links-tui-applied-queue = الطابور المطبّق

links-tui-priority = الأولوية

links-tui-policy = السياسة

links-tui-directory = المجلد

links-tui-captured-destination = الوجهة المسجّلة

links-tui-captured-origin = الأصل المسجّل

links-tui-previous-applied-options-are-not-verifiable-from = يتعذّر التحقق من الخيارات المطبّقة سابقًا بالاعتماد على هذا الإدخال. تصف إعدادات الدفعة الحالية الصفوف المعلّقة فقط.

links-tui-retired-acceptance = إيصال قبول سجل مُزال

links-tui-original-capture-data-not-current-job-options = هذه القيم من الإدخال الأصلي ولا تثبت إعدادات المهمة الحالية. يبقى الصف مقبولًا ولا ينشئ تنزيلًا جديدًا.

links-tui-accepted-actual-job-options-j-opens-effective = صف مقبول. تُعرض خيارات المهمة الفعلية. اضغط j لعرض سياستها السارية.

links-tui-refresh-batch-or-press-j-to-inspect = حدّث الدفعة أو اضغط j لفحص معرّف UUID نفسه. يبقى هذا الصف مقبولًا.

links-tui-links-one-per-line-64kib = رابط واحد في كل سطر، بحد أقصى 64 KiB

links-tui-inherited-directory-field-unused = المجلد الموروث (لا يُستخدم هذا الحقل)

links-tui-package-batch = الدفعة

links-tui-create-review-no-transfer = [ إعداد المراجعة دون بدء النقل ]

links-tui-import-files = [ استيراد ملفات… ]

links-tui-utf-8-files-up-to8-one-per = قوائم روابط أو مستند Metalink 4

links-tui-reading-files-capture-is-kept = تُقرأ الملفات مع الاحتفاظ بالإدخال

links-tui-esc-cancel-read = [ Esc إلغاء القراءة ]

links-tui-d-downloads-read-in-background = d التنزيلات. تستمر القراءة في الخلفية

links-tui-no-batches-n-new-or-paste-links = لا توجد دفعات. اضغط n للإنشاء أو ألصق روابط.
    راجع القائمة قبل البدء.

links-tui-batch = الدفعة

links-tui-selected = محدّد

links-tui-full-destination-name = المسار الكامل والاسم

links-tui-new-url-blank-keeps = عنوان URL الجديد (فارغ للاحتفاظ بالحالي)

links-tui-stored-url-stays-private-change-destination-to = يبقى عنوان URL المحفوظ خاصًا.
    غيّر الوجهة للاحتفاظ بالعنصرين.

links-tui-apply-revision = [ تطبيق المراجعة ]

links-tui-remove-batch-only = إزالة الدفعة فقط

links-tui-save-selected = حفظ المحدد

links-tui-start-selected = بدء المحدد

links-tui-jobs-and-files-are-preserved = ستبقى المهام والملفات محفوظة.

links-tui-duplicates-are-literal-evidence-not-identity-go = تشير التكرارات إلى تطابق نصي دون إثبات هوية المحتوى. ارجع واختر وجهة مختلفة لكل عنصر للاحتفاظ بالاثنين. تُعرض أسباب الرفض لكل صف. الحجم غير معروف.

links-tui-size-unknown = الحجم غير معروف

links-tui-retired = مُزال

links-tui-error = خطأ

links-tui-reload = إعادة تحميل

links-tui-warning = تحذير

links-tui-ready = جاهز

links-tui-retired-acceptance-original-capture = إيصال قبول سجل مُزال مع الإدخال الأصلي

links-tui-policy-prepared = أُعدّت السياسة محليًا. اضغط Ctrl+G لمراجعة الطابور والنطاق.

links-tui-pending-capture = انتظر تأكيد عملية الروابط المعلّقة. سيبقى الإدخال محفوظًا.

links-tui-invalid-paste = النص الملصق غير صالح أو أكبر من 64 KiB. احتُفظ بالإدخال. قسّم القائمة أو أزِل محارف التحكم.

links-tui-invalid-input = الإدخال غير صالح أو تجاوز الحجم المسموح. صحّح الحقل. ستبقى المسودة محفوظة.

links-tui-no-pending-config = لا توجد صفوف معلّقة لضبطها. تحتفظ المهام المقبولة بخياراتها.

links-tui-no-pending-options = لا توجد صفوف معلّقة. اضغط j لفتح خيارات كل مهمة.

links-tui-recipe-preview = اضغط Ctrl+G لمعاينة القالب وقبوله قبل إنشاء الدفعة.

links-tui-incomplete-response = استجابة الدفعة غير مكتملة. احتفظ بالمسودة وافحص الطلب نفسه قبل إعادة المحاولة.

links-tui-batch-removed = أُزيلت الدفعة واحتُفظ بالمهام والملفات.

links-tui-retry-notice = كرّر الإجراء نفسه عند الحاجة. يبقى المفتاح والمراجعة محفوظين.

links-tui-read-cancelled = أُلغيت القراءة واحتُفظ بالإدخال.

links-tui-technical-error = تعذّر إعداد الوجهة. راجع المسار. ستبقى المسوّدة محفوظة. تفاصيل تقنية قد تكون مختصرة: { $detail }

links-tui-imported-count = { $files ->
        [zero] لم يُحمَّل أي ملف.
        [one] حُمّل ملف واحد.
        [two] حُمّل ملفان.
        [few] حُمّلت { $files } ملفات.
        [many] حُمّل { $files } ملفًا.
       *[other] عدد الملفات المحمّلة: { $files }.
    } راجع الإدخال قبل الإنشاء. لم يبدأ أي تنزيل.

links-tui-submission-counts = المقبول: { $accepted }، ما بدأ: { $started }، المرفوض: { $rejected }

links-tui-field-value = { $label }: { $value }

links-tui-policy-values = { $mode } / { $streams } / { $rate }

links-tui-global-stamp = بصمة المراجعة العامة r{ $revision }

links-tui-queue-stamp = الطابور { $id } بالمراجعة r{ $revision }

links-tui-identity = { $name }
    المعرّف: { $id }
    المراجعة r{ $revision }

links-tui-queue-pending = { $name } بالمراجعة r{ $revision } | عدد الصفوف المعلّقة: { $pending }

links-tui-entry-identity = الدفعة { $id } بالمراجعة r{ $revision } / الصف { $entry }

links-tui-job-id = المهمة: { $id }

links-tui-retired-record = { $label }: { $id } r{ $revision }

links-tui-queue-policy-snapshot = لقطة الطابور عند المراجعة r{ $revision }: { $policy }

links-tui-queue-creation = الطابور عند الإنشاء: { $name } بالمراجعة r{ $revision }

links-tui-append-capture = [ إلحاق بالإدخال الحالي ]

links-tui-replace-capture = [ استبدال الإدخال الحالي ]

links-tui-back-without-reading = [ رجوع دون قراءة ]

links-tui-jobs = المهام

links-tui-selection-count = { $selected }/{ $entries }

links-tui-confirmation = { $action }
    { $name }
    المراجعة r{ $revision } | الصفوف المحددة: { $rows }
    عدد التحذيرات: { $warnings }
    { $description }

links-tui-review-heading = { $name } | r{ $revision } | { $size }

links-tui-row-name = { $entry } { $name }

links-tui-submission-result = { $status }: { $problem }

links-tui-public-diagnostic-message = رسالة التشخيص العامة:

links-tui-public-diagnostic-action = الإجراء المقترح في التشخيص العام:

links-tui-public-diagnostic-abbreviated = التشخيص العام مختصر بالفعل. السجل الخاص محفوظ.

links-package-title = الحزم

links-package-none = بلا حزمة

links-package-legacy = لم تُسجّل حزمة عند القبول

links-package-create = إنشاء حزمة

links-package-rename = إعادة تسمية الحزمة

links-package-assign = تعيين الصفوف

links-package-remove = إزالة الحزمة الفارغة

links-package-unconfirmed = لم يُؤكَّد التعديل. افحص الدفعة وحزمها قبل اتخاذ قرار. لن يُرسل التعديل مجددًا.

links-package-scope = { $action } · الدفعة { $batch }، المراجعة { $revision } · الصفوف: { $rows }

links-package-label = { $name } (المعرّف { $id })

links-package-row-accepted = الصف { $row } · مقبول: { $label }

links-package-row-pending = الصف { $row } · معلّق: { $label }

links-package-heading = حزم الدفعة { $batch } · المراجعة { $revision }

links-package-no-origin = المهمة { $id } بلا دفعة مصدر مسجّلة.

links-package-origin = المهمة { $id } · قُبلت من الدفعة { $batch }، الصف { $row } · { $label }

links-package-invalid-name = [{ $code }] أدخل اسمًا طوله من 1 إلى 128 بايت بترميز UTF-8، دون محارف تحكّم أو مسافات في بدايته أو نهايته.

links-package-capacity = [{ $code }] بلغت الدفعة حدّها البالغ 16 حزمة. أزِل حزمة غير مستخدمة قبل إنشاء أخرى.

links-package-not-found = [{ $code }] لم يُعثر على هذه الحزمة في الدفعة. افحص معرّفات الحزم الحالية.

links-package-invalid-rows = [{ $code }] أدخل من معرّف واحد إلى 128 معرّفًا متميزًا لصفوف معلّقة في هذه الدفعة.

links-package-entry-accepted = [{ $code }] يحتفظ الصف المقبول بحزمته الأصلية. استبعده من التعديل.

links-package-not-empty = [{ $code }] انقل الصفوف المعلّقة إلى خارج هذه الحزمة قبل إزالتها.

links-package-group = { $label } · المحدد: { $selected } · المعلّق: { $pending } · المقبول: { $accepted }

links-package-space = { $unknown ->
        [0] الصفوف المعلّقة المحددة · المجموع بالبايت: { $bytes } · عدد الأحجام المجهولة: 0.
       *[other] الصفوف المعلّقة المحددة · المجموع الفرعي المعروف بالبايت: { $bytes } · عدد الأحجام المجهولة: { $unknown } · المجموع الكلي مجهول.
    }

links-package-all-selected = عدد العناصر المحددة في كل الحزم: { $count }. التجميع في حزم لا يغيّر ترتيب إرسالها.

links-package-tui-open = P الحزم

links-package-tui-keys = ←/→ المجموعة · ↑/↓ الصف · Space تحديد · N إنشاء · R إعادة التسمية · A تعيين · D إزالة · F5 تحديث · Esc رجوع

links-package-tui-name-keys = Enter مراجعة · Esc رجوع

links-package-tui-confirm-keys = Y تطبيق · PgUp/PgDn تمرير · Esc رجوع. بعد تعارض أو تعديل غير مؤكّد: F5 للتحديث وEnter لمراجعة النسخة الجديدة.

links-package-tui-origin = F8 المصدر

links-package-tui-origin-keys = F5 تحديث · ↑/↓ تمرير · Esc رجوع

links-package-cli-help = افحص حزم دفعة واحدة أو عدّلها. تتطلب التعديلات مراجعة الدفعة التي عاينتها.

links-package-cli-list = اعرض الحزم والصفوف في مراجعة الدفعة المطلوبة تحديدًا.

links-package-cli-origin = افحص سجل الدفعة الأصلية لمهمة واحدة.

links-package-cli-name = اسم الحزمة من 1 إلى 128 بايت بترميز UTF-8، دون مسافات في البداية أو النهاية.

links-package-cli-rows = معرّفات الصفوف المعلّقة المطلوبة، مفصولة بفواصل إنجليزية أو مسافات.

links-package-cli-revision = استخدم مراجعة الدفعة التي عاينتها. عند حدوث تعارض تلزم مراجعته.

links-package-cli-none = ألغِ تعيين الحزمة للصفوف المذكورة وحدها.

links-package-cli-package = المعرّف الموجب لحزمة في هذه الدفعة.

links-package-cli-reread = لم تعد قراءتا الحزم والدفعة تعبّران عن المراجعة نفسها. افحص الدفعة مجددًا.

links-package-refresh = تحديث الحزم

links-package-back = رجوع

links-package-confirm = تأكيد التعديل

links-package-name = اسم الحزمة

links-package-mark-row = تحديد الصف أو إلغاء تحديده

links-package-inspect-origin = فحص الدفعة الأصلية

links-package-pending = في انتظار التأكيد…

links-package-review = مراجعة تعديل الحزمة

links-package-detail-stale = تغيّرت الدفعة. حدّث حزمها وراجع مسودتك قبل التطبيق.

links-package-marks = الصفوف المحددة: { $rows }

links-package-prev = المجموعة السابقة

links-package-next = المجموعة التالية

links-gui-drop-occupied = أكمل أو أغلق المحرر الحالي أو العملية المعلّقة، ثم أفلِت الروابط مجددًا. احتُفظ بموضعك وإدخالك.

links-gui-drop-line = الرابط المُفلَت في السطر { $line } ليس عنوان HTTP(S) صالحًا خاليًا من بيانات الاعتماد، أو يزيد طوله على 8192 بايت. لم يُضَف شيء.

links-gui-drop-invalid = أفلِت رابط HTTP(S) واحدًا أو أكثر دون بيانات اعتماد. لم يُضَف شيء.

links-gui-drop-read-failed = تعذّرت على Liquid قراءة البيانات التي أفلَتَّها. احتُفظ بالمسودة. أفلِت الروابط مجددًا أو انسخها وألصقها ضمن الروابط.

links-gui-drop-limit = ستتجاوز القائمة 128 رابطًا أو 64 KiB. اختصرها ثم أفلِتها مجددًا. لم يُضَف شيء.

links-gui-drop-controls = يتضمن الإدخال الحالي محارف تحكّم. عدّله قبل إفلات روابط جديدة. لم يُضَف شيء.

links-gui-drop-prepared = أُلحقت الروابط المُفلَتة بالإدخال. راجع القائمة قبل حفظ الدفعة.

links-gui-drop-dismiss = إغلاق

clipboard-title = الحافظة

clipboard-watch = مراقبة الروابط المنسوخة (F9)

clipboard-suspend = المراقبة نشطة · إيقاف (F9)

clipboard-https = HTTPS فقط

clipboard-review = إضافة الرابط المنسوخ إلى المسوّدة

clipboard-added = أُضيف الرابط المنسوخ إلى المسوّدة. راجعها قبل الحفظ.

clipboard-unavailable = المراقبة غير متاحة في هذه الجلسة. ألصق الروابط في المسودة.

clipboard-starting = جارٍ الاتصال بالحافظة…

clipboard-finish-editor = أكمل التعديل أو العملية الحالية ثم أضف الرابط المنسوخ إلى المسودة.

clipboard-tui-paste = F8 لصق
clipboard-tui-append = F8 إلحاق
clipboard-tui-appended = أُضيف النص إلى المسوّدة. راجعها قبل الحفظ.
clipboard-tui-ssh = الحافظة معطّلة عبر SSH.
clipboard-tui-reading = جارٍ قراءة الحافظة…
clipboard-tui-paste-failed = تعذّر اللصق. تحقّق من النص المنسوخ.
clipboard-tui-start = F9 مراقبة الروابط المنسوخة

clipboard-tui-unavailable = لصق يدوي · F9 إعادة محاولة المراقبة

clipboard-tui-starting = جارٍ الاتصال بالحافظة · F9 إيقاف

clipboard-tui-active = مراقبة الحافظة نشطة · F9 إيقاف

clipboard-tui-https = HTTPS دون ? أو # · Ctrl+T تصفية

clipboard-tui-http = HTTP/HTTPS دون ? أو # · Ctrl+T تصفية

clipboard-tui-review = Ctrl+Y إضافة الرابط المنسوخ إلى المسوّدة

clipboard-rule = روابط HTTP(S) بلا بيانات اعتماد أو سلسلة استعلام أو جزء عنوان.

clipboard-stopping = جارٍ إيقاف مراقبة الحافظة…

clipboard-failed = تعذّرت مراقبة الحافظة. تحقّق من أذونات الحافظة في هذه الجلسة ثم أعد المحاولة، أو ألصق النص يدويًا.

clipboard-tui-failed = خطأ في الحافظة · F9 إعادة المحاولة أو اللصق

clipboard-tui-permission = تحقّق من الإذن أو ألصق النص · F9 إعادة المحاولة

clipboard-permission = امنح Liquid إذن قراءة الحافظة من إعدادات النظام أو ألصق الروابط يدويًا.

links-metalink-invalid = يتطلب مستند Metalink 4 اسم ملف بسيطًا وبصمة SHA-256 للملف كاملًا، وما بين رابط HTTP(S) واحد وخمسة روابط لكل ملف. ({ $code })

links-metalink-separate = استورد كل مستند XML على حدة في إدخال فارغ.

links-metalink-reference = بصمة Metalink SHA-256: { $hash } · عدد الروابط البديلة: { $count }

links-xml-invalid = استخدم مستند Metalink 4 واحدًا بترميز UTF-8 دون DTD. الحد الأقصى 64 KiB و4096 عقدة XML. ({ $code })
