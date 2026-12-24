# Liquid · Especificación de experiencia e interfaz

Documento de planificación para escritorio GPUI, CLI y TUI. Los colores suministrados son requisitos; las dimensiones, atajos, variantes y presupuestos descritos aquí son propuestas verificables. Este documento no demuestra que exista una interfaz implementada.

## 1. Modelo de producto y paridad

Liquid tiene un motor común y dos experiencias completas: escritorio y terminal. GUI y TUI deben permitir descubrir, configurar y ejecutar todas las capacidades de producto. Una función que solo existe como subcomando CLI no cumple la paridad TUI. Los gestos pueden variar: una sesión web se abre en el navegador desde ambas interfaces, mientras una selección de archivos se presenta con controles apropiados para cada entorno.

Cada operación procede del contrato compartido: identificador, parámetros, restricciones, capacidades, estados permitidos, resultado y error tipado. Los clientes presentan esa operación y consumen el mismo estado. Ningún callback gráfico descarga, calcula hashes, descomprime ni espera una transacción de disco. El registro de capacidades alimenta la ayuda, los formularios y las paletas, sin convertir automáticamente una API técnica en una pantalla saturada.

La aplicación de escritorio utiliza GPUI. GPUI Kit es opcional después de un spike de API, licencia, plataforma y accesibilidad. Si se adopta, se fija una familia compatible de snapshots y se evita mezclar versiones independientes de GPUI. No sustituir GPUI por otro framework para resolver un fallo del prototipo. La documentación actual de Kit distingue su snapshot de GPUI del backend opcional GPUI Fast; este último necesita evaluación propia antes de incorporarse. [Instalación oficial](https://gpui-kit.com/docs/installation/).

## 2. Arquitectura de información

Mantener seis secciones principales en escritorio y TUI:

| Sección | Responsabilidad y funciones visibles |
| --- | --- |
| **Descargas** | Trabajos activos, pendientes, pausados y fallidos; búsqueda, selección múltiple y control inmediato. |
| **Enlaces** | Captura del navegador, pegado por lotes, exploración de páginas, resolución, variantes y duplicados. |
| **Colas** | Prioridad, orden, concurrencia, destino, perfil y horario de cada grupo. |
| **Automatizaciones** | RSS, reglas, extracción, subida posterior, comandos y webhooks. |
| **Biblioteca** | Archivos terminados, historial, localizar, verificar, compartir y estadísticas locales. |
| **Ajustes** | Cuentas, conectores/plugins, perfiles, redes, almacenamiento, navegador, compartir, privacidad y apariencia. |

Las estadísticas viven en una vista secundaria de Biblioteca. Compartir se inicia desde el archivo y sus permisos globales se administran en Ajustes. Cuentas y plugins se descubren también mediante acciones contextuales cuando un enlace los requiere. Evitar añadir una sección lateral por cada protocolo o integración.

En ventanas amplias: navegación izquierda, contenido central e inspector derecho bajo demanda. En ventanas estrechas: navegación compacta e inspector en una vista independiente con botón Volver. Conservar búsqueda, selección y posición al regresar. Los paneles son redimensionables con mínimos útiles; no exponer un sistema de ventanas y docks arbitrarios en la primera versión.

## 3. Pantalla de descargas e inspector

La cabecera incluye título, búsqueda y **Añadir**. La selección habilita una barra contextual. La lista virtualizada muestra nombre, estado/progreso, recibido/total, velocidad y estimación restante. Dominio, cola y conexiones son columnas opcionales. Un resumen discreto muestra velocidad total, trabajos activos y perfil de ancho de banda; nunca ocupa más espacio que los propios trabajos.

Cada fila tiene una acción principal coherente con su estado: pausar, continuar, reintentar o abrir. El menú contextual reúne las acciones menos frecuentes. Las acciones también se encuentran mediante teclado y paleta; una funcionalidad esencial no depende de descubrir un icono sin etiqueta o un menú oculto.

El inspector contiene cinco pestañas:

| Pestaña | Contenido |
| --- | --- |
| **Resumen** | Estado, ubicación, tamaño, integridad y siguiente acción. |
| **Archivos** | Archivos de un paquete, torrent o salida multimedia; selección y avance individual. |
| **Fuentes** | Servidores, variantes, mirrors, disponibilidad de reanudación y segmentos. |
| **Actividad** | Eventos relevantes, reintentos y errores redactados sin secretos. |
| **Opciones** | Ajustes específicos del trabajo y su herencia. |

El mapa de segmentos y las conexiones pertenecen a Fuentes. Mostrar 64 barras permanentemente no ayuda a decidir. La interfaz puede explicar «4 flujos activos; el servidor limita la concurrencia» sin prometer que aumentarlos mejorará la velocidad. Los datos avanzados se pueden copiar mediante un diagnóstico redactado.

## 4. Añadir, resolver y recuperar

El formulario inicial contiene URL o lote, destino y cola. Acepta arrastrar enlaces y archivos compatibles. Un pegado multilínea entra como un lote revisable; no inicia inmediatamente cientos de descargas. El usuario puede elegir «Añadir e iniciar» o «Guardar en cola».

La resolución presenta únicamente controles pertinentes: tamaño y reanudación para HTTP; calidad, audio y subtítulos para multimedia; selección y política de seeding para torrents; candidatos y filtros para páginas. Mostrar qué se detectó y qué falta. Una cuenta necesaria produce la acción «Conectar cuenta»; una sesión caducada permite renovarla conservando el trabajo. Los enlaces firmados completos no aparecen en diagnósticos públicos.

Antes de confirmar un lote, agrupar por paquete y señalar duplicados, tamaño conocido y espacio estimado. Si el tamaño es desconocido, decirlo. No deduplicar exclusivamente por URL: dos enlaces diferentes pueden resolver al mismo archivo y una URL puede cambiar de contenido. Presentar la evidencia y permitir conservar ambos.

Errores recuperables requieren una acción concreta: liberar espacio, elegir destino, actualizar sesión, esperar una cuota o reintentar. El usuario debe poder copiar el detalle técnico sin que la pantalla principal se convierta en un registro de excepciones.

## 5. Estados y opciones con alcance explícito

Separar Resolviendo, En espera, Descargando, Verificando, Procesando, Subiendo, Completado y Requiere intervención. La espera indica su motivo y, cuando se conoce, el siguiente intento. El procesamiento puede especificar extracción o ensamblado. «100 % descargado» no equivale a «archivo listo» si quedan verificaciones o acciones posteriores.

Los datos indeterminados usan indicadores indeterminados: no inventar porcentaje, tamaño o ETA. Distinguir bytes recibidos, conservados y verificados cuando el detalle sea relevante. Una reanudación puede comenzar con un paso de comprobación claramente indicado.

Los ajustes siguen niveles comprensibles: valores globales, perfil de cola y excepciones del trabajo. La configuración del host introduce restricciones de compatibilidad; el límite global sigue siendo un techo agregado. Cada control avanzado muestra «Heredado de…» o «Personalizado», el valor efectivo y una acción Restablecer. Un panel de explicación enumera restricciones que reducen una solicitud del usuario, como una concurrencia máxima del servidor. La resolución concreta se define en el núcleo; las interfaces no la calculan por separado.

Cerrar la ventana o salir de la TUI desconecta ese cliente. Detener trabajos y apagar el servicio son acciones explícitas. En el primer cierre con trabajos activos se explica el comportamiento y se permite recordarlo.

## 6. Identidad visual y tokens

Usar exactamente `#00F0FF`, `#8B5CF6`, `#10B981` y `#121620` como colores suministrados. `tokens.json` distingue estos valores de variantes propuestas para paneles, texto, avisos y errores. Inter se utiliza para interfaz; JetBrains Mono, para cantidades alineadas, hashes y diagnóstico, con alternativas sans-serif y monospace del sistema.

El cian marca acción y foco; el morado funciona como acento secundario; el verde comunica éxito. Los estados también tienen texto e icono o forma. Espaciado basado en 4/8 px, radios discretos, densidad cómoda por defecto y modo compacto opcional. Las animaciones breves refuerzan cambios de estado, respetan movimiento reducido y se detienen cuando la interfaz está ociosa.

Con la fórmula de luminancia relativa WCAG, el cian sobre el fondo suministrado tiene aproximadamente 12.84:1; el verde, 7.13:1. El morado sobre ese fondo alcanza 4.27:1 y blanco sobre morado, 4.23:1: esas combinaciones no alcanzan el objetivo 4.5:1 para texto normal. Por eso se propone `#D9C7FF` para texto pequeño de acento. Verificar nuevamente cada combinación real, incluido hover, selección y superficies elevadas. [Referencia W3C de contraste](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html).

## 7. TUI completa y CLI predecible

La TUI conserva las seis secciones y ofrece formularios de configuración, edición de reglas, selección multimedia, gestión de cuentas/plugins, compartir y estadísticas. Su paleta permite buscar operaciones, pero no reemplaza las pantallas necesarias para comprenderlas. Las funciones disponibles solo mediante ayuda de shell quedan pendientes de paridad.

Propuesta de atajos: `a` añadir, `/` buscar, `Enter` inspeccionar, `Espacio` marcar, `p` pausar/continuar, `r` reintentar, `Tab` cambiar panel, `:` paleta, `?` ayuda, `Esc` volver y `q` cerrar cliente. No aplicar atajos de navegación mientras se escribe. Acciones destructivas requieren un paso explícito y no comparten teclas con la selección.

Usar la fuente del terminal. Soportar truecolor, 256 colores, 16 colores y ausencia de color; respetar `NO_COLOR`, sin Nerd Fonts obligatorias. Incluir alternativa de caracteres simples y ratón opcional. En 80×24 la vista conserva estado, nombre y acción; en tamaños menores utiliza una pantalla simplificada, sin recortar silenciosamente botones. El pegado multilínea se interpreta como entrada, nunca como secuencia de órdenes.

Ratatui con Crossterm es la base propuesta. Mantener una única línea compatible de Crossterm para evitar colas de eventos y estados raw independientes; el proyecto documenta este riesgo. Restaurar cursor, pantalla y raw mode ante salida, error o señales. [Backends oficiales](https://www.ratatui.rs/concepts/backends/).

La CLI proporciona operaciones equivalentes, ayuda, completado, códigos de salida estables y salida JSON/NDJSON. Datos a stdout; progreso y diagnóstico a stderr. El modo no interactivo devuelve una necesidad de intervención estructurada en vez de esperar indefinidamente. La TUI nunca captura o altera stdout de otro comando por accidente.

## 8. Primer uso, acciones delicadas e idiomas

El primer inicio permite escoger destino y ofrece instalar la extensión como paso opcional. No exigir cuenta, recorrido largo ni preferencias que aún carecen de contexto. El modo automático de conexiones viene explicado en una frase; las opciones avanzadas permanecen disponibles en Ajustes.

La vigilancia de portapapeles es opcional, indica cuándo está activa y puede suspenderse rápidamente. No importar cookies, habilitar comandos posteriores, publicar enlaces compartidos ni aceptar permisos de plugins por haber pegado una URL. Borrar de la lista y borrar el archivo son acciones distintas; una selección masiva muestra su alcance antes de eliminar datos. La confirmación corresponde a la operación concreta, no a cada pausa o edición reversible.

La aceptación cubre español e inglés. Mantener el texto legible cuando cambie de longitud, respetar los plurales, las fechas y las unidades locales, y conservar los acentos al editar o pegar rutas. La aplicación mantiene los catálogos adicionales, la composición Unicode y la disposición de derecha a izquierda. Los identificadores de CLI y los campos de JSON permanecen estables.

## 9. Verificación y criterios de aceptación

Antes de consolidar componentes, abrir ventanas reales en Windows y Linux. Probar IME, foco, portapapeles, diálogo de archivos, drag-and-drop, varios monitores y escalado. La guía de Kit consultada exige Windows 10+ y Linux con X11/Wayland y Vulkan funcional; Liquid declara únicamente targets verificados para el snapshot elegido. La matriz de CLI/TUI se amplía de manera independiente. [Requisitos oficiales](https://gpui-kit.com/docs/installation/).

Validar con teclado el orden de foco y las acciones de añadir, pausar, resolver errores y gestionar ajustes. Comprobar los nombres y roles de los controles en el árbol accesible. Anunciar los cambios de fase sin repetir cada actualización de progreso. [Guía oficial de accesibilidad](https://gpui-kit.com/docs/accessibility/).

Como objetivos de rendimiento, medir interacción p95 inferior a 50 ms en hardware identificado, virtualización con 10 000 registros y progreso agregado a 4–10 actualizaciones por segundo. Son presupuestos, no resultados obtenidos. Verificar consumo ocioso y que abrir estadísticas no afecte a las transferencias.

Los tests de componentes comprueban estado, acciones y foco; los visuales verifican píxeles; las pruebas instaladas comprueban integración del sistema. En Linux, Kit ofrece renderizado fuera de pantalla. Windows requiere verificación visual nativa. No sustituirla por imágenes ficticias. [Pruebas oficiales](https://gpui-kit.com/docs/test/).

Una función queda terminada cuando sus recorridos GUI y TUI funcionan con el mismo servicio, sus errores son recuperables, la configuración persiste y sus permisos se respetan. Registrar cualquier limitación real antes de declarar la paridad completa.
