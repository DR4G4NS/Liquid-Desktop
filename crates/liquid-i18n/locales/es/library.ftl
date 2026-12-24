# Library presentation; canonical DTOs and actions remain unchanged.
library-common-cursor-stale = La Biblioteca cambió. Vuelve a la primera página conservando la búsqueda. ({ $code })
library-common-invalid-query = Revisa la consulta: búsqueda de hasta256 bytes y páginas de1–32 registros. ({ $code })
library-common-conflict = El registro cambió. Inspecciona su revisión actual antes de confirmar otra acción. ({ $code })
library-common-retired = El registro se retiró; su aceptación sigue conservada y el archivo no se elimina. ({ $code })
library-common-not-found = No existe ese registro. Actualiza Biblioteca y selecciona otro UUID. ({ $code })
library-common-not-retirable = El trabajo sigue siendo ejecutable o recuperable. Sólo se retiran completados o cancelados sin trabajador. ({ $code })
library-common-not-in-library = El registro no pertenece a este filtro de Biblioteca. Inspecciona su estado actual. ({ $code })
library-common-invalid-path = La ubicación local no está admitida. Revisa la ruta absoluta y su tipo. ({ $code })
library-common-missing = El archivo o carpeta ya no está disponible. Restaura la ubicación o inspecciona el destino. ({ $code })
library-common-access-denied = No hay acceso a la ubicación. Revisa permisos antes de solicitar otra acción. ({ $code })
library-common-artifact-unavailable = No se pudo comprobar la ubicación. Revisa el archivo y su carpeta. ({ $code })
library-common-artifact-changed = El objeto actual cambió. Inspecciónalo antes de abrirlo; no se verificó su contenido. ({ $code })
library-common-not-published = No hay archivo publicado con identidad suficiente. Abrir la carpeta es una acción independiente. ({ $code })
library-common-local-busy = Hay una acción local pendiente. Espera su resultado sin repetirla. ({ $code })
library-common-local-unavailable = El trabajador local no está disponible. Una apertura pendiente puede haberse enviado; no la repitas automáticamente. ({ $code })
library-common-local-unsupported = La apertura nativa no está verificada en esta plataforma. Usa Comprobar o la ubicación del inspector. ({ $code })
library-common-local-rejected = El sistema no aceptó la acción. Comprueba su ubicación antes de volver a solicitarla. ({ $code })
library-common-local-service-unavailable = El servicio de escritorio para esta acción no está disponible. Comprueba el portal o el gestor de archivos de tu sesión. ({ $code })
library-common-local-cancelled = El portal de escritorio canceló la solicitud. Vuelve a solicitarla sólo si quieres abrir el archivo o la carpeta. ({ $code })
library-common-local-outcome-unknown = Se perdió la confirmación del escritorio. Comprueba si ya se abrió una aplicación antes de volver a solicitar la acción. Liquid no la repetirá automáticamente. ({ $code })
library-common-public-diagnostic = { $guidance }
    Mensaje público: { $message }
    Acción pública: { $action }
    { $notice }
library-common-completed = Completados
library-common-history = Historial
library-common-date-not-recorded = Fecha no registrada
library-common-date-unavailable = Fecha fuera del intervalo admitido
library-common-recorded-utc = { $date } UTC
library-common-open-file = Abrir archivo
library-common-reveal-file = Localizar archivo
library-common-open-directory = Abrir carpeta
library-common-probe = Comprobar sin abrir
library-common-dispatch = Solicitar al sistema
library-common-validated = Comprobada sin abrir aplicaciones; contenido no verificado.
library-common-submitted = Enviada al sistema; apertura no confirmada y contenido no verificado.
library-common-receipt = Registro retirado: { $id } r{ $previous } → r{ $revision }; secuencia { $sequence }
library-common-receipt-scope = Recibo de operación sin trabajo ejecutable ni ubicación. Consultarlo no inicia descargas ni abre aplicaciones.
library-common-local-result = Acción local: { $id } r{ $revision }; { $action }; { $mode }
library-cli-page = Biblioteca r{ $revision }: { $first }–{ $last } / { $total }
library-cli-row = { $id } | { $state } | { $name }
library-cli-older = Cursor a anteriores: { $cursor }
library-cli-newer = Cursor a recientes: { $cursor }
library-cli-transport = No se confirmó la respuesta. Actualiza el mismo alcance antes de repetir. Diagnóstico técnico: { $detail }
library-cli-local-pending = La acción local sigue sin resultado confirmado; puede haberse enviado al sistema. No la repitas automáticamente.
library-cli-artifact-target = Ubicación observada: { $id } r{ $revision }: { $path }
library-cli-help-about = Consultar Biblioteca e historial y solicitar acciones locales explícitas.
library-cli-help-list = Archivos completados; --history incluye cancelados, fallidos e interrumpidos.
library-cli-help-inspect = Inspeccionar el registro o su recibo de retirada, sin abrir archivos.
library-cli-help-retire = Retirar sólo el registro; conserva el archivo y la identidad de su aceptación.
library-cli-help-open = Solicitar abrir el archivo publicado; --probe sólo comprueba.
library-cli-help-locate = Solicitar localizar el archivo publicado; --probe sólo comprueba.
library-cli-help-open-directory = Solicitar abrir la carpeta de destino, independientemente de abrir el archivo.
library-cli-help-id = UUID exacto del registro.
library-cli-help-revision = Revisión observada explícita; no se sustituye por otra automáticamente.
library-cli-help-history = Incluir registros cancelados, fallidos e interrumpidos.
library-cli-help-search = Nombre o UUID completo; un UUID retirado devuelve sólo su recibo técnico.
library-cli-help-limit = Tamaño de página entre1 y32.
library-cli-help-cursor = Cursor JSON older/newer devuelto por Biblioteca; conserva búsqueda, filtro y tamaño.
library-cli-help-probe = Comprobar sin abrir aplicaciones ni verificar el contenido del archivo.

# GPUI Library presentation proposal; Root merges the runtime catalogue.
library-gui-finish-pending = Termina la acción pendiente o conserva el registro de la confirmación actual antes de consultar otro recibo.
library-gui-reconnected = Reconectado. Actualiza Biblioteca antes de otra acción; se conservan búsqueda, confirmación y posición.
library-gui-retired = Registro retirado. Los archivos finales y parciales se conservaron. Actualiza los resultados para continuar.
library-gui-unknown-size = Tamaño desconocido
library-gui-record = Registro de Biblioteca
library-gui-back-results = Volver a resultados
library-gui-receipt-limit = Este recibo conserva la identidad de la operación, no un trabajo ejecutable ni la ubicación del archivo. No se inicia otra descarga al consultarlo.
library-gui-select-record = Selecciona un registro.
library-gui-unknown = Desconocido
library-gui-integrity-history = La publicación y la integridad registradas son históricas. Comprobar el archivo actual valida identidad y tamaño, sin recalcular ni verificar su contenido.
library-gui-open-file = Abrir archivo
library-gui-reveal-file = Localizar archivo
library-gui-probe-file = Comprobar identidad y tamaño
library-gui-open-directory = Carpeta de destino
library-gui-retire = Retirar registro…
library-gui-confirm-retirement = Confirmar retirada del registro
library-gui-retirement-scope = Conserva los archivos finales y parciales. La intención original de los lotes, los recibos y las claves aceptadas se conservan. No es un borrado seguro de WAL o copias anteriores.
library-gui-retire-keep-files = Retirar este registro; conservar archivos
library-gui-keep-record = Conservar registro
library-gui-verification-none = Sin referencia externa al descargar; una huella local no demuestra autenticidad.
library-gui-verification-pending = Comparación histórica con la referencia sin terminar.
library-gui-verification-matched = La referencia suministrada coincidió al publicar; no acredita el contenido actual ni su autenticidad.
library-gui-verification-mismatch = La referencia no coincidió; no se publicó como archivo completo verificado.
library-gui-file-validated-directory = Se comprobó la carpeta de destino. No se ha verificado el contenido de ningún archivo ni se ha enviado una apertura al sistema.
library-gui-file-validated = Se comprobó la identidad y el tamaño actuales. El contenido no se ha verificado ni se ha enviado una apertura al sistema.
library-gui-file-submitted = El sistema aceptó la solicitud explícita. Esto no confirma que la aplicación haya abierto o mostrado el archivo; el contenido no se ha verificado.
library-gui-workspace = Biblioteca
library-gui-heading = Biblioteca e historial
library-gui-search-label = Buscar por nombre o UUID, hasta 256 bytes
library-gui-refresh = Actualizar
library-gui-search-help = Busca por nombre o UUID completo y pulsa Enter o Actualizar. Un UUID retirado muestra sólo su recibo. Hasta 32 registros por página; las fechas antiguas ausentes no se inventan.
library-gui-query-draft = La búsqueda editada aún no está aplicada a estos resultados.
library-gui-catalog-stale = Estos resultados son la última lectura conocida o han cambiado. Actualiza desde la primera página; se conservan búsqueda y posición hasta una respuesta válida.
library-gui-local-pending = Acción local pendiente. No se enviará otra apertura mientras se espera su resultado.
library-gui-command-pending = Esperando la respuesta del daemon. Se conservan la consulta y el registro seleccionado.
library-gui-local-slow = El sistema está tardando. La acción sigue pendiente; cambiar de sección no la cancela ni la repite.
library-gui-results = Resultados de Biblioteca
library-gui-empty = Sin registros en estos resultados. Cambia el filtro o la búsqueda y actualiza.
library-gui-receipt-help = Recibo técnico: no conserva un trabajo ejecutable ni la ubicación del archivo. Cambia la búsqueda para consultar otro registro.
library-gui-first = Primera página
library-gui-previous = Anterior
library-gui-next = Siguiente
library-gui-file-scope = La respuesta local no coincide con la acción solicitada. No repitas una apertura automáticamente; revisa su resultado.
library-gui-page-scope = La respuesta de Biblioteca no coincide con la consulta y su página. Actualiza la primera página; se conservan los resultados anteriores.
library-gui-retirement-scope-error = El recibo no coincide con el registro confirmado. Consulta ese UUID antes de decidir otra retirada.
library-gui-artifact-scope = El destino devuelto no coincide con el registro seleccionado. Actualiza Biblioteca antes de otra acción local.
library-gui-unavailable = Aún no hay una lectura de estos resultados. Conecta con el daemon y pulsa Actualizar.
library-gui-page-empty = 0 / { $total } · r{ $revision }
library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }
library-gui-row-title = { $name } · { $state } · { $size }
library-gui-record-identity = { $name } · { $id } r{ $revision }
library-gui-retirement-identity = Retirar registro «{ $name }» · { $id } r{ $revision }
library-gui-history-order = Orden de historial: { $order } · { $date }
library-gui-value = { $value }
library-gui-destination = Destino: { $path }
library-gui-recorded-size = Tamaño registrado: { $size }
library-gui-hash-completion = SHA-256 al finalizar: { $hash }
library-gui-hash-reference = SHA-256 de referencia: { $hash }
library-gui-receipt = Registro retirado · { $id } · r{ $previous } → r{ $revision } · recibo { $sequence }

# TUI Library proposal; Root merges. Canonical scopes/keys/queries/actions remain unchanged.
library-tui-help-pending = Esperando esta operación; no se repetirá
    Ctrl+C/q Salir; no cancela acción del SO
library-tui-help-search = Enter Buscar nombre o UUID Esc Conservar texto
    h y coma se escriben en el campo
library-tui-help-list = / Buscar t Filtro n Antiguos b Recientes
    Enter Ver o Abrir f Localizar d Carpeta x Retirar
    r Primera página Esc Volver , Ajustes
library-tui-help-receipt = / Buscar nombre o UUID r Actualizar t Filtro
    Arriba/Abajo Desplazar Esc Volver , Ajustes
    Recibo de operación; sólo lectura
library-tui-help-inspect = Arriba/Abajo Desplazar o Abrir f Localizar
    d Carpeta x Retirar r Actualizar Esc Volver
library-tui-help-retire = x Confirmar retirada del registro
    Esc/Enter Conservar Arriba/Abajo Desplazar
library-tui-help-local = Tab Modo/Enviar/Volver Espacio Cambiar
    Arriba/Abajo Detalle Enter Elegir Esc Volver
library-tui-help-diagnostic = Arriba/Abajo desplazar; v/Esc/Enter volver sin aplicar
library-tui-diagnostic-title = Diagnóstico de Biblioteca; contexto conservado
library-tui-diagnostic-open = v Ver diagnóstico completo; conserva el contexto
library-tui-search-label = Buscar nombre o UUID
library-tui-query = { $filter } | { $search }
library-tui-draft-search = Búsqueda preparada: { $search }{ $cursor }
library-tui-page-range = r{ $revision } { $first }-{ $last } / { $total } registros{ $stale }
library-tui-refresh-required = (actualizar primero)
library-tui-no-records = Sin registros coincidentes. t cambia el filtro.
library-tui-loading = Consultando registros de Biblioteca...
library-tui-record-retired = Registro retirado
library-tui-receipt-revisions = Revisión r{ $previous } -> r{ $revision }
library-tui-receipt-sequence = Secuencia del recibo: { $sequence }
library-tui-receipt-identity = Este recibo conserva la identidad de una operación aceptada.
library-tui-receipt-no-location = No contiene un trabajo ejecutable ni la ubicación del archivo.
library-tui-receipt-no-effects = Consultarlo no inicia otra descarga ni abre aplicaciones.
library-tui-receipt-other-query = Busca un nombre o UUID completo para consultar otro registro.
library-tui-bytes = Bytes recibidos: { $received } · Total en bytes: { $total }
library-tui-unknown = desconocido
library-tui-history-order = Orden de historial { $ordinal }; fecha { $date }
library-tui-historical-evidence = La publicación y las huellas son evidencia histórica.
library-tui-action-identity-check = La presencia e identidad actuales se comprueban con una acción explícita.
library-tui-no-content-recheck = Abrir o Comprobar no verifica de nuevo el contenido.
library-tui-local-hash = SHA256 local: { $hash }
library-tui-reference-hash = SHA256 de referencia: { $hash }
library-tui-unavailable = no disponible
library-tui-not-supplied = no suministrada
library-tui-verification = Verificación histórica: { $verification }
library-tui-retire-title = ¿Retirar registro de Biblioteca?
library-tui-retire-file-kept = Se conserva el archivo descargado.
library-tui-retire-keys-kept = Se conservan las filas aceptadas de lotes y las identidades de peticiones.
library-tui-retire-no-erasure = No es un borrado seguro: copias anteriores/WAL pueden conservar historial.
library-tui-retire-confirm = [ x Retirar este registro ]
library-tui-retire-back = Esc/Enter conserva el registro.
library-tui-local-identity = Las acciones sobre archivos comprueban la identidad histórica.
library-tui-local-unverified = No se verifica el contenido actual.
library-tui-local-mode = Modo: { $mode }
library-tui-probe-submit = [ Comprobar; no abre aplicaciones ]
library-tui-dispatch-submit = [ Enviar al sistema ]
library-tui-local-back = [ Volver; conservar registro ]
library-tui-probe-result = Comprobado sin abrir aplicaciones. El contenido actual no se ha verificado.
library-tui-dispatch-result = Enviado al sistema. La apertura no se confirma; el contenido actual no se ha verificado.
library-tui-local-delayed = La acción local se retrasa y puede haberse enviado ya. Espera; no la repitas.
library-tui-retired-notice = Registro retirado: { $id } r{ $revision }. Archivo conservado. Actualiza la primera página.
library-tui-page-mismatch = La página de Biblioteca no corresponde a esta consulta. Conserva la búsqueda y actualiza la primera página.
library-tui-retirement-mismatch = El recibo de retirada no corresponde al registro confirmado. Conserva este contexto y consulta antes de repetir.
library-tui-target-mismatch = La ubicación recibida corresponde a otro registro. Actualiza Biblioteca antes de otra acción.
library-tui-local-mismatch = El resultado local no corresponde a la acción explícita. Consulta antes de otra acción.
library-tui-no-published-file = No hay archivo publicado con identidad histórica; abrir la carpeta de destino es otra acción (d).
library-tui-search-limit = La búsqueda admite hasta256 bytes sin controles.
library-tui-cannot-retire = Sólo pueden retirarse registros completados o cancelados sin worker. Cancela primero el trabajo recuperable.
library-tui-technical = No se pudo completar la operación. Conserva el contexto y consulta antes de repetir. Detalle técnico posiblemente abreviado: { $detail }

library-cli-cursor-too-long = El cursor supera1024 bytes. Usa el cursor JSON devuelto por Biblioteca.
library-cli-cursor-invalid = Usa el cursor JSON devuelto por Biblioteca; conserva búsqueda, filtro y tamaño.
library-common-diagnostic-scroll = Arriba/Abajo Desplazar | F5 Inspeccionar el mismo UUID | Esc Volver

library-gui-archive-empty = Aquí aparecerán las descargas completadas.

library-gui-history-empty = Todavía no hay descargas en el historial.
