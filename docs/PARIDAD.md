# Paridad de escritorio, terminal y automatización

El índice R01–R30 vincula cada flujo con el responsable en el código, la evidencia y sus límites. Los recorridos de plataforma identifican el dispositivo de entrada, la sesión, la tecnología de asistencia y el binario comprobado. Índice de requisitos · Accesibilidad y terminales

## Accesos habituales

| Tarea | GPUI | TUI |
| --- | --- | --- |
| Nueva descarga | **Nueva descarga** o `Ctrl+N`. La carpeta y el nombre se pueden elegir en el diálogo nativo. | `a` en Descargas. `F3` sugiere el nombre en el destino. |
| Pegar enlaces | `Ctrl+V` en el catálogo o en la URL. Varias líneas abren la revisión del lote. | Pegar una o varias líneas en el catálogo. La revisión de enlaces conserva el borrador. |
| Buscar acciones | `Ctrl+K` o `Ctrl+P` para filtrar y abrir una acción. | `:` o `Ctrl+P`, escribir parte del nombre y confirmar con `Enter`. |
| Revisar un archivo | Seleccionar la fila, consultar detalles, actividad, archivos y fuentes. | `Enter` para inspeccionar el trabajo y `Esc` para volver. |
| Elegir pistas | **Biblioteca → Multimedia**, inspeccionar el origen y revisar la selección antes de enviarla. | `F10` o buscar `media` en la paleta, elegir la operación y revisar los campos. |
| Ver más trabajos en pantalla | **Ajustes → Apariencia → Lista compacta**. Las filas pasan de 76 a 56 píxeles lógicos. | Abre Ajustes con `,` y activa la lista compacta. |
| Consultar archivos y torrents | En Descargas, abre el contador de la categoría o una fila reciente. `Ctrl+F` busca por nombre o UUID. `Esc` vuelve al origen. | `1` abre archivos y `2` torrents. `/` inicia la búsqueda. `Enter` aplica el filtro. `F5` actualiza. [Recorrido](TERMINAL-WINDOWS.md#volver-al-historial) |
| Consultar otra actividad | La vista de actividad muestra los grupos en curso. | `F10` abre las herramientas por categoría. |
| Cerrar con transferencias activas | Cierra la ventana y elige **Volver**, **Cerrar cliente** o **Recordar y cerrar**. | En Descargas, pulsa `q` y revisa la confirmación. `M` guarda la preferencia para este perfil. |
| Cambiar idioma | Selector de idioma de la barra lateral. | `F4` en Descargas, Detalles o Ajustes. |

La barra lateral se contrae con poco ancho. Los controles conservan su nombre accesible. La [prueba de escritorio](../apps/desktop/src/headless_drop.rs) comprueba teclado, foco, captura, navegación y selección de destino con el árbol pintado. Las [sesiones de terminal](TERMINAL-WINDOWS.md) cubren el tamaño mínimo de 40×14 y la recuperación de la consola. Los clientes usan el mismo contrato y mantienen la ejecución en el daemon del perfil.

## Flujos de F8 y F9

En **Automatizaciones**, escritorio y terminal permiten revisar reglas, elegir artefactos, configurar RSS/webhooks, cambiar condiciones y exportar estadísticas. Los formularios de torrents, protocolos de archivos, subidas y equipos locales usan el mismo contrato tipado y el estado del mismo daemon. La Biblioteca ofrece las acciones contextuales sobre el archivo seleccionado. Ambas interfaces permiten revisar y confirmar la operación antes de conceder acceso. Controles y navegación en GPUI/PTY · [Contratos del cliente](../crates/liquid-protocol/src/tool_forms.rs)

| Operación | Recorrido y comprobación compartida |
| --- | --- |
| R01/R02 · Concurrencia HTTP | El inspector de GPUI y el de la TUI muestran el caudal, los flujos y el motivo que envía el daemon. El motor abre y retira flujos según la ganancia y la presión del escritor. Los ensayos de capacidad midieron 64 conexiones para una descarga y 50 trabajos activos con referencias independientes. [Scheduler](../crates/liquid-core/src/scheduler.rs) · [Motor segmentado](../crates/liquid-core/src/segmented.rs) · Evidencia. |
| Catálogo y selección | GPUI y TUI navegaron seis secciones, filtraron por trabajo y abrieron el detalle en copias del mismo catálogo mixto de 10.000 UUID. En GPUI se cancelaron las dos filas marcadas en páginas distintas y se conservaron las otras 9.998. Pruebas de ambas interfaces. |
| Biblioteca | Los tres clientes abrieron un archivo descargado, lo localizaron en Thunar y abrieron su carpeta desde una sesión privada. Se cotejaron nombre Unicode, contenido e inode. Resultados de los nueve despachos. |
| Perfil y excepción por trabajo | En Ajustes de GPUI se creó un perfil de tres flujos. El inspector mostró la procedencia y permitió previsualizar cinco, aplicar y restablecer tres con el trabajo en espera. La TUI tiene su recorrido de edición con el mismo resolvedor. Perfil en GPUI · Perfil en terminal. |
| Navegador | El escritorio y la TUI permiten elegir la carpeta de entrada, revisar el plan, confirmar o descartar y retirar mediante una segunda revisión. Los lotes preparados por la extensión aparecen en Enlaces. En Debian se comprobó la captura con Firefox ESR 153.8 y Chromium 156. Configuración · Captura manual y automática. |

R04 usa una sola oferta durable con el mismo identificador en la extensión, el host y el daemon. Los clientes revisan y retiran el registro mediante el mismo SDK. El traspaso se verificó tanto con el permiso vigente como al revocarlo durante una descarga. [Contrato](../crates/liquid-protocol/src/browser_capture.rs) · [Transiciones del daemon](../crates/liquid-core/src/service/browser_capture.rs) · [Escritorio](../apps/desktop/src/browser_settings.rs) · [Terminal](../apps/cli/src/browser_tui.rs) · Auditoría del navegador.

En Enlaces, F9 o el botón del escritorio habilitan la vigilancia de portapapeles de esa sesión. En X11 se verificó que ambos clientes, incluso desenfocados, recibían candidatos sin crear trabajos. La TUI conserva el pegado manual de listas en SSH y en entornos Wayland que limitan la observación global. Filtros, plazos y pruebas.

La accesibilidad en Linux se comprobó con Orca 48.1 en GPUI, el portal GTK, doce PTY locales y dos sesiones SSH con claves efímeras. Recorridos del lector y paletas · Terminal remota, redimensionado y pegado.

## Proveedores, descubrimiento y multimedia

En Debian se comprobaron 109 controles o recibos AT-SPI en la ventana GPUI y cuatro sesiones de TUI con restauración del teclado y la pantalla. Los dos clientes permitieron completar una solicitud de login, revisar el resultado de la espera por cuota y elegir las pistas multimedia antes del alta. Escritorio · Terminal.

| Recorrido | Comportamiento compartido |
| --- | --- |
| Proveedores y cuentas | Resolver el recurso, atender el login, volver a la solicitud original y guardar el trabajo con la referencia revisada. El daemon controla el origen y la sesión. |
| Descubrimiento | Previsualizar los candidatos del sitio y seleccionar los que pasan al editor de lotes. Importar el Metalink por el mismo flujo de revisión. |
| Multimedia | Consultar componentes, inspeccionar el manifiesto, elegir pistas, iniciar, pausar, reanudar, consultar la región disponible y retirar el registro conservando los archivos. |

La TUI y GPUI envían el mismo contrato al daemon y conservan la selección en el cliente. Las operaciones de resolución y extracción se ejecutan fuera del hilo de interfaz. [Formularios](../crates/liquid-protocol/src/tool_forms.rs) · Prueba de escritorio · Prueba de terminal.

Recorridos detallados de las primeras revisiones de F1 a F4
