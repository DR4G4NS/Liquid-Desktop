# Liquid Link Review

Desde el botón Liquid del navegador se puede preparar un lote de enlaces HTTP(S) en un perfil de Liquid. Pega un enlace por línea y pulsa **Preparar en Liquid**. Tras el recibo, abre **Enlaces** en GPUI o en la TUI para revisar, aceptar e iniciar los trabajos.

También puedes pulsar con el botón derecho sobre un enlace y elegir **Descargar con Liquid…**. El navegador abre una pestaña de revisión con el enlace en un campo editable. Sólo **Preparar en Liquid** guarda el borrador en el daemon. Si la revisión caduca, vuelve al enlace original y usa su menú de nuevo.

Para elegir varios enlaces, abre el botón Liquid sobre una página HTTP(S) pública y pulsa **Elegir enlaces de esta página**. Marca los que quieres y pulsa **Añadir la selección al editor**. Puedes revisar o editar el texto antes de preparar el lote. El selector lee direcciones del documento principal y muestra los conteos de enlaces repetidos y omitidos. Las páginas de acceso reconocidas quedan excluidas. Alcance y límites.

El estado pendiente se guarda en el perfil del navegador antes de enviar los enlaces. Si un enlace contiene una URL firmada, ese texto privado permanece en el almacenamiento local hasta la confirmación. El recibo durable sustituye las URLs por los identificadores y conteos. **Reintentar la misma captura** conserva su identificador y destino originales. Un conflicto requiere reconciliación en Liquid. Un registro retirado permite un cierre local explícito. La extensión excluye ventanas privadas.

## Captura automática

Abre **Configurar captura automática**, escribe un origen con su esquema y puerto y pulsa **Revisar regla**. Comprueba el sitio y las rutas excluidas. Pulsa **Permitir captura automática** para que el navegador solicite el acceso que falte para ese sitio y sus descargas. Chromium declara la API webRequest al instalar la extensión. El acceso de sitio sigue siendo opcional. Para cambiar de origen, desactiva la regla actual. Los permisos que ya habías concedido por tu cuenta se conservan. Las ventanas privadas quedan excluidas. Revisión y retirada de permisos.

La regla considera adjuntos públicos de una página del mismo origen cuando el servidor proporciona ETag fuerte, tamaño, SHA-256 y rangos. Liquid confirma la oferta, comprueba el acceso anónimo y conserva el original pausado mientras verifica el archivo. En caso de respuesta perdida, vuelve a conectar el perfil original de Liquid para consultar el ticket o usa **Continuar en el navegador** para solicitar la liberación. Los recursos de sesión, POST y descargas sin prueba suficiente continúan en el navegador. Flujo, requisitos del servidor y cobertura de pruebas.

## Idiomas y lectura

El menú del enlace, la revisión y los ajustes de captura automática siguen el [idioma de la interfaz del navegador](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/API/i18n/getUILanguage). Hay textos en español, inglés, portugués de Brasil, francés, alemán, italiano, japonés, coreano, chino simplificado y árabe. Las variantes regionales comparten catálogo. Un idioma sin traducción y el chino tradicional usan inglés.

Al abrir un panel se vuelve a leer el idioma. Si el navegador notifica un [cambio de idioma](https://developer.mozilla.org/en-US/docs/Web/API/Window/languagechange_event), se actualizan los textos sin perder el editor, la selección ni una revisión de permisos en curso. El título del menú también se actualiza al iniciar el navegador mediante [contextMenus de Chromium](https://developer.chrome.com/docs/extensions/reference/api/contextMenus) o [menus de Firefox](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/API/menus/update). Si el navegador exige reiniciar para aplicar el nuevo idioma, reinícialo y vuelve a abrir Liquid.

En árabe, el panel se lee de derecha a izquierda. Las URL, rutas e identificadores se muestran de izquierda a derecha. El panel inserta texto literal, aísla los valores interpolados y adapta las cifras al idioma. Cambiar el idioma conserva la regla de acceso y exige la misma confirmación explícita antes de solicitar permisos.

## Paquetes de desarrollo

Desde este directorio, usa Node para crear un directorio de salida nuevo.

```sh
node build.cjs firefox /tmp/liquid-firefox-addon
node build.cjs chromium /tmp/liquid-chromium-addon
node --test test/*.test.cjs
```

El ensamblado escribe los textos en UTF-8 con finales de línea LF y extrae los iconos PNG sin recodificarlos. Las pruebas de Node comparan paquetes creados desde fuentes LF y CRLF. También comprueban el contenido de los diez catálogos, los controles, los cambios de idioma durante la selección y la revisión de permisos, y el arranque de los scripts con servicios del navegador simulados. Estas pruebas no miden el diseño visual ni sustituyen una revisión lingüística o de accesibilidad. En navegadores instalados, conviene revisar el panel estrecho al 200 % de zoom, recorrerlo con teclado y confirmar la dirección de las URL en árabe.

El manifiesto Firefox fija el ID de complemento y registra scripts de fondo. El manifiesto Chromium fija su clave pública de desarrollo y registra un service worker. El preparador del host debe usar las identidades de [development-identity.json](development-identity.json) al crear las listas de extensiones autorizadas de un perfil de laboratorio. Para consultar el protocolo y la cobertura probada, véase ADR0069.

## Contrato con el host

Al preparar enlaces, la extensión revisa el identificador del perfil vinculado, las capacidades y los límites de cada respuesta `hello`. El protocolo de captura manual v1 admite los hosts revisados con IPC 24, 25, 28, 29 y 30. El host y el servicio local deben compartir versión IPC. Una versión desconocida o una respuesta que cambie los límites detienen la solicitud antes de guardar enlaces. La captura automática negocia su propio protocolo v2.

La [prueba de integración](../../scripts/qa-extension-native.cjs) usa los dos paquetes creados por `build.cjs`, el controlador de cada captura y el bucle de mensajes del host de Rust sobre tuberías reales. Crea un perfil temporal por navegador y un origen HTTP en el equipo. En Windows comprueba el cifrado y la lectura del vínculo con DPAPI en memoria. No modifica el registro.

Para repetirla en Windows, abre PowerShell en la raíz del repositorio y usa el [entorno de compilación de Windows](../../README.md#compilar-en-windows).

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'LiquidBuild\target'
.\scripts\cargo.ps1 -CargoArguments @(
    'build','--locked','-p','liquid-cli','-p','liquid-daemon','-p','liquid-native-host'
)
if ($LASTEXITCODE) { throw 'Falló la compilación' }
$artifacts = .\scripts\cargo.ps1 -CargoArguments @(
    'test','--locked','-p','liquid-native-host','--lib','--no-run','--message-format=json'
)
if ($LASTEXITCODE) { throw 'Falló la compilación de la prueba' }
$hostTest = $artifacts | Where-Object { $_ -like '{*' } | ConvertFrom-Json |
    Where-Object { $_.profile.test -and $_.target.name -eq 'liquid_native_host' -and $_.executable }
node scripts/qa-extension-native.cjs (Join-Path $env:CARGO_TARGET_DIR 'debug') $hostTest.executable
```

El primer recorrido pierde deliberadamente el acuse de un lote con dos enlaces. Al reintentar, debe recuperar el mismo lote sin iniciar trabajos. El segundo libera una oferta antes de empezar, comprueba una solicitud anónima por rango y transfiere un archivo con SHA-256. El almacenamiento de la extensión y la confirmación de pausa del navegador se simulan únicamente en la prueba. Para validar la instalación, los permisos, la pausa real y la recuperación del original hay que repetir los recorridos en navegadores instalados.
