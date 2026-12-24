## Liquid — presentación de horarios; ningún identificador del protocolo se traduce.
schedule-enabled = Activado
schedule-disabled = Desactivado
schedule-not-set = Sin configurar
schedule-yes = Sí
schedule-no = No
schedule-day-mon = Lunes
schedule-day-tue = Martes
schedule-day-wed = Miércoles
schedule-day-thu = Jueves
schedule-day-fri = Viernes
schedule-day-sat = Sábado
schedule-day-sun = Domingo
schedule-result-idle = Sin acción pendiente
schedule-result-saved = Guardado sin activar
schedule-result-disabled = Desactivado
schedule-result-removed = Retirado
schedule-result-paused = Pausa automática completada
schedule-result-continued = Continuación automática completada
schedule-result-skipped-manual = Pausa manual conservada
schedule-result-waiting-barrier = Esperando escrituras pendientes
schedule-result-deferred-quota = Continuación pendiente por cuota
schedule-result-manual-override = Control manual hasta el próximo cambio
schedule-result-clock-behind = Reloj anterior al último cambio confirmado
schedule-result-needs-review = Requiere revisión antes de admitir nuevas descargas
schedule-month-jan = enero
schedule-month-feb = febrero
schedule-month-mar = marzo
schedule-month-apr = abril
schedule-month-may = mayo
schedule-month-jun = junio
schedule-month-jul = julio
schedule-month-aug = agosto
schedule-month-sep = septiembre
schedule-month-oct = octubre
schedule-month-nov = noviembre
schedule-month-dec = diciembre
schedule-date = { $day } de { $month } de { $year }, { $clock }
schedule-date-utc = { $date } UTC
schedule-date-transition = { $local } ({ $offset }; UTC { $utc })
schedule-date-unavailable = Fecha no disponible
schedule-problem-conflict = El horario cambió en otro cliente. Actualiza el estado y adopta expresamente la revisión antes de volver a enviar. Código: { $code }.
schedule-problem-stale = La vista previa ya no es vigente. Actualízala y revisa el efecto antes de activar. Código: { $code }.
schedule-problem-indeterminate = No se pudo confirmar el resultado. Conserva el identificador de la solicitud y consulta el estado; evita repetir la operación a ciegas. Código: { $code }.
schedule-problem-owner-limit = La pausa supera el límite de trabajos que puede controlar. Reduce los trabajos activos y vuelve a revisar. Código: { $code }.
schedule-problem-not-configured = No hay un horario guardado. Guarda primero una franja desactivada y revisa su vista previa antes de activarla. Código: { $code }.
schedule-problem-quota = No hay crédito suficiente en la cuota de metadatos para esta operación. Revisa Recursos o retira registros que ya no necesites y actualiza el estado. Código: { $code }.
schedule-problem-origin = Ese identificador pertenece al control automático. Usa un identificador nuevo para una acción manual nueva. Código: { $code }.
schedule-problem-input = Los datos del horario no son válidos. Revisa días, horas distintas y zona IANA; conserva el borrador. Código: { $code }.
schedule-problem-calendar = No se pudo calcular una franja en el calendario admitido. Revisa fecha y zona y vuelve a obtener una vista previa. Código: { $code }.
schedule-problem-invalid-view = El estado recibido no es válido. Se conserva la última lectura válida; actualiza antes de actuar. Código: { $code }.
schedule-problem-zone = La zona IANA no está en los datos fijados del daemon. Comprueba el nombre exacto y solicita otra vista previa. Código: { $code }.
schedule-problem-technical = Error técnico sin traducción específica ({ $code }). Consulta el diagnóstico de la operación y actualiza el estado antes de repetirla.

schedule-gui-activation-requirements = Guarda el horario y revisa la vista previa antes de activarlo.

schedule-gui-back = Volver al horario

schedule-gui-disable = Desactivar horario

schedule-gui-disabled-description = Horario desactivado

schedule-gui-discard-tracking = Descartar seguimiento local

schedule-gui-draft-only = Sin guardar

schedule-gui-edge-close = Cerrar franja

schedule-gui-edge-open = Abrir franja

schedule-gui-editor-policy = Con el cambio de hora se omiten los intervalos que no existen. Si una hora se repite, se usa la primera.

schedule-gui-enable = Activar horario

schedule-gui-enabled-description = Horario activo

schedule-gui-end-label = Hasta

schedule-gui-field-days-error = Selecciona al menos un día de inicio.

schedule-gui-field-end-error = Fin: usa HH:MM distinto del inicio; una hora anterior termina al día siguiente.

schedule-gui-field-start-error = Inicio: usa HH:MM entre 00:00 y 23:59.

schedule-gui-field-zone-error = Escribe una zona horaria válida, como America/Mexico_City.

schedule-gui-last-known = Actualiza el horario para ver los últimos cambios.

schedule-gui-notice-confirmed = Cambio recibido. Comprueba el estado del horario.

schedule-gui-notice-discarded = Seguimiento local descartado; no se canceló ni repitió la operación del daemon.

schedule-gui-notice-refreshed = Horario actualizado. Conservamos tus cambios.

schedule-gui-operation-scope = El horario se guarda desactivado. Para que se ejecute, mantén el equipo encendido y el servicio en marcha.

schedule-gui-overnight = Termina al día siguiente del día seleccionado.

schedule-gui-owns-pause = Solo se reanudarán las descargas que pausó este horario.

schedule-gui-preview-action = Vista previa

schedule-gui-preview-closed-effect = Si activas ahora, cerrará nuevos inicios y solicitará pausar las transferencias si el perfil estaba abierto. Conserva pausas manuales y espera escrituras y publicaciones.

schedule-gui-preview-expired = Vista previa caducada o estado cambiado. Actualízala antes de activar.

schedule-gui-preview-open-effect = Si activas ahora, sólo podrá continuar una pausa adquirida por este horario. No continúa una pausa manual.

schedule-gui-preview-pending = Preparando la vista previa…

schedule-gui-preview-title = Vista previa del horario

schedule-gui-refresh-preview = Actualizar vista previa

schedule-gui-refresh-state = Actualizar horario · F5

schedule-gui-remove = Eliminar horario

schedule-gui-save = Guardar sin activar

schedule-gui-stale-revision = Otro cliente cambió el horario. Actualiza la revisión; se conservan los campos editados.

schedule-gui-start-days = Días

schedule-gui-start-label = Desde

schedule-gui-title = Horario semanal

schedule-gui-unknown-help = Consulta el recibo de la misma solicitud. Descartar seguimiento no cancela ni repite efectos del daemon.

schedule-gui-unobserved = Horario aún no consultado.

schedule-gui-waiting-response = Esperando confirmación…

schedule-gui-zone-label = Zona horaria

schedule-gui-field-aria = { $label }; ejemplo: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = Detalle técnico, posiblemente abreviado: { $details }

schedule-gui-manual-until = Control manual hasta { $until }

schedule-gui-last-transition = Última transición registrada: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC y offset explícitos · Calculado { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: seleccionado

schedule-gui-day-unselected = { $day }: sin seleccionar

schedule-gui-omitted =
    { $count ->
        [0] No se omitieron franjas por hora local inexistente en el horizonte.
        [one] Se omitió una franja por hora local inexistente en el horizonte.
       *[other] Se omitieron { $count } franjas por hora local inexistente en el horizonte.
    }

schedule-gui-phase-awaiting-ack = Esperando confirmación

schedule-gui-phase-awaiting-barrier = Guardando el progreso…

schedule-gui-phase-settled = Estado confirmado

schedule-gui-phase-rejected = Solicitud rechazada

schedule-gui-phase-indeterminate = Resultado sin confirmar; consulta el estado

schedule-gui-phase-reconciled = Estado consultado; no prueba la aceptación original

schedule-gui-error-preview-changed = El horario o el perfil cambió. Actualiza el estado y la vista previa; el borrador se conserva.

schedule-gui-error-read-timed-out = Terminó la espera de consulta. Actualiza explícitamente; el borrador se conserva.

schedule-tui-refreshed-conflict = Edición conservada. Compara las revisiones y elige Usar revisión actual antes de una nueva intención; vuelve a previsualizar.

schedule-tui-refreshed = Estado actualizado; edición conservada.

schedule-tui-read-expired = La lectura agotó su plazo. F5 consulta otra vez; el borrador y la intención pendiente se conservan.

schedule-tui-preview-unconfirmed = No se confirmó la vista previa. Conserva la edición y vuelve a solicitarla.

schedule-tui-preview-mismatch = La edición cambió o la respuesta no corresponde a esta consulta. Solicita otra vista previa.

schedule-tui-conflict-guidance = F5 conserva la edición. Compara y elige Usar revisión actual antes de guardar de nuevo.

schedule-tui-receipt-confirmed = Recibo confirmado. Guardar, desactivar o retirar nunca reanuda el perfil.

schedule-tui-preview-blocked = Actualiza y consulta la operación pendiente antes de pedir otra vista previa.

schedule-tui-complete-editor = Primero guarda una franja desactivada o completa el editor.

schedule-tui-profile-observation-required = Falta una lectura válida del control del perfil.

schedule-tui-requesting-preview = Solicitando vista previa al daemon; no se guarda ni activa.

schedule-tui-mutation-blocked = Actualiza o consulta el recibo pendiente. No se repetirá la intención.

schedule-tui-enable-stale = Activa sólo la franja guardada con vista previa nueva y revisión del perfil sin cambios. Vuelve a previsualizar.

schedule-tui-paste-invalid = Pega una sola línea dentro del límite del campo.

schedule-tui-discard-prefix = Intención local descartada:

schedule-tui-discard-effect = No se repitió ni canceló el efecto del daemon.

schedule-tui-rebased = Base actualizada; campos conservados. Revisa antes de guardar.

schedule-tui-field-limit = El campo alcanzó su límite; no se truncó.

schedule-tui-action-edit = Editar franja

schedule-tui-action-preview-saved = Vista previa guardada

schedule-tui-action-disable = Desactivar; no reanuda

schedule-tui-action-review-enable = Revisar activación

schedule-tui-action-remove = Retirar configuración

schedule-tui-action-refresh = Actualizar estado/recibo

schedule-tui-action-back = Volver

schedule-tui-action-create = Crear / continuar borrador

schedule-tui-action-enable = Activar franja actual

schedule-tui-action-preview-back = Volver conservando edición

schedule-tui-action-preview-refresh = Actualizar vista previa

schedule-tui-action-remove-confirm = Retirar; no reanuda perfil

schedule-tui-action-remove-keep = Conservar configuración

schedule-tui-action-discard-tracking = Descartar intención local

schedule-tui-request-preview = Solicita una vista previa.

schedule-tui-remove-explanation = Retirar el horario no abre el gate ni cambia trabajos o archivos.

schedule-tui-unavailable = Sin lectura del horario; F5 consulta.

schedule-tui-stale = Última lectura; actualiza antes de modificar.

schedule-tui-reading = Consultando estado/recibo...

schedule-tui-preview-computing = Calculando vista previa en el daemon...

schedule-tui-cannot-enable = No activable: guarda esta franja o actualiza la vista previa/CAS.

schedule-tui-help-days = Izq/Der Día Espacio Marcar Tab Campo
    Esc Conservar F5 Estado

schedule-tui-help-edit = Tab Campo/Acción Enter Elegir
    Esc Conservar F5 Estado Ctrl+U Vaciar

schedule-tui-help-actions = Tab Acción Enter Elegir Esc Volver
    F5 Estado RePág/AvPág Información

schedule-tui-editing = Edición

schedule-tui-current = actual

schedule-tui-policies = Guardar desactiva; no reanuda. Gap omitir / Fold primera / Misfire actual.

schedule-cli-overnight = Fin al día siguiente

schedule-cli-empty = Crea una franja semanal para este perfil.

schedule-cli-admission-blocked = Admisión bloqueada por horario. Revisa la franja o desactívala; el control manual puede estar abierto.

schedule-cli-preview-readonly = Vista previa; no activa ni guarda.

schedule-cli-preview-current-open = Ahora: permitiría continuar sólo su propia pausa.

schedule-cli-preview-current-close = Ahora: solicitaría pausa global con barreras.

schedule-cli-preview-policies = Gap: omitir franja | Fold: primera hora | Suspensión: conciliar estado actual

schedule-cli-unknown-guidance = Consulta schedule get antes de repetir. Reutiliza exactamente nonce, revisión y parámetros.

schedule-tui-day-mon = Lu

schedule-tui-day-tue = Ma

schedule-tui-day-wed = Mi

schedule-tui-day-thu = Ju

schedule-tui-day-fri = Vi

schedule-tui-day-sat = Sa

schedule-tui-day-sun = Do

schedule-tui-days-required = Selecciona al menos un día

schedule-tui-distinct-times = Inicio y fin deben ser distintos

schedule-tui-read-first = Consulta el horario con F5

schedule-tui-technical-error = Detalle técnico, posiblemente abreviado: { $detail }

schedule-tui-discarded = Intención local descartada: { $request }. No se repitió ni canceló el efecto del daemon.

schedule-tui-edit-revisions = Edición r{ $revision } | actual r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = Días

schedule-tui-field-start = Inicio

schedule-tui-field-end = Fin

schedule-tui-field-zone = Zona IANA

schedule-tui-field-preview = Vista previa

schedule-tui-field-save = Guardar desactivado

schedule-tui-field-use-revision = Usar revisión actual

schedule-tui-field-discard-edit = Descartar edición; cargar guardado

schedule-tui-field-back = Volver; conservar

schedule-tui-phase-awaiting-ack = Esperando recibo

schedule-tui-phase-awaiting-barrier = Esperando barreras

schedule-tui-phase-indeterminate = Resultado sin confirmar

schedule-tui-phase-settled = Confirmado

schedule-tui-phase-rejected = Rechazado

schedule-tui-phase-reconciled = Estado consultado

schedule-cli-state-header = Horario r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = Último resultado: { $result }

schedule-cli-state-override = Control manual hasta: { $time }

schedule-cli-state-transition = Última transición: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = Recibo: { $request } / { $digest }

schedule-cli-preview-computed = Calculada: { $time } | tzdb { $version }

schedule-cli-preview-open = Permitir | { $time }

schedule-cli-preview-close = Pausar | { $time }

schedule-cli-preview-omitted = Franjas omitidas: { $count }

schedule-cli-preview-stamp = Sello: { $stamp }

schedule-cli-error-days = Usa mon,tue,wed,thu,fri,sat,sun separados por comas

schedule-cli-error-repeat-day = Día repetido

schedule-cli-error-empty-days = Elige al menos un día

schedule-cli-error-stamp = El sello debe ser SHA256 hexadecimal en minúsculas

schedule-cli-transport-error = No se confirmó el daemon del horario. Detalle técnico: { $detail }

schedule-cli-unknown-detail = Resultado sin confirmar: { $detail }

schedule-cli-unknown-intent = Conserva la intención: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = Horario semanal del perfil, con vista previa y activación explícitas.

schedule-cli-help-policies = Guardar desactiva. Desactivar o retirar no continúa el perfil. Gap=SkipWindow; Fold=Earlier; Misfire=ReconcileLatest.

schedule-cli-help-get = Consultar configuración, intervención manual y último resultado; no ejecuta efectos.

schedule-cli-help-preview = Prever hasta cuatro transiciones; no guarda ni activa.

schedule-cli-help-save = Guardar siempre desactivado y conservar la pausa del perfil.

schedule-cli-help-enable = Activar con preview remoto y CAS del perfil; no inicia Held ni reintenta fallidos.

schedule-cli-help-disable = Desactivar futuros efectos; nunca continúa una pausa del perfil.

schedule-cli-help-remove = Retirar configuración; conserva trabajos, archivos y pausa actual.

schedule-cli-help-days = Días de inicio: mon,tue,wed,thu,fri,sat,sun; lunes es bit0.

schedule-cli-help-start = Inicio civil HH:MM en formato de24 horas.

schedule-cli-help-end = Fin HH:MM distinto; anterior al inicio termina al día siguiente.

schedule-cli-help-zone = Zona IANA exacta, por ejemplo America/Mexico_City; el daemon valida sus reglas.

schedule-cli-help-request = UUID de la intención; reutiliza revisión y parámetros originales al reconciliar.

schedule-cli-help-revision = Revisión de horario observada; si se omite se consulta una sola vez.

schedule-cli-help-profile-revision = Revisión del control del perfil ligada al sello original.

schedule-cli-help-preview-stamp = Sello exacto del preview. Sin estas opciones se consulta el estado y se pide un preview nuevo.

schedule-cli-help-limit = Cantidad de transiciones entre1y4.

schedule-cli-help-json = Salida JSON versionada; sin progreso en stdout.

schedule-cli-help-no-color = Desactivar colores; también respeta NO_COLOR.

schedule-cli-help-lang = Idioma de los mensajes en pantalla.

schedule-cli-help-profile = Perfil local del daemon compartido.

pc-phase-running = Admisión abierta

pc-phase-pausing = Pausando: barreras pendientes

pc-phase-paused = Perfil pausado

pc-action-pause = Pausar todo

pc-action-continue = Reanudar cola

pc-conflict = El perfil cambió. Actualiza su estado antes de enviar otra solicitud. Código: { $code }.

pc-barriers = Espera a que terminen las escrituras pendientes y actualiza el perfil. Código: { $code }.

pc-indeterminate = Consulta el recibo de la misma solicitud antes de volver a actuar. Código: { $code }.

pc-invalid = El estado del perfil no es válido. Actualiza la última observación. Código: { $code }.
