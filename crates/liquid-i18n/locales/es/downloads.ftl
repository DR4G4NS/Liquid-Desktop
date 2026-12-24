downloads-link-archive-file = Pega el enlace directo del archivo. Para elegir uno, abre Enlaces, entra en Proveedores y cuentas y resuelve la colección.
downloads-link-gofile = En GoFile, copia el enlace de descarga directa del archivo y pégalo aquí.
downloads-link-onefichier = Completa la espera o la verificación en 1fichier y pega el enlace de descarga.
downloads-gui-other = Más
downloads-link-invalid = Pega el enlace completo del archivo.
downloads-link-single = Usa el enlace de un solo archivo público sin contraseña.
downloads-link-mega-key = Copia el enlace completo de MEGA, incluida la clave después de #.
downloads-link-private = Abre el enlace en tu navegador y comprueba que permita la descarga sin iniciar sesión.
downloads-link-quota = El sitio ha limitado las descargas. Vuelve a intentarlo más tarde.
downloads-link-temporary = MEGA no está disponible ahora. Inténtalo más tarde.
downloads-link-integrity = El archivo no coincide con el enlace de MEGA. Comprueba el enlace y vuelve a descargarlo.
## Navegación y valores comunes de Descargas. Los enums del protocolo no cambian.
downloads-section-downloads = Descargas
downloads-section-links = Enlaces
downloads-section-queues = Colas
downloads-section-automations = Automatizaciones
downloads-section-settings = Ajustes
downloads-section-library = Biblioteca
downloads-state-held = Guardado en cola
downloads-state-queued = En cola
downloads-state-transferring = Descargando
downloads-state-pausing = Pausando
downloads-state-paused = Pausado
downloads-state-cancelling = Cancelando
downloads-state-finalizing = Finalizando
downloads-state-completed = Completado
downloads-state-cancelled = Cancelado
downloads-state-failed = Error
downloads-state-interrupted = Interrumpido
downloads-control-start = Iniciar
downloads-control-pause = Pausar
downloads-control-resume = Reanudar
downloads-control-retry = Reiniciar
downloads-control-cancel = Cancelar
downloads-control-renew-source = Renovar enlace
downloads-control-replace-source = Reemplazar enlace
downloads-control-set-policy = Aplicar política
downloads-control-set-mirrors = Aplicar fuentes
downloads-control-set-job-queue = Asignar cola
downloads-control-apply-job-options = Aplicar opciones
downloads-phase-awaiting-ack = Esperando confirmación
downloads-phase-awaiting-barrier = Guardando el progreso…
downloads-phase-indeterminate = Resultado sin confirmar; consulta el estado
downloads-phase-settled = Estado confirmado
downloads-phase-rejected = Solicitud rechazada
downloads-phase-reconciled = Estado consultado; no prueba la aceptación original
downloads-mode-auto = Automático
downloads-mode-sequential = Secuencial
downloads-mode-manual = Manual
downloads-verification-not-requested = Sin referencia externa de verificación
downloads-verification-pending = Comparación SHA-256 pendiente
downloads-verification-matched = Coincide con la referencia suministrada
downloads-verification-mismatch = No coincide con la referencia suministrada
downloads-reason-abbreviated = Detalle de métrica abreviado; el registro privado se conserva
downloads-reason-sequential = Un flujo; inicio o transferencia secuencial
downloads-reason-measuring = Midiendo antes de aumentar los flujos
downloads-reason-exploring = Probando más flujos; se conservarán sólo si aportan ganancia
downloads-reason-gain-confirmed = Más flujos aportaron ganancia en dos ventanas
downloads-reason-no-gain = Reducido: más flujos no aportaron ganancia
downloads-reason-errors = Reducido por errores de transferencia
downloads-reason-disk = Esperando a que se guarden los datos.
downloads-reason-writer-observed = Comprobando la velocidad del disco.
downloads-reason-rate = Esperando cuota o restricción del servidor
downloads-reason-resource = Limitado por los presupuestos compartidos
downloads-reason-remaining = Quedan pocos bytes para justificar más flujos
downloads-reason-manual = Techo configurado; sujeto a los límites compartidos
downloads-reason-cooling = Esperando antes de volver a explorar
downloads-reason-unknown = Sin medición suficiente
downloads-resume-held = Guardado en cola: espera Iniciar; aún no contacta el servidor ni crea el archivo.
downloads-resume-candidate = Reanudación candidata: el motor comprobará el archivo y la versión del servidor antes de reutilizar bytes.
downloads-resume-unavailable = Sin checkpoint candidato para reanudar; reiniciar desde cero requiere una acción explícita.
downloads-error-technical = Detalle técnico, posiblemente abreviado: { $detail }. Consulta el estado antes de volver a actuar.

downloads-cli-field = { $label }: { $value }
downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }
downloads-cli-unknown = desconocido
downloads-cli-unlimited = Sin límite
downloads-cli-queue-priority = Cola y prioridad
downloads-cli-applied-policy = Política aplicada
downloads-cli-applied-directory = Carpeta aplicada
downloads-cli-destination = Destino
downloads-cli-origin = Origen
downloads-cli-durable-bytes = Bytes durables
downloads-cli-generation = Generación
downloads-cli-policy = Modo: { $mode }; Techo de flujos: { $streams }; Límite del trabajo: { $rate }
downloads-cli-metrics = Velocidad útil: { $rate }; Flujos activos: { $streams }; ETA: { $eta }
downloads-cli-engine-decision = Decisión del motor
downloads-cli-mirrors = Fuentes alternativas (reinicio desde cero; referencia SHA-256 conservada)
downloads-cli-verification = Verificación
downloads-cli-reference = SHA-256 de referencia suministrada
downloads-cli-calculated = SHA-256 calculado
downloads-cli-fingerprint-only = Huella local, sin comparación con una referencia.
downloads-cli-no-authenticity = La coincidencia compara la referencia suministrada; no acredita autenticidad.
downloads-error-conflict = El trabajo cambió desde la lectura anterior. Actualiza su detalle y revisa la acción antes de enviar una nueva solicitud. Código: { $code }.
downloads-error-state = La acción no está permitida en el estado actual. Actualiza el detalle; conserva la intención hasta conocer su resultado. Código: { $code }.
downloads-error-not-found = El registro ya no está disponible. Actualiza el catálogo; este resultado no crea ni reinicia una descarga. Código: { $code }.
downloads-error-resume = No se puede confirmar una reanudación segura ahora. Consulta el estado y la cobertura durable antes de decidir si reiniciar explícitamente. Código: { $code }.
downloads-error-integrity = La verificación de integridad detectó una diferencia. Conserva el material y revisa el archivo y la referencia antes de reanudar o reiniciar. Código: { $code }.
downloads-error-resource-unavailable = El servidor no ha encontrado el archivo. Comprueba el enlace original y usa Cambiar enlace para introducir uno nuevo. Código: { $code }.
downloads-error-network = La transferencia no pudo continuar. Revisa conexión y estado confirmado antes de reintentar; el progreso visual no confirma bytes durables. Código: { $code }.
downloads-error-destination = El destino ya existe y no se sobrescribe. Elige otro destino o revisa el archivo existente antes de volver a actuar. Código: { $code }.
downloads-error-storage = No se pudo confirmar una operación de almacenamiento. Reinicia para reconciliar el estado y revisa disco y permisos antes de reanudar. Código: { $code }.

downloads-cli-schedule-review = Horario requiere revisión: nuevas admisiones bloqueadas. Usa schedule get o schedule disable; el control manual del perfil puede seguir abierto.
downloads-cli-control-view = Vista de control: residentes / registros: { $resident } / { $total }; Activos: { $active }
downloads-cli-resident-only = Esta lista sólo contiene trabajos residentes. Usa liquid jobs list para recorrer el catálogo completo.
downloads-cli-empty = No hay descargas. Usa liquid add o liquid tui.
downloads-cli-accepted = Operación aceptada.

downloads-cli-all = Todos
downloads-cli-catalog = Catálogo: { $shown } / { $total }; Estado: { $filter }; Cola: { $queue }
downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }
downloads-cli-search = Búsqueda literal
downloads-cli-older = Más antiguos
downloads-cli-newer = Más recientes
downloads-cli-help-add = Añadir una descarga HTTP/HTTPS al daemon del perfil.
downloads-cli-help-list = Consultar trabajos residentes y el resumen de control; jobs list recorre el catálogo.
downloads-cli-help-inspect = Consultar el detalle y estado confirmado de un trabajo por UUID.
downloads-cli-help-start = Iniciar explícitamente un trabajo guardado en cola.
downloads-cli-help-pause = Solicitar pausa y su barrera de escrituras; el recibo no confirma por sí solo Pausado.
downloads-cli-help-resume = Solicitar reanudación con revalidación del archivo y del servidor.
downloads-cli-help-retry = Reiniciar desde cero mediante una acción explícita.
downloads-cli-help-cancel = Cancelar el trabajo conservando el material según su estado.
downloads-cli-help-jobs = Consulta el catálogo por páginas o revisa una acción sobre revisiones concretas de descargas.
downloads-cli-help-jobs-list = Consultar hasta32 trabajos por página con filtro, búsqueda y cursores.

downloads-tui-waiting-for-daemon-confirmation = Esperando confirmación…

downloads-tui-waiting-for-the-write-barrier-no-final = Guardando la descarga antes de detenerla…

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = Pulsa F5 para revisar la descarga antes de repetir la acción.

downloads-tui-current-state-inspected-the-original-acceptance-is = Estado actualizado. No se pudo confirmar la acción anterior.

downloads-tui-add-download = Añadir

downloads-tui-details = Detalle

downloads-tui-recovering-inspection-is-available-wait-before-changing = Recuperando descargas. Espera para hacer cambios.

downloads-tui-waiting-for-confirmation = Esperando confirmación...

downloads-tui-pausing-saving-pending-writes = Guardando la descarga…

downloads-tui-s-start = s Iniciar

downloads-tui-p-pause = p Pausar

downloads-tui-r-resume = r Reanudar

downloads-tui-r-restart = R Reiniciar

downloads-tui-u-change-link = u Cambiar enlace

downloads-tui-o-o-policy = o/O Opciones

downloads-tui-v-queue = v Cola

downloads-tui-m-mirrors = m Fuentes

downloads-tui-c-cancel = c Cancelar

downloads-tui-the-profile-is-recovering-keep-the-draft = Espera a que se recuperen las descargas antes de hacer cambios.

downloads-tui-the-record-is-retired-keep-the-draft = El registro está retirado. Conserva el borrador y consulta su recibo en Biblioteca.

downloads-tui-record-continuity-was-lost-inspect-this-uuid = Pulsa F5 para actualizar la descarga antes de hacer cambios.

downloads-tui-inspect-the-pending-action-s-result-first = Consulta primero el resultado de la acción pendiente.

downloads-tui-pause-the-job-to-edit-it-mirrors = Pausa el trabajo para editarlo. Las fuentes alternativas requieren una referencia SHA-256 suministrada.

downloads-tui-cancellation-is-unavailable-in-this-state = Este estado no admite cancelación.

downloads-tui-pause-or-stop-the-job-before-changing = Pausa la descarga para cambiar el enlace.

downloads-tui-no-candidate-checkpoint-r-can-restart-from = Esta descarga no se puede reanudar. Pulsa R para reiniciar.

downloads-tui-action-unavailable-in-this-state-wait-for = Espera o revisa el detalle de la descarga.

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    Amplía a 40x14 o más.
    q: cerrar cliente

downloads-tui-filter-queues = Filtrar por cola

downloads-tui-apply-options = Aplicar opciones

downloads-tui-queue-and-options = Cola y opciones

downloads-tui-add-download-2 = Añadir descarga

downloads-tui-help = Ayuda

downloads-tui-connected = Conectado

downloads-tui-connecting = Conectando...

downloads-tui-cancel-this-download = ¿Cancelar esta descarga?

downloads-tui-the-transfer-will-stop-the-partial-file = Se detendrá la transferencia. El archivo parcial se conserva.

downloads-tui-c-confirm-cancellation-esc-back = c  Confirmar cancelación     Esc  Volver

downloads-tui-restart-from-zero = ¿Reiniciar desde cero?

downloads-tui-the-previous-partial-file-is-kept = Se conservará el archivo parcial.

downloads-tui-r-confirm-restart-esc-back = R Confirmar reinicio  Esc Volver

downloads-tui-downloads-will-continue-in-the-daemon = Las transferencias seguirán activas.

downloads-tui-q-enter-close-client-esc-back = q / Enter  Cerrar cliente     Esc  Volver

downloads-tui-f7-automations-weekly-schedule = F7          Automatizaciones: horario semanal

downloads-tui-f6-manual-profile-control-in-downloads = F6          Pausa manual del perfil en Descargas

downloads-tui-a-add-an-http-https-download = a           Añadir un enlace de descarga

downloads-tui-settings-keeps-the-current-form = ,           Ajustes; conserva el formulario

downloads-tui-literal-name-uuid-search-enter-applies = /           Buscar por nombre o identificador

downloads-tui-t-state-f-queue-newer-older-f5 = t Estado f Cola [ Recientes ] Antiguos F5 Primera página

downloads-tui-up-down-select-pageup-pagedown-scroll = Arriba/Abajo Seleccionar; RePág/AvPág desplazar

downloads-tui-enter-inspect-selection = Enter       Ver detalles

downloads-tui-c-cancel-selection-with-confirmation = c           Cancelar selección (con confirmación)

downloads-tui-s-start-a-job-saved-in-queue = s           Iniciar un trabajo guardado en cola

downloads-tui-p-pause-and-save-pending-writes = p           Pausar y guardar el avance

downloads-tui-r-resume-after-revalidation = r           Comprobar y reanudar

downloads-tui-r-restart-from-zero-confirm = R           Reiniciar desde cero (confirmar)

downloads-tui-u-change-link-and-restart-confirm = u           Cambiar enlace y reiniciar (confirmar)

downloads-tui-o-m-policy-mirrors = o / m       Opciones / fuentes alternativas

downloads-tui-g-shared-profile-limits = g           Límites compartidos del perfil

downloads-tui-tab-next-field-in-the-form = Tab         Campo siguiente en el formulario

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      Vaciar el campo en edición

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  Desconectar sin detener trabajos

downloads-tui-esc-enter-back = Esc / Enter Volver

downloads-tui-selected-uuid-outside-page-enter-inspects = Enter Ver la descarga de otra página

downloads-tui-f5-inspect-this-uuid = F5 Actualizar la descarga

downloads-tui-awaiting-acknowledgement-durable-barrier = Esperando confirmación…

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C Salir

downloads-tui-n-prepare-new-download-esc-keep-receipt = n Preparar nueva descarga
    Esc Conservar recibo y volver

downloads-tui-search-type-enter-apply-esc-finish-editing = Buscar: escribe  Enter: aplicar  Esc: terminar edición

downloads-tui-r-confirm-restart-esc-enter-back = R: confirmar reinicio  Esc/Enter: volver

downloads-tui-c-confirm-cancellation-esc-enter-back = c: confirmar cancelación  Esc/Enter: volver

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter: cerrar cliente  Esc: volver

downloads-tui-esc-enter-back-2 = Esc/Enter: volver

downloads-tui-f5-refresh-h-library-esc-back-q = F5 Actualizar h Biblioteca Retroceso/Esc Volver q

downloads-tui-f6-profile-a-add-l-links-b = F6 Perfil a Añadir l Enlaces b Colas
    h Biblioteca , Ajustes / Buscar g ? q

downloads-tui-schedule-review-disable-f7-blocked = Horario: revisar/desactivar F7 | bloqueo

downloads-tui-profile-status-pending-f6 = Control del perfil pendiente | F6

downloads-tui-profile-pausing-f6-barriers = Pausando descargas  F6

downloads-tui-profile-paused-f6-queue-waiting = Perfil pausado | F6 | cola en espera

downloads-tui-all = Todas

downloads-tui-unavailable = No disponible

downloads-tui-loading = Cargando

downloads-tui-error = Error

downloads-tui-changed-f5 = F5 Actualizar

downloads-tui-draft-search-enter-applies = Borrador de búsqueda: Enter aplica

downloads-tui-reading-the-daemon-catalog = Cargando descargas…

downloads-tui-f5-retries-no-resident-jobs-does-not = Pulsa F5 para actualizar.

downloads-tui-no-rows-in-this-scope = Sin resultados

downloads-tui-review-search-state-queue-or-press-f5 = Revisa la búsqueda y los filtros.

downloads-tui-your-next-download-starts-here = Todavía no hay descargas

downloads-tui-press-a-to-enter-a-url-and = Pega un enlace para elegir dónde guardar el archivo.

downloads-tui-the-same-queue-is-available-on-the = La misma cola está disponible en el escritorio.

downloads-tui-record-retired-f5-refreshes = Registro retirado; F5 actualiza

downloads-tui-wait-review-schedule = Espera: revisar horario

downloads-tui-wait-profile-pause = Espera: pausa global

downloads-tui-name = Nombre

downloads-tui-state-received = Estado / recibido

downloads-tui-state = Estado

downloads-tui-received-total = Recibido / total

downloads-tui-record-retired = Registro retirado

downloads-tui-it-contains-no-executable-job-or-file = No contiene un trabajo ejecutable ni la ubicación del archivo.

downloads-tui-h-library-f5-inspect-receipt-esc-back = h Biblioteca  F5 Consultar recibo  Retroceso/Esc Volver

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 Actualizar  Esc Volver

downloads-tui-unknown = desconocida

downloads-tui-saving-pending-writes-before-confirming-the-pause = Guardando el avance antes de pausar…

downloads-tui-calculated-sha-256 = SHA-256 calculado:

downloads-tui-supplied-reference-sha-256 = SHA-256 de referencia suministrada:

downloads-tui-a-match-does-not-establish-authenticity = La coincidencia no acredita autenticidad.

downloads-tui-local-fingerprint-without-reference-comparison = Huella local; sin comparación con referencia.

downloads-tui-public-diagnostic-abbreviated-private-record-retained = Diagnóstico público abreviado; registro privado conservado.

downloads-tui-esc-back = Retroceso/Esc: volver

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = Recuperando { $count }

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = Recibido: { $received } B; durable: { $durable } B

downloads-tui-filter-all = Todos

downloads-tui-page-newer = Nuevos

downloads-tui-page-older = Antiguos

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t Estado f Cola [ { $newer } ] { $older } F5

downloads-tui-size-unknown = desconocido

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = Personalizado

downloads-tui-origin-global = Heredado global

downloads-tui-origin-global-revision = Global r{ $revision }

downloads-tui-origin-profile = Perfil { $id } r{ $revision }

downloads-tui-origin-batch = Lote { $id } r{ $revision }

downloads-tui-origin-queue = Heredado de cola { $id } r{ $revision }

downloads-tui-origin-mixed = Fuentes por campo

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = Consultando registro…

downloads-tui-record-unavailable = Registro no disponible en esta vista.

downloads-tui-loading-record-revision = Actualizando la descarga…

downloads-tui-record-observation = Última actualización


downloads-tui-metrics = { $rate } | { $streams ->
        [one] { $streams } flujo
       *[other] { $streams } flujos
    } | ETA { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = Destino: { $value }

downloads-tui-detail-source = Origen: { $value }

downloads-tui-detail-received = Recibido: { $value }

downloads-tui-detail-durable = Guardado en disco: { $bytes }

downloads-tui-detail-generation = Generación: { $generation }

downloads-tui-priority-low = Baja

downloads-tui-priority-normal = Normal

downloads-tui-priority-high = Alta

downloads-tui-detail-queue = Cola y prioridad: { $id } / { $priority }

downloads-tui-detail-policy-origin = Política aplicada: { $origin }

downloads-tui-detail-directory-origin = Carpeta aplicada: { $origin }

downloads-tui-origin-mode = Modo: { $origin }

downloads-tui-origin-streams = Flujos: { $origin }

downloads-tui-origin-rate = Límite: { $origin }

downloads-tui-detail-verification = Verificación: { $value }

downloads-tui-public-technical-message = Mensaje: { $value }

downloads-tui-public-technical-action = Siguiente paso: { $value }

downloads-tui-detail-transfer-policy = Modo: { $mode } · Máximo de { $ceiling } conexiones

downloads-tui-rate-unlimited = sin límite individual


downloads-tui-detail-rate-cap = Velocidad máxima: { $rate }

downloads-tui-detail-mirrors = Fuentes alternativas (reinicio 0, requieren SHA-256): { $value }

downloads-gui-all-queues = Todas las colas

downloads-gui-alternatives = Alternativas…

downloads-gui-applied-policy = Ajustes de descarga

downloads-gui-back = Volver

downloads-gui-cancel-confirm = Confirmar cancelación

downloads-gui-cancel-confirm-label = Confirmar cancelación de descarga

downloads-gui-cancel-download = Cancelar descarga

downloads-gui-catalog-draft = Pulsa Enter para buscar.

downloads-gui-catalog-pending = Actualizando descargas…

downloads-gui-catalog-stale = Hay cambios. Actualiza la lista para verlos.

downloads-gui-change-link = Cambiar enlace…

downloads-gui-concurrency-label = Decisión de concurrencia

downloads-gui-connected = Conectado

downloads-gui-connected-stale = Conectado · estado desactualizado

downloads-gui-connecting = Conectando…

downloads-gui-control-barrier = Esperando la barrera de escritura; el estado final aún no está confirmado

downloads-gui-control-indeterminate = Resultado indeterminado. Consulta el estado antes de repetir

downloads-gui-control-reconciled = Estado actual consultado; la solicitud original sigue sin confirmar

downloads-gui-destination = Destino

downloads-gui-destination-origin = Origen del destino

downloads-gui-detail-elsewhere = La descarga seleccionada está en otra página.

downloads-gui-diagnostic-abbreviated = Diagnóstico público abreviado; el registro privado se conserva.

downloads-gui-durable-label = Guardado en disco

downloads-gui-empty-help = Prueba con otro nombre o cambia los filtros.

downloads-gui-empty-title = Sin descargas en estos resultados

downloads-gui-eta-label = Tiempo restante

downloads-gui-eta-unavailable = Sin estimación fiable

downloads-gui-expected-sha256 = Referencia SHA-256 proporcionada

downloads-gui-field-options = Opciones efectivas por campo…

downloads-gui-filter-by-queue = Filtrar descargas por cola

downloads-gui-filter-by-state = Filtrar descargas por estado

downloads-gui-inspect-by-id = Detalles del archivo

downloads-gui-inspected-id = UUID consultado

downloads-gui-inspection-not-observed = Actualiza para ver los detalles de esta descarga.

downloads-gui-inspection-unconfirmed = No se confirmó el detalle

downloads-gui-list-keyboard = Las flechas recorren las filas. Espacio marca o desmarca una descarga. También puedes usar el botón Marcar de cada fila y elegir una acción para revisarla. Enter abre el resumen. S inicia un trabajo guardado, P pausa, R reanuda y Mayús+R abre el reinicio.

downloads-gui-loading-help = Cargando el historial…

downloads-gui-loading-title = Cargando descargas

downloads-gui-local-sha256 = Huella local SHA-256

downloads-gui-lookup-label = Consulta del registro

downloads-gui-lookup-pending = Actualizando…

downloads-gui-mirrors-empty = Sin alternativas configuradas

downloads-gui-mirrors-label = Orígenes alternativos

downloads-gui-newer = Más recientes

downloads-gui-older = Más antiguas

downloads-gui-operation-busy = Espera a que termine la operación.

downloads-gui-options = Opciones…

downloads-gui-origin = Origen

downloads-gui-overview = Resumen

downloads-gui-overview-accessible = Resumen de descarga

downloads-gui-pausing = Pausando…

downloads-gui-payload-cap-label = Límite de velocidad

downloads-gui-payload-unlimited = Sin límite por trabajo

downloads-gui-queue-options = Cola y prioridad…

downloads-gui-queue-priority-label = Cola / prioridad

downloads-gui-queue-unavailable = Cola no disponible

downloads-gui-received = Recibido

downloads-gui-recovery-cancelled = Si reinicias, se guardará la parte descargada por separado.

downloads-gui-recovery-held = No se descargará hasta que elijas Iniciar.

downloads-gui-recovery-mismatch = El SHA-256 no coincide. El archivo temporal se conserva y no se ha publicado. Revisa la referencia.

downloads-gui-recovery-pausing = Guardando cambios en disco antes de pausar.

downloads-gui-recovery-resumable = Puedes continuar desde donde te quedaste si el archivo sigue disponible.

downloads-gui-recovery-unavailable = Puedes volver a empezar. Se conservará la parte descargada.

downloads-gui-refresh = Actualizar

downloads-gui-refresh-first = Actualizar descargas

downloads-gui-resources = Recursos

downloads-gui-resources-accessible = Límites y uso lógico de almacenamiento del perfil

downloads-gui-restart = Reiniciar…

downloads-gui-restart-confirm = Confirmar reinicio

downloads-gui-restart-confirm-label = Confirmar reinicio desde cero

downloads-gui-retired-label = Registro retirado

downloads-gui-retired-record = Registro retirado

downloads-gui-retry-stale = El trabajo cambió o se perdió la conexión. Revisa su estado antes de reiniciar.

downloads-gui-search = Buscar

downloads-gui-search-accessible = Buscar descargas. Pulsa Enter para buscar.

downloads-gui-sections = Secciones

downloads-gui-settings-shortcut = Ajustes, Ctrl+coma

downloads-gui-status = Estado
downloads-gui-record-inspected = Registro consultado · revisión { $revision }

downloads-gui-streams-label = Flujos activos / techo

downloads-gui-switch-language = Cambiar idioma

downloads-gui-throughput-label = Velocidad

downloads-gui-transfer-mode = Modo de transferencia

downloads-gui-unread-help = Revisa la conexión con el servicio local y actualiza la lista.

downloads-gui-unread-title = No se pudieron cargar las descargas

downloads-gui-verification-label = Comparación

downloads-gui-your-downloads = Tus descargas

downloads-gui-inspect-current = Consultar estado actual

downloads-gui-job-operation = Operación del trabajo

downloads-gui-keyboard-help = Ctrl+N añadir · Ctrl+F buscar · ↑↓ seleccionar · Enter detalle · Ctrl+RePág/AvPág recientes/antiguas · Ctrl+R primera página · S iniciar · P pausar · R reanudar. Cerrar mantiene las descargas.

downloads-gui-pending-configuration = Esperando la confirmación de la configuración. Los campos editados se conservan.

downloads-gui-pending-links = Esperando la confirmación del lote de Enlaces. Sus entradas y esta descarga se conservan.

downloads-gui-pending-resources = Esperando la confirmación de Recursos. Los campos editados se conservan.

downloads-gui-reconnect = Reconectar

downloads-gui-reconnected-catalog = Conexión renovada. Actualiza el catálogo; se conservan la página y la búsqueda.

downloads-gui-reconnected-detail = Se recuperó la conexión. Actualiza esta descarga.

downloads-gui-actions-aria = Acciones: { $name }

downloads-gui-cancel-description = Cancelar: { $name }. Se detendrá esta descarga. El archivo parcial y los archivos terminados se conservan.

downloads-gui-close = Cerrar

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · Registro retirado r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = Todas

downloads-gui-filter-state = { $state }

downloads-gui-inspection-error = { $detail } Actualiza este registro para reintentar sin iniciar una descarga.

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = Lote { $id } r{ $revision }

downloads-gui-origin-custom = Personalizado

downloads-gui-origin-global = Heredado global

downloads-gui-origin-global-revision = Global r{ $revision }

downloads-gui-origin-mixed = Fuentes por campo

downloads-gui-origin-profile = Perfil { $id } r{ $revision }

downloads-gui-origin-queue = Heredado de cola { $id } r{ $revision }

downloads-gui-payload-cap = { $rate } bytes/s

downloads-gui-policy-origins = Modo: { $mode } · Flujos: { $streams } · Tasa: { $rate }

downloads-gui-priority-high = Alta

downloads-gui-priority-low = Baja

downloads-gui-priority-normal = Normal

downloads-gui-problem-technical = Extracto técnico del diagnóstico original, sin traducir: { $message } · Acción original: { $action }

downloads-gui-profile-summary = { $profile }  ·  { $active } en curso

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received }

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = Recuperando trabajos pendientes: { $pending }. Espera la recuperación antes de modificar una descarga.

downloads-gui-retired-detail = Registro retirado · { $id } · r{ $previous } → r{ $revision } · recibo { $sequence }. El recibo se mostrará en Biblioteca cuando termine su acción pendiente; no hay un trabajo ejecutable.

downloads-gui-retry-description = { $name } empezará de cero. Conservaremos el archivo parcial por separado. Se recibieron { $received } y se guardaron { $durable } en disco.

downloads-gui-row-retired = Registro retirado { $id }. Consulta su recibo o actualiza el catálogo.

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = Resultados: { $filter }

downloads-gui-scope-queue = Resultados: { $filter } · Cola { $queue }

downloads-gui-scope-queue-search = Resultados: { $filter } · Cola { $queue } · Búsqueda: { $search }

downloads-gui-scope-search = Resultados: { $filter } · Búsqueda: { $search }

downloads-gui-search-placeholder = Buscar por nombre

downloads-gui-shown = Mostradas: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }


downloads-units-size = { $amount } { $unit }
downloads-units-rate = { $amount } { $unit }/s
downloads-units-seconds = { $seconds } s
downloads-units-minutes = { $minutes } min { $seconds } s
downloads-units-hours = { $hours } h { $minutes } min { $seconds } s

downloads-gui-keyboard-settings = Tab recorre Transferencia, Perfiles, Recursos e Integración del navegador · Ctrl+coma abre Ajustes.
downloads-gui-keyboard-library = Ctrl+F busca · ↑↓ seleccionan · Enter inspecciona · Esc vuelve. Abrir y localizar son acciones explícitas; retirar el registro conserva los archivos.
downloads-gui-keyboard-schedule = Tab recorre días, horas, zona y acciones · Ctrl+Enter guarda desactivado · Ctrl+Shift+P consulta la vista previa · F5 actualiza estado y revisión conservando campos · Esc vuelve y conserva el borrador. Desactivar no reanuda.
downloads-gui-keyboard-queues = Ctrl+Mayús+Q Colas · Tab siguiente · Esc volver. La prioridad decide qué descarga empieza antes. Las descargas siguen al cerrar la ventana.
downloads-gui-keyboard-links = Ctrl+Shift+N Enlaces · Ctrl+O importar archivos · Ctrl+Enter revisar · ↑↓ fila · Espacio incluir · Enter editar · Esc volver. Importar o pegar no inicia descargas.
downloads-gui-compact-exact = { $compact } ({ $exact })
downloads-cli-wait-detached = Cliente desconectado; el trabajo sigue en el daemon.
downloads-cli-wait-timeout = Terminó el plazo de espera; el trabajo sigue en el daemon.

# Static shell completions.
completion-cli-about = Escribe el script de completado en stdout. Generarlo no lo instala ni inicia el daemon.
completion-cli-shell = Shell que cargará el script.
completion-cli-script-only = El completado produce un script de shell. Omite --json para generarlo.
completion-cli-write-failed = No se pudo escribir el script de completado
completion-cli-no-directory-match = Sin directorios coincidentes

downloads-help-root = Liquid — descargas gestionadas por un daemon local

downloads-help-exits = Salir de la TUI o interrumpir --wait desconecta el cliente sin cancelar el trabajo. Salidas: 0 éxito, 1 fallo, 2 argumentos, 3 intervención, 4 daemon/protocolo, 5 timeout.

downloads-help-url = URL de origen HTTP/HTTPS.

downloads-help-output = Ruta del archivo de destino; no se sobrescribe.

downloads-help-queue = UUID de la cola. Los campos omitidos heredan sus valores.

downloads-help-queue-revision = Revisión de la cola en la primera aceptación; si se omite se consulta para reconciliar reintentos.

downloads-help-filename = Nombre de archivo dentro de la carpeta heredada; no una ruta.

downloads-help-sha = Referencia SHA-256: 64 dígitos hexadecimales. Exige coincidencia antes de publicar.

downloads-help-hold = Guardar sin iniciar la descarga. Para comenzar usa liquid start UUID.

downloads-help-wait = Esperar al resultado. Una pausa sale con código 3; Ctrl+C sólo desconecta.

downloads-help-timeout = Segundos para --wait: de 1 a 31536000. Al vencer, la descarga sigue.

downloads-help-inherit-mode = Heredar el modo de transferencia.

downloads-help-inherit-streams = Heredar el techo de flujos.

downloads-help-inherit-rate = Heredar el límite de tasa; --rate 0 quita el límite propio.

downloads-help-filter-scope = Filtra la lista; no cambia ningún trabajo.

downloads-help-filter-missing = No disponible: { $id }

downloads-error-rate-scope-capacity = Los límites de tasa están en uso o aún recuperan crédito. Espera y revisa el trabajo antes de reintentar. Código: { $code }.

downloads-error-rate-scope-in-use = Otra transferencia de este trabajo aún ocupa su límite de tasa. Espera a que termine y actualiza su estado. Código: { $code }.

downloads-reason-queue-wait = Un flujo espera el límite de velocidad de la cola.
downloads-reason-budget-wait = Un flujo espera un presupuesto local de velocidad.
downloads-cli-signal-unavailable = No se pudo escuchar la señal de interrupción; el daemon sigue en marcha.

downloads-selection-mark = Marcar
downloads-selection-marked-row = Marcada · { $row }
downloads-selection-unmark = Desmarcar
downloads-selection-review = Revisar selección
downloads-selection-apply = Aplicar
downloads-selection-clear = Limpiar selección
downloads-selection-back = Volver sin enviar
downloads-selection-close = Cerrar
downloads-selection-notice = Solo se actúa sobre las revisiones indicadas. Cada descarga tiene su propio resultado. Una pausa aceptada aún puede estar esperando escrituras en disco.
downloads-selection-waiting = Esperando el recibo del daemon.
downloads-selection-unconfirmed = Resultado sin confirmar. Inspecciona cada UUID marcado antes de decidir qué hacer. Descartar esta vista no cancela ni repite la orden.
downloads-selection-result-title = Resultados de la selección
downloads-selection-operation = { $action } · Solicitud { $request }
downloads-selection-scope = { $count ->
    [one] 1 descarga marcada
   *[other] { $count } descargas marcadas
    }
downloads-selection-target = { $id } · revisión { $revision }
downloads-selection-accepted = { $target } · Aceptada: { $state }, revisión { $revision }
downloads-selection-invalid = [{ $code }] Selecciona entre 1 y 32 UUID distintos, cada uno con la revisión positiva observada.
downloads-selection-full = [{ $code }] Ya marcaste 32 descargas. Desmarca una antes de marcar otra.
downloads-selection-duplicate = [{ $code }] Un UUID aparece dos veces. Incluye cada UUID una sola vez.
downloads-selection-uncertain-error = [{ $code }] Resultado sin confirmar. Inspecciona este UUID antes de decidir otra acción.
downloads-selection-not-attempted = [{ $code }] No se actuó sobre esta descarga porque un resultado anterior quedó sin confirmar.
downloads-selection-tui-hint = Espacio Marcar   M Revisar
downloads-selection-tui-review-keys = Izq/Der Acción   Arriba/Abajo Desplazar   Enter Revisar   X Limpiar   Esc Volver
downloads-selection-tui-confirm-keys = Y Aplicar   Esc Volver
downloads-selection-tui-read-keys = Arriba/Abajo Desplazar   X Limpiar   Esc Volver
downloads-selection-tui-pending-keys = Arriba/Abajo Desplazar   Esc Volver
downloads-selection-tui-offline = Actualiza la conexión y espera a que termine la recuperación del perfil antes de enviar.
downloads-selection-tui-empty = No hay descargas marcadas. Vuelve y pulsa Espacio en cada fila que quieras marcar.
downloads-selection-cli-help = Revisa una acción sobre revisiones concretas; solo se envía con --apply.
downloads-selection-cli-targets = Entre 1 y 32 entradas UUID@REV distintas en el orden de ejecución.
downloads-selection-cli-apply = Envía una vez las revisiones indicadas. Cada fila puede fallar.
downloads-selection-cli-preview = Revisión local. Para enviar, repite estos argumentos exactos con --apply.

downloads-gui-start-title = Arrastra un enlace aquí

downloads-gui-start-caption = También puedes pegar varios enlaces para revisarlos.

downloads-gui-paste = Pegar enlace

downloads-gui-keys = Atajos

downloads-gui-active = Activas

downloads-gui-activity = Actividad

downloads-gui-files = Archivos

downloads-gui-origins = Fuentes

downloads-gui-job-options = Opciones

downloads-gui-all-actions = Buscar acciones

downloads-gui-clear-search = Quitar filtros

downloads-gui-global-speed = Velocidad total

downloads-gui-protocols = Otros protocolos

downloads-gui-close-notice = Cerrar esta ventana mantiene las transferencias en curso.
