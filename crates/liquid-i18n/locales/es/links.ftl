### Enlaces: presentación; las intenciones y los errores canónicos no se traducen.
links-common-conflict = El lote cambió. Actualiza su revisión, conserva el borrador y vuelve a confirmar. ({ $code })
links-common-invalid-batch = Revisa el nombre, la carpeta y la lista: como máximo 64 KiB y 128 líneas no vacías. ({ $code })
links-common-invalid-url = Usa un enlace HTTP o HTTPS directo, sin credenciales en la URL. Revisa esa fila antes de aceptar. ({ $code })
links-common-invalid-edit = No se pudo aplicar la edición. Actualiza el lote y revisa las filas pendientes. ({ $code })
links-common-unavailable = El lote ya no está disponible. Actualiza la lista; los trabajos aceptados se conservan. ({ $code })
links-common-capacity = Se alcanzó un límite de lotes o de intenciones retenidas. Revisa los lotes guardados antes de crear otro. ({ $code })
links-common-entry-accepted = Esta fila ya tiene un trabajo aceptado. Abre ese trabajo para controlarlo; no se reescribe su captura. ({ $code })
links-common-empty-selection = Selecciona al menos una fila pendiente antes de aceptar el lote. ({ $code })
links-common-destination-conflict = Varias entradas usan el mismo destino. Cambia el nombre o desmarca una de ellas; no se sobrescriben archivos. ({ $code })
links-common-reference = No se puede acreditar una referencia aceptada. Actualiza el lote; no crees otro trabajo para sustituirla. ({ $code })
links-common-queue-unavailable = La cola ya no está disponible. Elige otra y revisa las opciones antes de aplicar. ({ $code })
links-common-input-selection = Selecciona entre 1 y 8 archivos de texto UTF-8.
links-common-input-path = Selecciona un archivo con una ruta más corta (máximo 4096 bytes).
links-common-input-regular = Selecciona un archivo regular; no se importan directorios, enlaces simbólicos, dispositivos o pipes.
links-common-input-size = La entrada supera 64 KiB. Divide el archivo o la selección.
links-common-input-utf8 = Guarda la lista como texto UTF-8; se admite un BOM inicial.
links-common-input-controls = Usa un enlace por línea, sin controles distintos de CR y LF.
links-common-input-lines = La entrada supera 128 líneas no vacías. Divide la lista.
links-common-input-empty = La entrada no contiene líneas de enlaces. Elige otra lista.
links-common-input-read = No se pudo leer la entrada completa y estable. Comprueba el acceso y vuelve a intentarlo.
links-common-input-cancelled = Importación cancelada.
links-common-input-busy = Una importación sigue terminando. Espera antes de iniciar otra.
links-common-input-file = Archivo { $index }: { $message }
links-common-status-accepted = Guardada en cola
links-common-status-started = Inicio aceptado
links-common-status-already-accepted = Ya aceptada
links-common-status-rejected = Rechazada
links-common-duplicate-url = Misma URL literal de entrada
links-common-duplicate-destination = Mismo destino
links-common-duplicate-entry = fila { $id }
links-common-duplicate-job = trabajo { $id }
links-common-duplicate = { $kind }: { $target }
links-common-public-diagnostic =
    { $guidance }
    Mensaje público: { $message }
    Acción indicada: { $action }
    { $notice }
links-common-diagnostic-abbreviated = Diagnóstico público abreviado; el registro privado se conserva.
links-cli-input = { $message } ({ $code })
links-cli-queue-required = Indica --queue para personalizar opciones del lote.
links-cli-invalid-directory = Carpeta inválida.
links-cli-directory-choice = Indica --directory o --inherit-directory.
links-cli-directory-required = Indica --directory.
links-cli-input-worker = No se pudo leer la entrada acotada. Comprueba el acceso y vuelve a intentarlo.
links-cli-edit-required = Indica --output o --url.
links-cli-list-empty = No hay lotes. Usa links create o Enlaces en la TUI.
links-cli-list-row = { $id }  r{ $revision }  { $selected }/{ $total }  { $name }
links-cli-batch = { $id }  r{ $revision }  { $name }
links-cli-snapshot = Snapshot del lote: { $queue } r{ $revision } / { $mode } / { $streams } / { $origin }
links-cli-directory = Carpeta: { $path }
links-cli-retired = Aceptación retirada: { $id } r{ $revision }; captura original conservada, no es un trabajo actual.
links-cli-pending-options-only = La configuración actual del lote describe sólo las filas pendientes; no acredita las opciones anteriores de un trabajo.
links-cli-pending-queue = Cola aplicada a la fila pendiente: { $queue } / { $priority }
links-cli-origins = Política: { $policy }; carpeta: { $directory }
links-cli-entry = { $id } [{ $selected }] { $name }  { $source }
links-cli-size-unknown = Tamaño: desconocido
links-cli-size = Tamaño observado en bytes: { $bytes }
links-cli-job = Trabajo aceptado: { $id }
links-cli-current = Trabajo actual: { $id } r{ $revision } / { $state }
links-cli-current-options = Opciones actuales: { $mode } / { $streams } / { $rate }
links-cli-current-queue = Cola actual: { $queue } / { $priority }
links-cli-current-unavailable = Opciones actuales no disponibles; la captura original no acredita las opciones actuales.
links-cli-result = Fila { $id }: { $status }
links-cli-removed = Lote retirado; trabajos y archivos conservados: { $id }
links-cli-capture-path = Destino de captura original: { $path }
links-cli-current-path = Destino actual: { $path }
links-cli-pending-path = Destino de la fila pendiente: { $path }

# GPUI Links/import/batches; integration fragment, not a runtime resource.
links-gui-one-link-per-line-pasting-does-not-start-downloads = Pega un enlace por línea
links-gui-package-name = Nombre del lote
links-gui-existing-destination-directory = Carpeta de destino existente
links-gui-utf-8-file-path = Ruta del archivo UTF-8
links-gui-leave-empty-to-keep-the-private-link = Vacío conserva el enlace privado
links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul = El lote admite como máximo 64 KiB de texto, sin caracteres NUL. Reduce la entrada.
links-gui-batch-prepared-for-review-no-downloads-have-been-started = Lote preparado para revisar. Todavía no se iniciaron descargas.
links-gui-review-changes-saved = Cambios de revisión guardados.
links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration = Opciones de las pendientes guardadas. Los trabajos aceptados conservan su configuración.
links-gui-batch-restored-from-the-daemon = Lote recuperado desde el daemon.
links-gui-batch-removed-jobs-and-files-are-kept = Lote quitado. Los trabajos y archivos se conservan.
links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch = Vuelve a cargar la lista para revisarla.
links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before = Espera la operación actual o guarda/descarta la edición antes de importar. La captura se conserva.
links-gui-select-at-most-8-utf-8-link-files-none-were-loaded = Selecciona como máximo 8 archivos de enlaces UTF-8. No se cargó ninguno.
links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves = Leyendo archivos en segundo plano. Importar sólo prepara texto; Revisar guarda el lote.
links-gui-enter-a-utf-8-file-path-with-one-link-per-line = Introduce la ruta de una lista UTF-8 o de un archivo Metalink 4.
links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept = Confirma o cancela las opciones del lote antes de importar. La captura se conserva.
links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is = Guarda o descarta la edición de entrada antes de importar. La captura se conserva.
links-gui-import-utf-8-link-files = Importar archivos de enlaces UTF-8
links-gui-could-not-open-the-picker-use-enter-path-to-load-a = No se pudo abrir el selector. Usa Escribir ruta para cargar un archivo.
links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is = Importación cancelada; puedes editar la captura. Si el sistema aún termina la lectura, espera antes de importar de nuevo.
links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import = La captura cambió durante la lectura. Conservé esa edición; importa de nuevo para revisarla.
links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting = Termina la solicitud o guarda/descarta la edición actual antes de pegar otro lote. La captura anterior se conserva.
links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is = La captura existente usa otra cola, herencia o política y se conserva. El texto entrante no se guardó. Revisa la captura o vacía su texto y vuelve a copiar/pegar los enlaces con las opciones de Añadir.
links-gui-paste-prepared-for-review-the-single-download-form-is-kept = Pegado preparado para revisar; el formulario de descarga individual se conserva.
links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept = La captura combinada supera 64 KiB. Conservé la entrada anterior; reduce o reemplaza el texto en Enlaces.
links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before = Hay cambios de entrada sin guardar. Guarda o descarta la edición antes de salir.
links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts = Introduce enlaces, un nombre de lote y una carpeta existente. El texto admite hasta 64 KiB.
links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is = No quedan pendientes o cambió la identidad del lote. La selección editada se conserva; no se aplicó nada.
links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon = Elección local guardada. Revisar congelará sus valores en el daemon; todavía no se descargó nada.
links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option = El lote cambió durante la elección. Reábrelo y vuelve a revisar; no se aplicó ninguna opción.
links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is = Elige General u otra cola para reconfigurar; la revisión anterior se conserva.
links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending = La confirmación ya no coincide con el lote o no quedan pendientes. Revisa otra vez.
links-gui-save-or-discard-the-edit-before-changing-entries = Guarda o descarta la edición antes de cambiar de entrada.
links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the = Escribe un nombre de archivo, sin separadores, y una carpeta existente. El daemon comprobará el destino.
links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch = Guarda o descarta la edición de entrada antes de aceptar el lote.
links-gui-save-or-discard-the-edit-before-removing-the-batch = Guarda o descarta la edición antes de quitar el lote.
links-gui-custom-policy-for-pending-entries = Política personalizada para las entradas pendientes
links-gui-stream-ceiling-1-64 = Techo de flujos (1–64)
links-gui-rate-bytes-s-empty-or-0-has-no-own-cap = Límite bytes/s (vacío o 0 sin límite propio)
links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming = Política personalizada incompleta o inválida. Corrige los campos antes de confirmar.
links-gui-custom-policy = Política personalizada
links-gui-confirm-pending-entry-options = Confirmar opciones de pendientes
links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review = Otro cliente cambió el lote. Conserva las opciones anteriores, recarga la revisión y vuelve a elegir; esta confirmación no se aplicará.
links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every = Se REEMPLAZAN las carpetas de TODAS las pendientes, incluidas las personalizadas. Se conserva cada nombre de archivo. Las aceptadas y sus archivos no cambian.
links-gui-the-destination-and-its-origin-are-kept-for-every-row-only = Se conserva el destino y su procedencia de CADA fila. Sólo cola, prioridad y política de las pendientes cambian.
links-gui-no-directory-choose-again = Sin carpeta: vuelve a elegir
links-gui-keep-previous-options = Conservar opciones anteriores
links-gui-refresh-revision-preview-keep-fields = Actualizar revisión/vista previa; conservar campos
links-gui-import-files = Importar archivos…
links-gui-enter-path = Escribir ruta
links-gui-append-to-capture = Añadir al final
links-gui-replace-capture = Reemplazar lista
links-gui-utf-8-files-up-to-8-files-128-lines-and-64 = Importa listas UTF-8 o un documento Metalink 4, con un máximo de 64 KiB y 128 entradas.
links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error = Al cargar correctamente, se reemplazará el texto de la captura. Cancelar o un error conserva el anterior.
links-gui-link-file = Archivo de enlaces
links-gui-load-file = Cargar archivo
links-gui-no-directory = Sin carpeta
links-gui-destination-directory = Carpeta de destino
links-gui-prepare-a-batch = Añadir varios enlaces
links-gui-paste-one-link-per-line-up-to-128-entries-and-64 = Pega un enlace por línea. El lote admite hasta 128 entradas y 64 KiB. Revisar guarda el borrador sin iniciar descargas. Los tamaños se conocen después.
links-gui-package = Nombre del grupo
links-gui-batch-links-one-per-line = Enlaces del lote, uno por línea
links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted = No se pudo pegar el texto. Reduce el contenido a 64 KiB como máximo y elimina los caracteres NUL.
links-gui-review-batch = Revisar enlaces
links-gui-batch-queue-and-inheritance = Opciones
links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text = Cambió la cola, el perfil de transferencia o la configuración global. Actualiza la vista previa. Se conservan el texto, el nombre, la carpeta y la clave de reintento.
links-gui-saved-batches = Lotes guardados
links-gui-prepared-batches-appear-here-and-can-be-reopened-from-any-client = Los lotes preparados aparecerán aquí y podrán reabrirse desde cualquier cliente del perfil.
links-gui-reopen = Reabrir
links-gui-record-not-observed-reload = Registro no observado; recarga
links-gui-unknown-size = Tamaño desconocido
links-gui-edit = Editar
links-gui-batch-entries = Entradas del lote
links-gui-edit-selected-entry = Editar entrada seleccionada
links-gui-back-to-entries = Volver a filas
links-gui-invalid-origin-correct-this-entry-s-link = Origen no válido: corrige el enlace de esta entrada.
links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both = Hay datos idénticos en estas entradas, aunque el contenido podría variar. Puedes conservar ambas con destinos distintos.
links-gui-replace-link-optional = Reemplazar enlace (opcional)
links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a = Vacío conserva el enlace privado. El daemon revalida un reemplazo; aquí sólo aparece el origen actual.
links-gui-save-entry-changes = Guardar cambios de entrada
links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved = Hay cambios sin guardar. Aceptar el lote usará únicamente la revisión guardada.
links-gui-discard-local-edit = Descartar edición local
links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved = El registro del trabajo fue retirado. Los campos muestran la captura original guardada del lote. Sus archivos se conservaron; este recibo no inicia ni recupera un trabajo.
links-gui-view-receipt-in-library = Ver recibo en Biblioteca
links-gui-this-entry-already-has-a-job-changing-the-batch-review-does = Esta entrada ya tiene un trabajo. Cambiar la revisión del lote no modifica su archivo ni lo duplica.
links-gui-open-job-in-downloads = Abrir trabajo en Descargas
links-gui-job-record = Registro del trabajo
links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain = Consulta el trabajo por UUID o recarga el lote para obtener su registro actual. La captura se conserva y no se iniciará otra descarga.
links-gui-batches-new = Lotes / nuevo
links-gui-save-or-discard-the-edit-before-returning-to-batches = Guarda o descarta la edición antes de volver a los lotes.
links-gui-these-options-are-saved-editing-a-queue-does-not-change-the = Los ajustes del lote se conservan al editar una cola. Usa Reconfigurar para actualizar solo las entradas pendientes.
links-gui-select-all = Seleccionar todas
links-gui-deselect-all = Desmarcar todas
links-gui-remove-batch = Quitar lote…
links-gui-reconfigure-pending-queue-and-options = Reconfigurar cola y opciones de pendientes…
links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces = Otro cliente cambió el lote. Conservé la edición local; recargar reemplaza esos campos con la revisión actual.
links-gui-confirm-remove-this-batch = Confirmar: quitar este lote
links-gui-keep-batch = Conservar lote
links-gui-save-selected-in-queue = Guardar seleccionados en cola
links-gui-add-and-start-selected = Añadir e iniciar seleccionados
links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also = Guardar deja en espera las entradas nuevas. Añadir e iniciar también pone en marcha las que ya estaban guardadas en espera. Las demás conservan su estado.
links-gui-links-and-batches = Enlaces y lotes
links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do = Esperando confirmación del daemon. La intención se conserva; no envíes otra operación.
links-gui-local-read-in-progress-you-can-go-to-downloads-and-control = Lectura local en curso. Puedes ir a Descargas y controlar trabajos; la captura se conserva hasta completar.
links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable = El sistema termina la lectura cancelada. La captura está editable; otra importación espera a que termine.
links-gui-cancel-read = Cancelar lectura
links-gui-retry-the-same-request = Reintentar la misma solicitud
links-gui-pending-entry-options = Opciones de pendientes
links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past = General · opciones explícitas guardadas de pendientes; no demuestra opciones anteriores de trabajos aceptados
links-gui-review-updated = Revisión actualizada.
links-gui-included = incluida
links-gui-excluded = excluida
links-gui-included-2 = Incluida
links-gui-include = Incluir
links-gui-captured-file-name = Nombre capturado
links-gui-file-name = Nombre del archivo
links-gui-captured-directory = Carpeta capturada
links-gui-this-entry-s-directory = Carpeta de esta entrada
links-gui-discard-edit-and-reload = Descartar edición y recargar
links-gui-reload-review = Recargar revisión
links-gui-import-complete =
    { $files ->
        [one] Un archivo importado. Revisa el texto y pulsa Revisar lote. No se inició ninguna descarga.
       *[other] { $files } archivos importados. Revisa el texto y pulsa Revisar lote. No se inició ninguna descarga.
    }
links-gui-submission-summary = Nuevas aceptadas: { $accepted } · Iniciadas: { $started } · Ya aceptadas: { $existing } · Requieren corrección: { $rejected }
links-gui-no-own-cap-aggregate = Solo límites compartidos
links-gui-policy-summary = { $mode } · { $streams } flujos máx. · { $rate }
links-gui-retired-receipt = Registro retirado · { $id } · r{ $previous } → r{ $revision } · recibo { $sequence }
links-gui-job-details = Registro del trabajo r{ $revision } · { $state } · { $policy } · { $destination }
links-gui-queue-preview = { $name } r{ $revision } · { $priority } · { $origin } · { $policy }
links-gui-with-sources = { $summary } · { $sources }
links-gui-batch-placement = Opciones de pendientes · { $queue } · Revisión de pendientes r{ $revision } · { $priority } · { $origin } · { $policy } · Carpeta: { $directory }
links-gui-retired-provenance = { $receipt } · Se conserva la captura del enlace y destino. La cola y política aplicadas anteriormente no se pueden comprobar.
links-gui-unobserved-provenance = UUID { $id } · Se conserva la captura del enlace y destino. Sin el registro actual no se pueden comprobar la cola y política aplicadas; consulta el UUID o recarga.
links-gui-entry-provenance = { $kind } · { $queue } · { $priority } · Política: { $policy } · Destino: { $directory }
links-gui-reconfigure-title = Reconfigurar lote «{ $name }» r{ $revision }
links-gui-configure-scope = Se aplicará a { $pending } entradas pendientes, estén seleccionadas o no. { $accepted } entradas aceptadas conservan sus trabajos y opciones.
links-gui-new-directory-value = Nueva carpeta: { $directory }
links-gui-apply-pending = Aplicar a { $pending } pendientes
links-gui-inherited-directory-value = Carpeta heredada de cola: { $directory }
links-gui-batch-counts = { $entries } entradas · { $accepted } aceptadas
links-gui-reopen-name = Reabrir lote { $name }
links-gui-state-size = { $state } · { $size }
links-gui-entry-accessibility = { $id }: { $name }, { $selection }, { $caption }, { $provenance }
links-gui-toggle-row = Cambiar inclusión de fila { $id }
links-gui-source-destination = { $source } · { $destination }
links-gui-entry-heading = Entrada { $id }
links-gui-captured-origin-value = Origen capturado: { $origin }
links-gui-origin-value = Origen: { $origin }
links-gui-selected-count = { $selected } seleccionadas / { $total } · Espacio total desconocido
links-gui-remove-title = Quitar lote «{ $name }»
links-gui-remove-consequence = { $accepted } trabajos aceptados se conservan. Sólo se quita el registro del lote. No se borran trabajos ni archivos.
links-gui-observation-unavailable = Sin lectura actual de Enlaces. La captura local se conserva; espera una lectura válida del daemon para revisar o aplicar cambios.
links-gui-observation-last-known = Se muestran los últimos lotes y colas conocidos. La captura y edición se conservan; espera una lectura actual del daemon antes de aplicar cambios.

# F4.6 Links TUI proposal. Root merges; capture, selection, nonce and DTO contracts stay canonical.
links-tui-the-capture-changed-loaded-text-was-not = La captura cambió; el texto leído no se aplicó. Vuelve a importar.
links-tui-tab-action-arrows-space-change-enter-apply = Tab Acción · Flechas/Espacio Cambiar
    Enter Aplicar · Esc Volver
links-tui-reading-esc-cancel-d-downloads-ctrl-c = Leyendo; Esc cancelar · d Descargas
    Ctrl+C salir
links-tui-waiting-esc-downloads-ctrl-c-quit = Esperando; Esc Descargas · Ctrl+C salir
links-tui-f2-esc-back-up-down-scroll = F2/Esc Volver; Arriba/Abajo Desplazar
links-tui-up-down-pageup-pagedown-scroll-j-job = Arriba/Abajo/RePág/AvPág desplazar
    j Trabajo · Esc/Enter Volver
links-tui-g-confirm-pending-options-esc-enter-back = g Confirmar opciones de pendientes
    Esc/Enter Volver sin aplicar
links-tui-n-new-f-import-enter-open-d = n Nuevo · f Importar · Enter Abrir
    d Descargas
links-tui-tab-enter-field-ctrl-g-queue-ctrl = Tab/Enter Campo · Ctrl+G Cola
    Ctrl+O Política · Esc Lotes · Ctrl+U Vaciar
links-tui-tab-action-enter-line-button-esc-back = Tab acción · Enter línea/botón
    Esc volver · Ctrl+U vaciar rutas
links-tui-space-mark-all-none-e-edit-v = Espacio/*/- Selección · e Editar · v Opciones
    Ctrl+G Cola · Ctrl+O Política · f Importar
    h Guardar i Iniciar x Retirar H Biblio
links-tui-tab-field-enter-apply-blank-url-keeps = Tab campo · Enter aplicar · URL vacía conserva · Esc volver
links-tui-h-confirm-save-esc-back = h Confirmar guardar · Esc volver
links-tui-i-confirm-start-esc-back = i Confirmar iniciar · Esc volver
links-tui-x-confirm-remove-batch-only-esc-back = x Confirmar retirar sólo lote · Esc volver
links-tui-capture-values-and-sources = Valores y fuentes de captura
links-tui-last-preview-draft-changed = Última previsualización; borrador cambió
links-tui-no-daemon-values-ctrl-g-previews = Sin valores del daemon; Ctrl+G previsualiza.
links-tui-0-no-job-cap-global-host-caps = 0 quita el límite del trabajo; siguen los límites global, del host y de la cola.
links-tui-all-pending-including-edited-paths-names-kept = TODAS pendientes, incluso rutas editadas.
    Nombres intactos; aceptadas se conservan.
    Se reemplaza su carpeta por la de cola.
links-tui-options-of-all-pending-entries-only-each = Sólo opciones de TODAS las pendientes.
    Cada destino/origen se conserva.
    Las aceptadas y sus jobs se conservan.
links-tui-applied-queue = Cola aplicada
links-tui-priority = Prioridad
links-tui-policy = Política
links-tui-directory = Carpeta
links-tui-captured-destination = Destino capturado
links-tui-captured-origin = Origen capturado
links-tui-previous-applied-options-are-not-verifiable-from = Las opciones aplicadas anteriores no son verificables desde esta captura. La configuración actual del lote sólo describe las pendientes.
links-tui-retired-acceptance = Aceptación retirada
links-tui-original-capture-data-not-current-job-options = Datos originales de captura; no son opciones de un trabajo actual. La fila sigue aceptada y no crea otra descarga.
links-tui-accepted-actual-job-options-j-opens-effective = Aceptada: opciones reales del trabajo; j abre su política efectiva.
links-tui-refresh-batch-or-press-j-to-inspect = Recarga el lote o pulsa j para consultar el mismo UUID. La fila permanece aceptada.
links-tui-links-one-per-line-64kib = Enlaces: una línea por entrada;64KiB
links-tui-inherited-directory-field-unused = Carpeta heredada (campo sin uso)
links-tui-package-batch = Lote
links-tui-create-review-no-transfer = [ Crear revisión; no descarga ]
links-tui-import-files = [ Importar archivos... ]
links-tui-utf-8-files-up-to8-one-per = Listas de enlaces, Metalink 4
links-tui-reading-files-capture-is-kept = Leyendo archivos; captura conservada
links-tui-esc-cancel-read = [ Esc Cancelar lectura ]
links-tui-d-downloads-read-in-background = d: Descargas; lectura en segundo plano
links-tui-no-batches-n-new-or-paste-links = No hay lotes. n Nuevo o pega enlaces.
    Se revisan antes de iniciar.
links-tui-batch = Lote
links-tui-selected = Marcadas
links-tui-full-destination-name = Destino/nombre completo
links-tui-new-url-blank-keeps = URL nueva (vacío conserva)
links-tui-stored-url-stays-private-change-destination-to = La URL almacenada no se expone.
    Cambiar destino permite conservar ambos.
links-tui-apply-revision = [ Aplicar revisión ]
links-tui-remove-batch-only = Retirar sólo lote
links-tui-save-selected = Guardar seleccionadas
links-tui-start-selected = Iniciar seleccionadas
links-tui-jobs-and-files-are-preserved = Los trabajos y archivos se conservan.
links-tui-duplicates-are-literal-evidence-not-identity-go = Duplicados son evidencia literal, no identidad. Puedes volver y conservar ambos con destinos distintos. Los rechazos se informan por entrada; tamaño desconocido.
links-tui-size-unknown = Tamaño desconocido
links-tui-retired = Retirado
links-tui-error = Error
links-tui-reload = Recargar
links-tui-warning = Aviso
links-tui-ready = Lista
links-tui-retired-acceptance-original-capture = Aceptación retirada; captura original
links-tui-policy-prepared = Política preparada localmente; Ctrl+G revisa cola y alcance.
links-tui-pending-capture = Espera la confirmación pendiente de Enlaces; la captura se conserva.
links-tui-invalid-paste = Pegado inválido o mayor de 64 KiB; la captura se conserva. Divide la lista o quita controles.
links-tui-invalid-input = Entrada inválida o demasiado grande. Corrige el campo; el borrador se conserva.
links-tui-no-pending-config = No hay entradas pendientes que reconfigurar. Los trabajos aceptados conservan sus opciones.
links-tui-no-pending-options = No hay entradas pendientes; j abre las opciones de cada trabajo.
links-tui-recipe-preview = Ctrl+G: previsualiza y acepta la receta antes de crear el lote.
links-tui-incomplete-response = Respuesta de lote incompleta. Conserva el borrador y consulta la misma intención antes de repetir.
links-tui-batch-removed = Lote retirado; trabajos y archivos conservados.
links-tui-retry-notice = Para repetir, usa la misma acción; la clave y revisión se conservan.
links-tui-read-cancelled = Lectura cancelada; la captura se conserva.
links-tui-technical-error = No se pudo preparar el destino. Revisa la ruta; el borrador se conserva. Detalle técnico (puede estar abreviado): { $detail }
links-tui-imported-count = { $files ->
    [one] { $files } archivo cargado. Revisa antes de crear; no se inició ninguna descarga.
   *[other] { $files } archivos cargados. Revisa antes de crear; no se inició ninguna descarga.
    }
links-tui-submission-counts = aceptadas:{ $accepted }; iniciadas:{ $started }; rechazadas:{ $rejected }
links-tui-field-value = { $label }: { $value }
links-tui-policy-values = { $mode } / { $streams } / { $rate }
links-tui-global-stamp = Sello global r{ $revision }
links-tui-queue-stamp = Cola { $id } r{ $revision }
links-tui-identity = { $name }
    { $id }
    r{ $revision }
links-tui-queue-pending = { $name } r{ $revision } | { $pending } pendientes
links-tui-entry-identity = Lote { $id } r{ $revision } / entrada { $entry }
links-tui-job-id = Trabajo: { $id }
links-tui-retired-record = { $label }: { $id } r{ $revision }
links-tui-queue-policy-snapshot = Snapshot de cola r{ $revision }: { $policy }
links-tui-queue-creation = Cola al crear: { $name } r{ $revision }
links-tui-append-capture = [ Añadir a la captura ]
links-tui-replace-capture = [ Reemplazar captura ]
links-tui-back-without-reading = [ Volver sin leer ]
links-tui-jobs = Trabajos
links-tui-selection-count = { $selected }/{ $entries }
links-tui-confirmation = { $action }
    { $name }
    r{ $revision } | { $rows } seleccionadas
    { $warnings } avisos
    { $description }
links-tui-review-heading = { $name } | r{ $revision } | { $size }
links-tui-row-name = { $entry } { $name }
links-tui-submission-result = { $status }: { $problem }
links-tui-public-diagnostic-message = Mensaje público del diagnóstico:
links-tui-public-diagnostic-action = Acción pública del diagnóstico:
links-tui-public-diagnostic-abbreviated = El diagnóstico público ya está abreviado; se conserva el registro privado.

links-package-title = Paquetes
links-package-none = Sin paquete
links-package-legacy = Paquete no registrado al aceptar
links-package-create = Crear paquete
links-package-rename = Renombrar paquete
links-package-assign = Asignar filas
links-package-remove = Eliminar paquete vacío
links-package-unconfirmed = No se confirmó la edición. Inspecciona el lote y sus paquetes antes de decidir qué hacer. No se reenviará.
links-package-scope = { $action } · Lote { $batch }, revisión { $revision } · Filas: { $rows }
links-package-label = { $name } (ID { $id })
links-package-row-accepted = Fila { $row } · Aceptada: { $label }
links-package-row-pending = Fila { $row } · Pendiente: { $label }
links-package-heading = Paquetes del lote { $batch } · Revisión { $revision }
links-package-no-origin = Trabajo { $id }: no hay procedencia de lote registrada.
links-package-origin = Trabajo { $id } · Aceptado desde el lote { $batch }, fila { $row } · { $label }
links-package-invalid-name = [{ $code }] Escribe un nombre de 1 a 128 bytes UTF-8, sin caracteres de control ni espacios en los extremos.
links-package-capacity = [{ $code }] El lote ya tiene 16 paquetes. Elimina un paquete sin uso antes de crear otro.
links-package-not-found = [{ $code }] El paquete no existe en este lote. Consulta los ID actuales.
links-package-invalid-rows = [{ $code }] Indica de 1 a 128 ID de filas pendientes y distintas de este lote.
links-package-entry-accepted = [{ $code }] Una fila aceptada conserva su paquete original. Exclúyela de esta edición.
links-package-not-empty = [{ $code }] Reasigna o desasigna las filas pendientes de este paquete antes de eliminarlo.
links-package-group = { $label } · Seleccionadas: { $selected } · Pendientes: { $pending } · Aceptadas: { $accepted }
links-package-space = { $unknown ->
    [0] Pendientes seleccionadas · Total en bytes: { $bytes } · Tamaños desconocidos: 0.
   *[other] Pendientes seleccionadas · Subtotal conocido en bytes: { $bytes } · Tamaños desconocidos: { $unknown } · Total desconocido.
    }
links-package-all-selected = Seleccionadas en todos los paquetes: { $count }. Agrupar no cambia el orden de aceptación.
links-package-tui-open = P Paquetes
links-package-tui-keys = Izq/Der Grupo · Arriba/Abajo Fila · Espacio Marcar · N Crear · R Renombrar · A Asignar · D Eliminar · F5 Actualizar · Esc Volver
links-package-tui-name-keys = Enter Revisar · Esc Volver
links-package-tui-confirm-keys = Y Aplicar · RePág/AvPág Desplazar · Esc Volver. Tras un conflicto o una edición sin confirmar: F5 actualiza; Enter revisa la nueva revisión.
links-package-tui-origin = F8 Procedencia
links-package-tui-origin-keys = F5 Actualizar · Arriba/Abajo Desplazar · Esc Volver
links-package-cli-help = Consulta o edita los paquetes de un lote; los cambios requieren su revisión observada.
links-package-cli-list = Consulta los paquetes y las filas en la revisión indicada del lote.
links-package-cli-origin = Consulta la procedencia de lote registrada para un trabajo.
links-package-cli-name = Nombre del paquete: de 1 a 128 bytes UTF-8, sin espacios en los extremos.
links-package-cli-rows = ID explícitos de filas pendientes, separados por comas o espacios.
links-package-cli-revision = Usa la revisión observada del lote. Si hay conflicto, revisa el lote.
links-package-cli-none = Quita la asignación de paquete solo a las filas indicadas.
links-package-cli-package = ID positivo de un paquete de este lote.
links-package-cli-reread = Las lecturas de paquetes y del lote ya no describen la misma revisión. Vuelve a inspeccionar el lote.
links-package-refresh = Actualizar paquetes
links-package-back = Volver
links-package-confirm = Confirmar edición
links-package-name = Nombre del paquete
links-package-mark-row = Marcar o desmarcar fila
links-package-inspect-origin = Consultar procedencia del lote
links-package-pending = Esperando confirmación…
links-package-review = Revisar edición de paquete
links-package-detail-stale = El lote cambió. Actualiza sus paquetes y revisa tu borrador antes de aplicar.
links-package-marks = Filas marcadas: { $rows }
links-package-prev = Grupo anterior
links-package-next = Grupo siguiente
links-gui-drop-occupied = Termina o cierra el editor o la operación pendiente y vuelve a soltar los enlaces. Se conservaron tu posición y la captura.
links-gui-drop-line = El enlace { $line } no es una URL HTTP(S) válida sin credenciales o supera 8192 bytes. No se añadió ninguno.
links-gui-drop-invalid = Suelta uno o más enlaces HTTP(S) sin credenciales. No se añadió ninguno.
links-gui-drop-read-failed = Liquid no pudo leer los datos que soltaste. Tu borrador no cambió. Vuelve a soltar los enlaces o cópialos y pégalos en Enlaces.
links-gui-drop-limit = La captura superaría 128 enlaces o 64 KiB. Acorta la lista y vuelve a soltarla. No se añadió ningún enlace.
links-gui-drop-controls = La captura actual contiene caracteres de control. Edítala antes de soltar los enlaces. No se añadió ninguno.
links-gui-drop-prepared = Los enlaces se añadieron al final de la captura. Revisa la lista antes de guardar el lote.
links-gui-drop-dismiss = Cerrar aviso

clipboard-title = Portapapeles
clipboard-watch = Vigilar enlaces copiados (F9)
clipboard-suspend = Portapapeles activo · Pausar (F9)
clipboard-https = Sólo HTTPS
clipboard-review = Añadir enlace copiado al borrador
clipboard-added = Enlace copiado añadido al borrador. Revisa antes de guardar.
clipboard-unavailable = La vigilancia no está disponible en esta sesión. Pega los enlaces en el borrador.
clipboard-starting = Conectando al portapapeles…
clipboard-finish-editor = Termina la edición u operación actual y añade el enlace copiado al borrador.
clipboard-tui-paste = F8 Pegar
clipboard-tui-append = F8 Añadir
clipboard-tui-appended = Texto añadido. Revisa antes de guardar.
clipboard-tui-ssh = Portapapeles desactivado en SSH.
clipboard-tui-reading = Leyendo el portapapeles…
clipboard-tui-paste-failed = Error al pegar. Revisa el texto copiado.
clipboard-tui-start = F9 Vigilar enlaces copiados
clipboard-tui-unavailable = Pega los enlaces · F9 Reintentar
clipboard-tui-starting = Conectando al portapapeles · F9 Pausar
clipboard-tui-active = Portapapeles activo · F9 Pausar
clipboard-tui-https = HTTPS sin ? ni # · Ctrl+T Filtro
clipboard-tui-http = HTTP/HTTPS sin ? ni # · Ctrl+T Filtro
clipboard-tui-review = Ctrl+Y Añadir enlace al borrador
clipboard-rule = Enlaces HTTP(S) sin credenciales, consulta ni fragmento.
clipboard-stopping = Deteniendo la vigilancia…
clipboard-failed = No se puede vigilar el portapapeles. Comprueba los permisos de esta sesión, reintenta o pega los enlaces.
clipboard-tui-failed = Error de lectura · F9 Reintentar o pegar
clipboard-tui-permission = Revisa permisos o pega · F9 Reintentar
clipboard-permission = Permite a Liquid leer el portapapeles desde los ajustes del sistema o pega los enlaces manualmente.

links-metalink-invalid = Metalink 4 requiere un nombre de archivo simple, su SHA-256 completo y entre una y cinco URL HTTP(S) por archivo. ({ $code })

links-metalink-separate = Importa cada documento XML por separado en una captura vacía.

links-metalink-reference = Metalink SHA-256 { $hash } · URL alternativas: { $count }

links-xml-invalid = Usa un documento UTF-8 de Metalink 4 sin DTD y con un máximo de 64 KiB y 4.096 nodos XML. ({ $code })
