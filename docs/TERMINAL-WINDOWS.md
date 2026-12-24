# Liquid en la terminal de Windows

Desde la carpeta portable, abre PowerShell y ejecuta `.\liquid.exe tui`. El escritorio y la terminal comparten los trabajos del mismo perfil. Si usas otro, inicia ambos con `--profile nombre`. Cerrar la terminal deja las descargas en manos del servicio local.

## Primera descarga

1. En **Descargas**, pulsa `a` y luego `F8` en **URL** para pegar desde el portapapeles de Windows. También puedes escribir la dirección HTTP o HTTPS. Si tu terminal conserva los delimitadores de pegado, puedes pegar directamente en **Descargas** cuando no haya otro borrador.
2. Pulsa `Tab` para ir al destino. Si el campo está vacío o termina en un separador, `F3` puede añadir el nombre sugerido por la URL. La sugerencia excluye la consulta y el fragmento. Revisa el destino antes de continuar.
3. Con `Tab` o `Mayús+Tab` elige **Añadir e iniciar** o **Guardar en cola** y pulsa `Enter`. La segunda opción espera a que pulses `s` para iniciar el trabajo. Si cambias las opciones de transferencia, abre `Ctrl+G` y acepta la vista previa de la cola antes de añadirlo. `F2` muestra los valores y su procedencia.
4. Consulta los detalles con `Enter`. La barra indica los bytes recibidos cuando se conoce el tamaño. El estado y los detalles distinguen el avance, la escritura duradera y la comparación con una referencia SHA-256.

## FTP y BitTorrent

Con los [auxiliares configurados](AUXILIARES-WINDOWS.md), abre la paleta con `Ctrl+P`. Para FTP busca **Descargar un archivo FTP, FTPS o SFTP**. Introduce la dirección, la ruta completa del archivo de salida y, si la tienes, su referencia SHA-256. Revisa el formulario y confirma. El recibo muestra los bytes confirmados y distingue una huella calculada de una contrastada con la referencia.

Para BitTorrent, elige **Abrir un archivo .torrent o magnet** y confirma el origen. En **Selección pendiente** pulsa `Tab` para abrir **Acciones**. Usa `Espacio` para marcar archivos. La casilla **Seleccionar todos los archivos** muestra `[-]` si has marcado solo una parte. Pulsa `F2` o elige **Revisar archivos seleccionados** con `Enter`. Comprueba el recuento, los índices y la huella de los metadatos antes de indicar un directorio nuevo y confirmar.

En ambos casos el recibo visible se actualiza solo. La lista de acciones conserva su posición mientras eliges. Si la fila no cabe en pantalla, usa las flechas `←` y `→` para leerla. Pulsa `Tab` de nuevo para volver al recibo.

### Volver al historial

En **Descargas**, pulsa `1` para abrir **FTP, FTPS y SFTP** o `2` para abrir **Descargas BitTorrent**. `F5` actualiza la lista y `Esc` vuelve a Descargas. Si la vista contiene trabajos HTTP, la barra superior muestra los accesos y recuentos de las dos categorías y mantiene la selección HTTP. Las teclas de pausa, reanudación y cancelación de la tabla siguen actuando sobre esa selección.

Si el catálogo HTTP no tiene coincidencias en la página actual, **Transferencias recientes** muestra hasta dos archivos y dos torrents, con prioridad para los activos. Las cifras junto a `1` y `2` cuentan todas las coincidencias de cada categoría. Los atajos abren sus respectivas listas completas.

Pulsa `/` para buscar por nombre o parte del identificador y `Enter` para aplicar la búsqueda. Mientras escribes, `1` y `2` se conservan como texto. Los filtros de estado también se aplican al historial. El filtro de cola incluye los archivos de esa cola. Los torrents no pertenecen a las colas HTTP. Si solo coincide una transferencia de otro protocolo, `Enter` y `c` dejan intacta cualquier selección HTTP oculta. Si falla una de las consultas, pulsa `F5` para reintentar.

## Teclas útiles

| Tecla | Acción |
| --- | --- |
| `:` o `Ctrl+P` | Abre la paleta en Descargas o Detalles. Busca por nombre o por comando, por ejemplo `media formats`. Elegir una herramienta la enfoca en su grupo. Ábrela con `Enter` para revisar sus campos. |
| `/` y `Enter` | Busca por nombre o UUID. Los filtros conservan el trabajo seleccionado. Si queda fuera de la página, pulsa `Inicio` para seleccionar la primera coincidencia. |
| `↑`, `↓`, `Inicio`, `Fin` | Recorren filas, detalles y ayuda. |
| `1` y `2` | Abren las listas de FTP, FTPS y SFTP o BitTorrent desde Descargas. |
| `Espacio` y `M` | Marca trabajos y revisa la operación múltiple. |
| `s`, `p`, `r`, `R`, `c` | Inicia, pausa, reanuda, reinicia o cancela cuando el trabajo lo permite. El reinicio desde cero y la cancelación requieren confirmación. |
| `l`, `b`, `h`, `,` | Abren Enlaces, Colas, Biblioteca y Ajustes. |
| `F4` | Cambia el idioma de la sesión desde Descargas, Detalles o la portada de Ajustes. |
| `F6`, `F7`, `F10` | Abren los controles del perfil, Automatizaciones y Herramientas. |
| `F8` | Pega en **URL** o anexa texto en **Enlaces**. En el detalle de un trabajo conserva su función de mostrar el origen. |
| `F9` | Activa o detiene la vigilancia opcional de enlaces copiados desde **Enlaces**. |
| `?`, `Esc`, `q` | Abre la ayuda, regresa o cierra el cliente. Los campos de texto reciben los caracteres escritos. |

La vista mínima funciona a **40 columnas por 14 filas**. La lista normal usa dos líneas por archivo en ese tamaño. Puedes activar la lista compacta en **Ajustes** para ver más filas con nombre, estado y avance. Con más ancho aparecen las columnas de velocidad y tiempo restante. Si la ventana se reduce por debajo del mínimo, Liquid suspende las acciones de la vista oculta hasta que recuperes espacio.

El color se adapta a la terminal. `--no-color` y la variable `NO_COLOR` conservan el foco sin depender del color. Prueba `.\liquid.exe tui --ascii` si faltan glifos o `.\liquid.exe tui --screen-reader` para redibujar las vistas al navegar y leer el progreso como porcentaje. En Windows, las etiquetas en árabe omiten marcas vocálicas opcionales para evitar desplazamientos en ConPTY. Se conservan los caracteres de los datos escritos por el usuario.

## Pegar sin depender de los delimitadores de la terminal

Si al pegar aparecen `0~`, `1~` o se activan teclas, copia el texto de nuevo y usa **F8** en Liquid. Evita el pegado normal de varias líneas en esa terminal. Una vez perdidos los delimitadores, la aplicación no puede distinguir siempre el texto de los atajos.

- **Una dirección.** En `a`, sitúate en **URL** y pulsa `F8`. Se inserta en el cursor. El límite de este campo es de 8 KiB.
- **Varias líneas.** Desde **URL** se abre **Enlaces** para revisar la captura. Se conserva el formulario original. Si ya había otra captura, vuelve a **Enlaces** con `l` y usa `F8` en la lista o en el campo de enlaces para anexar texto al final. El límite total es de 64 KiB en UTF-8.
- **Sin portapapeles local.** En **Enlaces**, pulsa `f` para importar un archivo de texto UTF-8. También funciona cuando la sesión indica SSH o el productor ha protegido el contenido del portapapeles.

`F8` solicita una sola lectura local. No activa la vigilancia de `F9`, no guarda el borrador en el servicio ni inicia descargas. Si cambias de campo durante la lectura, se descarta la respuesta. También se rechazan los datos que cambien durante la lectura, los controles salvo los saltos de línea y el contenido marcado para excluirlo de la vigilancia. El cliente no lee el portapapeles de Windows cuando detecta `SSH_CONNECTION`, `SSH_TTY` o `SSH_CLIENT`.

## Comprobación reproducible

Ejecuta estos pasos desde el repositorio en PowerShell. Los binarios de prueba y los informes privados quedan fuera de la copia de trabajo. Los módulos de Node se usan solo para las pruebas. Necesitas el entorno de [compilación de Windows](../README.md#compilar-en-windows), Node.js y, para la sonda, Python.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'LiquidBuild\target'
.\scripts\cargo.ps1 -CargoArguments @('build','--locked','-p','liquid-cli','-p','liquid-daemon')
.\scripts\cargo.ps1 -CargoArguments @('test','--locked','-p','liquid-cli')
.\scripts\cargo.ps1 -CargoArguments @('test','--locked','-p','liquid-protocol','--features','clipboard-watch','clipboard::')
.\scripts\cargo.ps1 -CargoArguments @('clippy','--locked','-p','liquid-cli','--all-targets','--','-D','warnings')

$qa = Join-Path $env:TEMP ('Liquid-pty-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $qa | Out-Null
npm install --prefix $qa --ignore-scripts --no-save --no-package-lock 'node-pty@1.1.0' '@xterm/headless@6.0.0' '@xterm/addon-unicode11@0.9.0'
$env:NODE_PATH = Join-Path $qa 'node_modules'
$env:LIQUID_TUI_QA_ROOT = Join-Path $qa 'runs'
$cli = Join-Path $env:CARGO_TARGET_DIR 'debug\liquid.exe'
node scripts/tui-smoke.mjs $cli
node scripts/tui-smoke.mjs $cli --conpty-dll
node scripts/tui-smoke.mjs $cli --locales
node scripts/tui-smoke.mjs $cli --input
node scripts/tui-smoke.mjs $cli --input --conpty-dll
node scripts/tui-smoke.mjs $cli --fragmented --conpty-dll
node scripts/tui-smoke.mjs $cli --fragmented
```

Para comprobar las transferencias, ejecuta `node scripts/fixture.mjs 48761` en otra consola en el repositorio. Cuando el servidor local esté listo, vuelve a la primera consola.

```powershell
$env:LIQUID_FIXTURE_PORT = '48761'
node scripts/tui-smoke.mjs $cli --held
node scripts/tui-smoke.mjs $cli --transfer
node scripts/tui-smoke.mjs $cli --checksum
node scripts/tui-smoke.mjs $cli --f2
node scripts/tui-smoke.mjs $cli --f3
node scripts/tui-smoke.mjs $cli --appearance
node scripts/tui-smoke.mjs $cli --latency
node scripts/tui-smoke.mjs $cli --source
node scripts/tui-smoke.mjs $cli --batch
node scripts/tui-smoke.mjs $cli --import
```

Detén el servidor con `Ctrl+C` en su consola. Cada ejecución privada usa un perfil separado y escribe sus resultados en `$env:LIQUID_TUI_QA_ROOT`. Al terminar, puedes retirar la carpeta temporal indicada por `$qa`. El modo opcional `--shared` usa el perfil compartido de integración y queda fuera de estas instrucciones.

## Comprobar los protocolos opcionales

Configura los [auxiliares de Windows](AUXILIARES-WINDOWS.md) en la sesión de prueba. Lanza cada comprobación con el directorio de su componente y los binarios del mismo perfil de compilación.

```powershell
node scripts/tui-smoke.mjs $cli --files-tools
node scripts/tui-smoke.mjs $cli --torrent-tools
```

El primer caso exige que curl declare FTP, FTPS y SFTP y que el daemon pueda publicar el archivo con seguridad. El segundo muestra la versión de libtorrent y la huella del módulo. Cada caso abre la paleta en la TUI, selecciona la operación, la envía, comprueba el resultado, vuelve al catálogo y verifica que el perfil siga sin trabajos. En ConPTY del sistema pasaron 26 comprobaciones por sesión, incluidas navegación compacta y restauración de consola. Los ensayos de transferencia cubren también el camino de los datos desde la CLI.

### Descargar de principio a fin desde la terminal

Usa el mismo `$qa`, la pareja de binarios y los auxiliares verificados de curl y libtorrent. Estas dos pruebas usan Python 3.12 x64 y arrancan sus propias fuentes locales. Los paquetes de ensayo se instalan solo en la carpeta temporal. `LIQUID_TUI_TEST_PYTHON` indica el intérprete del ensayo. El servicio sigue comprobando las huellas de sus propios auxiliares.

```powershell
$env:LIQUID_TUI_TEST_PYTHON = $env:LIQUID_WINDOWS_PYTHON
$pyTests = Join-Path $qa 'python'
& $env:LIQUID_TUI_TEST_PYTHON -m pip install --no-cache-dir --target $pyTests 'pyftpdlib==2.1.0' 'paramiko==3.5.1' 'pyOpenSSL==26.5.1'
if ($LASTEXITCODE) { throw 'No se pudieron instalar los paquetes de prueba' }
$env:PYTHONPATH = "$pyTests;$env:LIQUID_WINDOWS_SIDECAR_DIR"
node scripts/tui-smoke.mjs $cli --ftp-transfer
if ($LASTEXITCODE) { throw 'Falló el recorrido FTP' }
node scripts/tui-smoke.mjs $cli --torrent-transfer
if ($LASTEXITCODE) { throw 'Falló el recorrido BitTorrent' }
```

El [controlador de pruebas](../scripts/tui-protocol-fixture.py) sirve datos deterministas en `127.0.0.1` y se apaga al cerrar la tubería de control o al llegar a 90 segundos. Cada sesión abre la paleta, rellena los campos con el teclado y confirma. Desde la última confirmación hasta el estado final la prueba solo observa la pantalla. Exige que el mismo trabajo muestre un avance intermedio y después verifica el contenido publicado byte a byte y por SHA-256. Las capturas `progress` y `completed` quedan en el informe temporal.

FTP usa inicio anónimo y una referencia conocida. BitTorrent usa un torrent híbrido v1 y v2, sin rastreadores, con un único par local. El ensayo marca `keep.bin` a 40 × 14, revisa su índice y la huella de los metadatos, comprueba que `skip.bin` tiene cero bytes recibidos y confirma que no se publicó.

Al terminar la descarga, cada recorrido comprueba que el historial conserva el nombre y el estado sin crear trabajos HTTP. También abre la lista del protocolo a 40 × 14, comprueba el identificador tras ampliar la pantalla y prueba una búsqueda con dígitos. Por último añade una única entrada HTTP guardada con `--hold`, vuelve a abrir la lista del protocolo y busca la transferencia por nombre. Comprueba que la entrada HTTP oculta no recibe órdenes y sigue en espera al quitar el filtro.

### Diagnóstico desde el escritorio

El mismo servicio puede atender la ventana de prueba de GPUI. Usa una sesión nueva de PowerShell para no mezclar perfiles y conserva la configuración de auxiliares de la prueba anterior. Selecciona `files` o `torrents` y repite con el directorio de auxiliares correspondiente. El siguiente ejemplo utiliza los binarios de desarrollo y deja el perfil bajo la carpeta temporal de pruebas.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'LiquidBuild\target'
$cli = Join-Path $env:CARGO_TARGET_DIR 'debug\liquid.exe'
$env:LIQUID_DATA_DIR = Join-Path $env:TEMP ('Liquid-gpui-' + [guid]::NewGuid())
$env:LIQUID_PROTOCOL_QA = 'files'
$env:LIQUID_DROP_QA_PROFILE = 'drop-qa-' + [guid]::NewGuid().ToString('N')
$name = $env:LIQUID_DROP_QA_PROFILE
try {
    & $cli --profile $name --json jobs list
    if ($LASTEXITCODE) { throw 'El servicio no pudo iniciar' }
    .\scripts\cargo.ps1 -CargoArguments @(
        'test','--locked','-p','liquid-desktop','--bin','liquid-desktop',
        '--features','headless-drop-tests',
        'native_protocol_capabilities_reach_the_painted_window','--','--ignored'
    )
    if ($LASTEXITCODE) { throw 'Falló el diagnóstico desde GPUI' }
    $jobs = & $cli --profile $name --json jobs list | ConvertFrom-Json
    if ($LASTEXITCODE -or $jobs.reply.data.total -ne 0) { throw 'Revisar el perfil de prueba' }
} finally {
    & $cli --profile $name daemon-stop
    Write-Output $env:LIQUID_DATA_DIR
}
```

Comprueba que se ejecutó una prueba y que el servicio se detuvo antes de retirar la carpeta temporal indicada. El ensayo abre el grupo y la operación mediante controles de GPUI y comprueba que la respuesta del auxiliar real queda visible en el árbol de accesibilidad. Usa el renderizador de pruebas de GPUI. La interacción con una ventana nativa se evalúa por separado.

### Cierre durante una transferencia

La prueba de cierre levanta su propio servidor en la interfaz local. Usa otra sesión de PowerShell sin variables de pruebas anteriores y los binarios de desarrollo de esta misma revisión. Requiere Node.js con `node:sqlite`.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'LiquidBuild\target'
$env:LIQUID_DROP_QA_ROOT = Join-Path $env:TEMP ('Liquid-cierre-' + [guid]::NewGuid())
.\scripts\cargo.ps1 -CargoArguments @('build','--locked','-p','liquid-cli','-p','liquid-daemon')
$messages = .\scripts\cargo.ps1 -CargoArguments @(
    'test','--locked','-p','liquid-desktop','--bin','liquid-desktop',
    '--features','headless-drop-tests','--no-run','--message-format=json'
)
if ($LASTEXITCODE) { throw 'No se compiló la prueba' }
$test = $messages | ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.target.name -eq 'liquid-desktop' -and $_.profile.test -and $_.executable } |
    Select-Object -ExpandProperty executable -Last 1
node scripts/drop-live-smoke.mjs $test (Get-FileHash -LiteralPath $test -Algorithm SHA256).Hash
```

El proceso ejecuta el arrastre con una oferta de prueba, cambia la densidad en GPUI y elige **Recordar y cerrar**. Comprueba por CLI que hay exactamente un trabajo, que continúa activo y que el servicio conserva los dos ajustes. Después pausa, reanuda y compara todo el archivo. El informe privado queda en la ruta impresa. Contrato de preferencias

## Resultados y límites

Se verificó en Windows x64 10.0.26300 con Node.js 26.13.0, `node-pty` 1.1.0 y `@xterm/headless` 6.0.0. La prueba de la CLI ejecutó 314 casos. Se recorrieron los diez idiomas a 40×14. Las transferencias usaron un servidor de bucle local y datos deterministas. Los recuentos siguientes corresponden a comprobaciones de la TUI con procesos reales.

| Modo | Comprobaciones superadas | Qué cubrió |
| --- | ---: | --- |
| `--locales` | 25 | Seis secciones, foco de Ajustes y atajos de pegado en Añadir y Enlaces en diez idiomas a 40 × 14 |
| `--files-tools` y `--torrent-tools` | 26 por sesión | El servicio devolvió las capacidades reales y se conservó la cola vacía |
| `--ftp-transfer` | 27 | Descarga anónima de 4 194 304 bytes, avance automático, referencia SHA-256, historial y búsqueda por nombre |
| `--torrent-transfer` | 31 | Metadatos, selección de uno de dos archivos, publicación de los 2 097 523 bytes elegidos e historial con filtros |
| `--latency` | 15 | Medición de 60 cambios de texto y foco en tres condiciones |
| `--input` | 16 por backend | Escritura literal, `F8` en una sesión marcada SSH, pegado de texto Unicode y multilínea dividido entre escrituras con delimitadores íntegros, borradores y restauración. |
| Normal | 24 por backend | Teclado, ayuda, cambio de idioma, sugerencia de nombre, pegado Unicode, exceso de tamaño, cambios de tamaño y restauración de pantalla, cursor y entrada |
| `--held` | 66 | Guardado, reinicio del servicio, arranque explícito y cancelación |
| `--transfer` | 16 | Cancelación con progreso duradero y otra descarga validada byte a byte |
| `--checksum` | 39 | Referencias SHA-256 correctas e incorrectas |
| `--f2` | 29 | Pausa, reanudación, reinicio desde cero e intervención desde la CLI |
| `--f3` | 52 | Límites del perfil, conflictos de edición, opciones por trabajo, vista previa de la cola y enlaces alternativos |
| `--appearance` | 52 | Lista compacta, conflicto de revisión, cierre confirmado y preferencias tras reiniciar el servicio. El número de consultas puede variar. |
| `--source` | 41 | Cambio de enlace y revalidación antes de reanudar |
| `--batch` | 135 | Duplicados, selección, revisión por paquetes, resultados parciales y conservación de los trabajos al retirar la lista |
| `--import` | 106 | Importación UTF-8, nombres Unicode, anexar, reemplazar y rechazar archivos sin alterar la captura previa |

El registro de las mediciones de IPC 30 incluye los tiempos individuales en milisegundos. El cronómetro se inicia justo antes de enviar la entrada y se detiene cuando el emulador ha procesado tanto el texto nuevo como el cambio de foco. El objetivo de PERF-06 para este recorrido es un percentil 95 inferior a 50 ms.

| Terminal y carga | Muestras | Mediana | Percentil 95 | Máximo |
| --- | ---: | ---: | ---: | ---: |
| 80 × 24 en reposo | 20 | 31,98 ms | 32,53 ms | 32,66 ms |
| 80 × 24 con descarga | 20 | 31,99 ms | 32,41 ms | 35,02 ms |
| 40 × 14 con descarga | 20 | 31,76 ms | 32,13 ms | 32,39 ms |

El contador de bytes recibidos avanzó en los dos tramos con carga. Las muestras incluyen el transporte de ConPTY y el procesamiento de `@xterm/headless`. La presentación en pantalla física y la latencia de órdenes del daemon quedan fuera de esta medición.

### Qué prueba cada recorrido de entrada

`--input` ejecutó la TUI real con `node-pty` y comprobó que un texto con `é界💧` y los caracteres literales `0~` y `1~` se conserva al cambiar de pantalla. Se usó `@xterm/addon-unicode11` 0.9.0 solo en este recorrido para que el emulador cuente dos celdas para 💧, igual que ConPTY y Ratatui. También se enviaron teclas de navegación y varias líneas con `q` y `c` entre delimitadores íntegros. No se crearon trabajos ni lotes.

El guion usa una variable SSH sintética y comprueba que `F8` muestre el rechazo de la lectura sin alterar el texto. El adaptador verifica esa variable antes de acceder al portapapeles. Las pruebas de Rust utilizan muestras sintéticas en el adaptador y al entregar el resultado del trabajador a la TUI. Comprueban los límites, el cambio de contenido, una lectura tardía, el cambio de foco, el borrador anterior y la ausencia de envío al servicio. **No se verificó una lectura positiva del portapapeles real de Windows.** El sistema impidió crear una [estación de ventanas aislada](https://learn.microsoft.com/en-us/windows/win32/winstation/window-stations) para la prueba. No se abrió el portapapeles interactivo.

**`--fragmented` sigue fallando con el ConPTY integrado de este equipo.** La sonda de registros realizó 21 casos por backend mediante [ReadConsoleInputW](https://learn.microsoft.com/en-us/windows/console/readconsoleinput), sin iniciar Liquid. Comprobó la restauración de los modos de entrada y salida en cada caso. Al dividir los delimitadores entre dos escrituras separadas por 50 ms, estos fueron los resultados de las pulsaciones con texto. Las posiciones cuentan desde `ESC`, incluido.

| Posición del corte en ambos delimitadores | ConPTY del sistema 10.0.26300 | ConPTY 1.23.251008001 de `node-pty` |
| --- | --- | --- |
| 1 y 2 | Secuencias completas | Secuencias completas |
| 3 | `00~Qé界01~` | Secuencias completas |
| 4 | `0~Qé界1~` | Secuencias completas |
| 5 | `~Qé界~` | Secuencias completas |

En el corte 4, cambiar el prefijo `ESC[20` por `ESC[30` produjo los mismos campos de pulsación y liberación, incluso con varias líneas. El texto escrito literalmente conserva esos sufijos y puede tener otras liberaciones de tecla. Liquid evita inferir la secuencia original o recortar los caracteres. Este comportamiento del host se relaciona con [Microsoft Terminal #4037](https://github.com/microsoft/terminal/issues/4037).

El recorrido estricto compara el campo completo y devuelve un error ante cualquier diferencia. El mismo guion con `--fragmented --conpty-dll` pasó las 15 comprobaciones. Esta opción utiliza únicamente el backend de comparación incluido en `node-pty`. Liquid no necesita esa DLL.

```powershell
$python = (Get-Command python.exe).Source
node scripts/conpty-records-probe.mjs $python
node scripts/conpty-records-probe.mjs $python --conpty-dll
```

La opción voluntaria `--screen-reader` también se recorrió en una pseudoconsola. Los resultados se limitan al host probado. Consulta las decisiones sobre entrada de terminal para conocer el tratamiento de Unicode y los límites de ConPTY.
