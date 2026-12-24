# Liquid en la terminal

La guía de inicio explica cómo añadir, pausar y verificar una descarga en el mismo perfil que usa el escritorio. [Primera descarga](USO.md)

Los errores de sintaxis muestran el argumento o la opción admitida en el idioma elegido con `--lang`. Por ejemplo, `liquid --lang fr add --help` muestra los valores que acepta el alta. Una opción desconocida o un valor inválido devuelve el código 2 antes de abrir el perfil. Con `--json`, los errores de sintaxis conservan el diagnóstico de la herramienta en stderr.

Abre `liquid tui` con al menos **40 columnas y 14 filas** para ver los controles. Si reduces más la terminal mientras editas, reaparecerá el mismo borrador al recuperar el tamaño. Mientras se muestra el aviso, Intro y pegar no cambian valores; `q` o Ctrl+C cierran sólo la TUI.

Desde Descargas pulsa `a` para crear un trabajo. `F3` sugiere un nombre en el destino y `F4` cambia el idioma al volver a la lista. Para buscar una acción, pulsa `:` o `Ctrl+P`. También puedes pegar enlaces en la lista y revisarlos antes de confirmar. [Mapa de acciones](PARIDAD.md#accesos-habituales) · [Teclas y entrada en Windows](TERMINAL-WINDOWS.md#teclas-útiles)

Con un lector de pantalla, abre `liquid tui --screen-reader`. Al cambiar la vista principal la TUI redibuja las filas para que el terminal exponga su contenido completo. En Xfce Terminal con Orca se leyó el nombre del archivo, el diagnóstico de HTTP 404 y el campo para sustituir el enlace. Algunas transiciones requirieron la revisión plana de Orca. Prueba de lectura y combinaciones pendientes

En Bash, carga las sugerencias con `source <(liquid completions bash)`. Tab en la opción de salida conserva los espacios de la ruta; en la opción de directorio ofrece sólo carpetas.

En PowerShell, Tab conserva las comillas necesarias para rutas con espacios. En `--directory`, `--intake` y `--extract-to` ofrece carpetas. Por ejemplo, `liquid queues create qa --directory que` puede completar `'.\queue folder'` sin ofrecer un archivo llamado `queue regular.txt`. Si sólo coincide un archivo, el menú indica «Sin directorios coincidentes» y deja intacto lo escrito. Con el valor vacío y sin subcarpetas puede ofrecer `.`, el directorio actual. El ensayo de PowerShell comprueba la línea completada sin ejecutarla. Pasaron 18 casos en español y 18 en inglés con PowerShell 7.6.5 en Windows. Informes anteriores en español y en inglés.

## Actividad del perfil

`liquid list` resume el catálogo HTTP y, cuando hay otras transferencias activas, muestra el recuento por categoría. En `liquid --json list`, `reply.data.background` contiene los contadores `media`, `torrents`, `files`, `uploads` y `sharing`. El campo `reply.data.catalog.active` conserva su alcance HTTP. La página de `liquid jobs list` y los filtros de búsqueda mantienen sus propios totales.

En la TUI, **Descargas** ofrece accesos a los archivos FTP, FTPS o SFTP con `1` y a los torrents con `2`. Para buscar por nombre o identificador, pulsa `/` y confirma con `Enter`. Si la tabla HTTP queda vacía, aparecen hasta dos coincidencias recientes de cada grupo. `F5` vuelve a consultar el perfil. `F10` abre las herramientas, incluidas las de multimedia, subidas y LAN. [Historial, filtros y recibos](TERMINAL-WINDOWS.md#volver-al-historial)

## Densidad de la lista y aviso de cierre

En la TUI, pulsa `,` desde Descargas. En **Ajustes → Apariencia**, elige **Lista compacta** o **Preguntar al cerrar con transferencias activas**. Pulsa `Enter` o `Espacio` para cambiar el valor. El escritorio y la terminal comparten estos ajustes dentro del perfil. En una terminal de 40×14, el modo compacto reúne archivo, estado y progreso en una sola línea. `Enter` en el archivo muestra los detalles.

Con una transferencia activa, pulsa `q` desde la lista para ver el aviso de cierre. `Esc` vuelve a la lista, `q` o `Enter` cierran la TUI una vez y `M` guarda la preferencia de omitir el aviso antes de cerrar. Si vuelves con `Esc` mientras se guarda, la TUI queda abierta y la preferencia enviada aún puede aplicarse. Las descargas continúan en el servicio.

```sh
liquid appearance
liquid appearance --compact on
liquid appearance --confirm-exit on
liquid --json appearance
```

Cada cambio conserva el otro ajuste. Puedes pasar ambas opciones juntas y usar `--revision N` con la revisión que leíste. Si otro cliente actualizó el perfil, el comando devuelve `revision_conflict` y sale con código 1. Revisa los valores antes de repetir. Con `--json`, el objeto `reply.data.appearance` contiene `revision`, `compact` y `confirm_exit`. Al escribir, `reply.data.request_id` identifica el cambio. La consulta omite el resto de los datos del perfil.

## Automatizaciones, protocolos y equipos

GPUI y TUI ofrecen los mismos formularios de reglas, feeds, torrents, protocolos de archivos, almacenamiento y permisos LAN. En la TUI, el campo de cuenta o destino ofrece un selector de registros del perfil. La ayuda de cada subcomando indica los campos y las opciones admitidas. Recorridos de las dos interfaces

| Para | Comando |
| --- | --- |
| Ver reglas y buscar una descarga publicada antes de aplicarlas | `liquid workflows rules` y `liquid workflows artifacts` |
| Revisar un feed de prueba | `liquid automation feed-preview --url http://127.0.0.1:8080/feed.xml` |
| Consultar políticas o revisar la actividad local | `liquid automation conditions` y `liquid automation stats` |
| Comprobar el backend de piezas o los protocolos de curl | `liquid torrents capabilities` y `liquid files capabilities` |
| Ver destinos S3/WebDAV ya configurados | `liquid uploads destinations` |
| Ver la identidad y el estado de escucha del perfil | `liquid sharing status` |

Para una regla, comienza con una vista previa, revisa el alcance y guarda su identificador de revisión. El historial conserva cada etapa y las decisiones sobre efectos inciertos. Para compartir una carpeta, revisa la lista de archivos y el receptor antes de aprobar el permiso. Los enlaces de almacenamiento tienen una acción independiente de revelado. La CLI admite secretos por stdin y ambas interfaces los presentan en campos protegidos. Workflows · Cuenta y enlaces · Equipos locales

## Comprobar la integración del navegador

En Linux, `liquid browser status` comprueba el ejecutable del host, los manifiestos de Firefox y Chromium y la vinculación con el perfil. Puedes consultarlo con el daemon detenido. El informe describe los archivos locales. Para probar la comunicación con un navegador, abre la extensión en ese navegador.

```sh
liquid --profile personal browser status
liquid --profile personal --json browser status
```

Una lectura correcta devuelve código 0, incluso cuando el resultado es `absent`, `partial` o `conflict`. Un perfil inválido devuelve 2 y un error de lectura devuelve 1. El JSON expresa el estado con valores estables e indica si coinciden el perfil y el entorno de datos. Para revisar las rutas concretas, usa `liquid-native-install doctor`. [Guía del instalador](../apps/native-host/README.md).

## Agrupar filas de un lote

Consulta primero `liquid links inspect LOTE`. Sustituye los identificadores y revisiones de estos ejemplos por los del lote; cada edición usa la revisión que acabas de observar:

```text
liquid links packages list LOTE --revision 1
liquid links packages create LOTE --revision 1 --name Videos
liquid links packages assign LOTE --revision 2 --package 2 --rows 1,3
liquid links packages rename LOTE 2 --revision 3 --name Archivo
liquid links packages assign LOTE --revision 4 --none --rows 1,3
liquid links packages remove LOTE 2 --revision 5
liquid links packages origin TRABAJO
```

Asignar filas no altera su selección para descargar. En la revisión TUI de Enlaces, **P** abre Paquetes. Usa izquierda/derecha para elegir grupo, arriba/abajo para elegir fila y Espacio para marcar pendientes. **N** crea, **R** renombra, **A** asigna al grupo visible y **D** quita un grupo sin pendientes. Revisa el alcance y pulsa **Y** para confirmar. Si cambia la revisión, **F5** vuelve a leer; revisa otra vez antes de aplicar. Guardar o iniciar muestra primero qué filas se aceptarán, sus destinos, coincidencias y tamaños desconocidos. En el inspector de un trabajo, **F8** consulta la procedencia que tenía al aceptarse, incluso si después se retiró el lote.

## Actuar sobre varias descargas

En la TUI de Descargas, pulsa **Espacio** en cada fila y **M** para revisar la lista. Las marcas siguen ahí aunque cambies la búsqueda o la página. Usa izquierda/derecha para elegir la acción, Enter para preparar y **Y** para aplicar. Arriba/abajo y RePág/AvPág permiten leer una lista larga. Esc vuelve atrás. Cada fila muestra su resultado; **X** limpia las marcas después de leerlo.

En CLI, copia los UUID y revisiones de `liquid jobs list --json`. Por ejemplo:

```text
liquid jobs control pause UUID_A@3 UUID_B@7
liquid jobs control pause UUID_A@3 UUID_B@7 --apply
```

El primer comando sólo revisa la selección localmente. El segundo envía esas mismas revisiones al daemon. Se aceptan de 1 a 32 trabajos distintos y las acciones `start`, `pause`, `resume` y `cancel`. Un resultado parcial devuelve código 1 incluso si otras filas tuvieron éxito. Si una fila cambió, usa `liquid inspect UUID` antes de decidir otra acción. Si se pierde el recibo, inspecciona todos los UUID: la desconexión no revierte lo ejecutado.

## Compartir velocidad entre descargas de una cola

`liquid queues create Videos --aggregate-rate 1048576 --active-jobs 3` permite hasta tres trabajos activos que comparten **1 MiB/s** de datos HTTP. `--rate` configura en cambio el límite individual de cada trabajo que herede esa opción. También siguen vigentes los límites globales y del host. El motor permite una ráfaga inicial de 128 KiB por cola: un archivo pequeño puede terminar inmediatamente.

Consulta el UUID y la revisión con `liquid queues list` o `liquid queues inspect UUID`. Para cambiar la tasa usa `liquid queues edit UUID --revision REV --aggregate-rate 524288`; para quitarla, usa `--aggregate-rate 0`. Un cambio confirmado alcanza a las transferencias activas de esa cola y a las siguientes. Si otra persona o interfaz cambió la revisión, inspecciona de nuevo antes de guardar.

En la TUI abre Colas con **b**, crea o edita la cola y cambia su tasa compartida. El escritorio tiene el mismo campo en el editor de Colas. No hace falta pausar los trabajos para actualizarlo. La tasa es de datos HTTP de Liquid; no predice el caudal físico de red ni garantiza un reparto idéntico entre trabajos.

## Esperar, desconectarse y leer los códigos de salida

`liquid add URL -o ARCHIVO` confirma el alta durable. Añade `--wait` para esperar el resultado y `--timeout SEGUNDOS` para limitar esa espera (de 1 segundo a 365 días). El plazo comienza una vez aceptado el trabajo. Si vence, la CLI sale con código **5**; con `--json` devuelve `wait_timeout` y el UUID. El daemon conserva el trabajo.

**Ctrl+C** en `add --wait` termina la espera sin cancelar el trabajo. En JSON se devuelve `kind: "wait_detached"` con el UUID, y la salida es 0 por la desconexión solicitada. No acredita que el archivo se haya publicado. Consulta el trabajo con `liquid inspect UUID`. En `liquid events`, Ctrl+C termina la suscripción; no añade un evento sintético al flujo NDJSON.

| Código | Significado |
| --- | --- |
| 0 | La operación solicitada tuvo éxito; el significado depende del comando (alta, consulta, desconexión o finalización). |
| 1 | Fallo de la operación; un lote con rechazos detalla el resultado por fila. |
| 2 | Argumentos inválidos. |
| 3 | Se necesita intervención; por ejemplo, `--wait` observa un trabajo retenido o pausado. |
| 4 | Daemon o protocolo no disponible. |
| 5 | Se agotó el plazo de espera. |

## Completado de comandos

Ejecuta `liquid completions <shell>` para generar el script de tu shell a partir de los mismos comandos, subcomandos y opciones que acepta esta versión de Liquid. Admite `bash`, `fish`, `zsh`, `powershell` y `elvish`. Sólo escribe el script en stdout: no modifica tu perfil de shell, no arranca el daemon y no consulta tus descargas. Los nombres de argumentos son los mismos en los diez idiomas. Al actualizar Liquid, vuelve a generar el script.

Para probar en la sesión actual:

- **Bash:** `source <(liquid completions bash)`.
- **Fish:** `liquid completions fish | source`. [Referencia de Fish](https://fishshell.com/docs/current/cmds/source.html).
- **PowerShell:** en un directorio de trabajo, guarda el resultado con `liquid completions powershell > ./liquid-completions.ps1`, revísalo y cárgalo con `. ./liquid-completions.ps1`.
- **Zsh:** guarda el resultado como `_liquid` en un directorio de funciones elegido por ti; por ejemplo, `mkdir -p ./completions && liquid completions zsh > ./completions/_liquid`. En esa terminal ejecuta `fpath=("$PWD/completions" $fpath)` y después `autoload -Uz compinit && compinit -D`. [Inicialización del completado de Zsh](https://zsh.sourceforge.io/Doc/Release/Completion-System.html#Initialization).

Prueba `liquid profile-control ` seguido de Tab: se ofrecen los subcomandos, sin pausar ni continuar nada. Para ver los argumentos de generación en inglés, usa `liquid completions --lang en --help`. Los scripts consumen stdout directamente, por lo que combinar el comando con `--json` devuelve el código 2.

Se usa la [API estática de clap_complete 4.6.11](https://github.com/clap-rs/clap/tree/clap_complete-v4.6.11/clap_complete/src/aot), compatible con el Clap 4.6.7 fijado en el workspace. No se solicitan nombres de cola, UUID de trabajos, enlaces ni credenciales para sugerir comandos.

## Registro del navegador en Linux

Coloca `liquid-native-host` junto a `liquid` o `liquid-desktop`. Para vincular el perfil `personal`, elige una carpeta de destino que ya exista y revisa las cuatro rutas del plan. Usa la huella que devuelva tu propia vista previa. El mismo flujo está disponible en Ajustes → Integración del navegador.

```sh
liquid --profile personal browser plan --intake "$HOME/Descargas"
liquid --profile personal browser apply --intake "$HOME/Descargas" --plan HUELLA_DEL_PLAN
liquid --profile personal browser status
liquid --profile personal browser review-removal
liquid --profile personal browser remove --installation-id UUID_REVISADO
```

El registro es local al usuario. La vista previa comprueba el ejecutable y las rutas antes de ofrecer la instalación. Si cambia la huella o aparece un archivo ajeno, vuelve a consultar el estado. La retirada comprueba el identificador de la instalación vinculada al perfil. Los permisos de sitios y la captura automática se configuran con una acción explícita dentro de la extensión. Estas operaciones también admiten `--json`.

## Desconexión y completado

En Unix, SIGINT, SIGTERM y SIGHUP desconectan `events`, la TUI y la espera posterior a un alta. Una espera confirmada devuelve `wait_detached` y el UUID en modo JSON. El daemon continúa la transferencia en su propio grupo de procesos. Pasado `--timeout`, la CLI sale con código 5 y el trabajo sigue disponible con `inspect`. En una terminal interactiva, la TUI restaura el teclado, el cursor y la pantalla antes de salir. Prueba con tres señales.

Para probar el completado de Elvish en la sesión actual, ejecuta `liquid completions elvish > ./liquid.elv` y después `eval (slurp < ./liquid.elv)`. Los cuatro intérpretes probados en Linux completan los comandos, los valores y las rutas según el contexto. Matriz de intérpretes.

## Resolver enlaces, descubrir recursos y descargar pistas

Pulsa **F10** en Descargas o Ajustes. Elige Proveedores, Buscar e importar enlaces o Multimedia. **Tab** recorre los campos. **Intro** abre la revisión en las operaciones que modifican datos. En un resultado, **Tab** muestra las acciones disponibles. Marca enlaces o pistas con **Espacio** y pulsa **F2** para revisar la selección. Las flechas permiten leer filas largas. **Esc** vuelve al formulario.

`liquid providers catalog` consulta el catálogo incluido en el binario y muestra escenarios por operación y plataforma. Para resolver un recurso de sesión, pasa la URL al daemon del perfil. Si hace falta autorización, la CLI con `--json` devuelve el código 3 y un resultado de interacción. La TUI permite autorizar y recuperar el formulario anterior durante cinco minutos. En la CLI, pasa el token a `providers authorize --label NOMBRE --origin ORIGEN --token-stdin` mediante una tubería privada. Para guardar futuras autorizaciones entre sesiones, desbloquea primero la bóveda con `providers unlock-vault --passphrase-stdin`.

La vista previa de una colección muestra el ID y el SHA-256 que suministra cada recurso. Para guardar en espera un recurso HTTP con referencia, repite el mismo `providers resolve` con `--save-item ID --expect-sha256 SHA --output RUTA_ABSOLUTA`. El daemon conserva la URL de descarga privada. Usa `liquid start UUID` para iniciar un trabajo guardado. Para renovar una URL vencida usa `providers renew-job --help` y proporciona el SHA-256 revisado, la revisión del trabajo y la fuente.

`liquid --json discover crawl --url URL --depth 1` muestra los candidatos numerados y el SHA-256 de la vista previa. Añade `--path-contains .pdf` para filtrar por la ruta antes de elegir. Repite la consulta con `--select 1,3 --if-preview SHA --directory RUTA_ABSOLUTA` para preparar un lote con las filas elegidas. Un cambio en el orden o en cualquiera de las URLs exige revisar la nueva vista previa. La importación de Metalink 4 acepta XML por entrada estándar con `discover import --text-stdin --directory RUTA_ABSOLUTA`. En ambos casos, `liquid links inspect UUID` permite revisar el lote antes de iniciarlo.

`liquid media components` consulta los ejecutables que el daemon puede supervisar en esa máquina. Usa `media formats --url URL` para solicitar formatos al extractor o `media inspect --url URL` para consultar las pistas de un manifiesto compatible. Por ejemplo, `media start --url URL --output /ruta/salida.mkv --tracks ID1,ID2 --max-seconds 60 --max-bytes 104857600` inicia un trabajo con límites explícitos. Los manifiestos nativos admiten una cuenta del perfil mediante `--account UUID` en `media inspect` y `media start`. `media status --id UUID` muestra estados, bytes, duración por pista, segmentos y huecos. Usa `media finish --id UUID` para cerrar una grabación en vivo con segmentos confirmados y solicitar su remux. `media read --id UUID --offset 0 --length 4096` informa de la ruta local, desplazamiento y longitud comprometidos que puede abrir otro proceso del mismo usuario. `media retire --id UUID` libera un registro inactivo y conserva el archivo publicado y los segmentos locales.
