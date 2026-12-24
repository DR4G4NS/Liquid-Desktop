# Empezar con Liquid

## Una descarga compartida por las dos interfaces

Arranca el escritorio con `liquid-desktop --profile personal` y, en una terminal, ejecuta `liquid --profile personal tui`. El nombre del perfil vincula ambos clientes a la misma cola. Las operaciones siguen ejecutándose cuando cierras una ventana o sales de la TUI. La CLI permite consultar el perfil desde otra terminal con `liquid --profile personal jobs list`. [Windows portable](PORTABLE.md) · [Compilar en Linux](../README.md#compilar-y-ejecutar-en-linux) · [Guía de terminal](CLI.md)

1. En **Descargas**, pega un enlace en el campo de inicio y pulsa `Enter` para revisar el destino. También puedes pulsar **Pegar enlace**, usar `Ctrl+N` o pegar con `Ctrl+V` desde la lista. Liquid conserva los borradores. Si pegas varias líneas, se abren en **Enlaces** para revisarlas juntas.
2. Usa un enlace público a un archivo. Se comprobaron MediaFire, MEGA, Google Drive, Dropbox, Pixeldrain, GitHub, Internet Archive, OneDrive y SharePoint. En MEGA incluye la parte que sigue a `#` y trátala como una contraseña. En **Opciones** puedes cambiar la cola o añadir el SHA-256 publicado por el proveedor.
3. Pulsa **Descargar** y confirma dónde guardarlo. Con **Elegir…** puedes revisar el nombre y la carpeta antes de empezar. **Guardar en cola** lo deja en espera hasta que elijas **Iniciar**. En la terminal pulsa `a` y usa `F3` en el destino vacío o tras un separador de carpeta. En MEGA, OneDrive, SharePoint y 1fichier, **Elegir…** o `F3` pueden consultar el nombre original. También puedes escribirlo tú.
4. Selecciona el trabajo en cualquiera de los clientes y pulsa `Enter` para ver los detalles. Con `p` lo pausas y con `r` lo reanudas. **Pausado** confirma que el servicio terminó las escrituras pendientes. Al reanudar, comprueba el archivo parcial y la identidad del recurso. Integridad y recuperación

**GoFile** requiere el enlace directo del archivo. Si tienes una página `/d/`, ábrela en el navegador y copia el enlace de descarga del archivo que quieras guardar.

**1fichier** puede pedir una espera corta. Liquid espera hasta dos minutos y puedes cancelar en cualquier momento. Si ya descargaste otro archivo y el servicio indica una espera mayor, vuelve a intentarlo cuando finalice.

El botón de carpeta de una descarga completa muestra el archivo en el explorador. Pulsa sobre la fila para ver más acciones. **Más** reúne torrents, transferencias de archivos, multimedia y búsqueda de enlaces. Si un servicio exige iniciar sesión, resolver un captcha o confirmar un aviso, revisa el enlace en tu navegador. Servicios comprobados

**Elegir un archivo de una colección.** Pega una página pública de Internet Archive (`/details/…`) o una versión de GitHub (`/releases/tag/…` o `/releases/latest`) sin parámetros. En **Nueva descarga**, elige **Resolver enlace**. En el campo de enlace de la TUI, pulsa `Enter`. Verás **Colección** y la dirección que se consultará. Revisa la dirección y confirma la consulta. Selecciona el archivo, indica el destino y revisa la descarga. En la TUI, `Tab` abre las acciones sobre los resultados.

Consulta el **Catálogo de compatibilidad** en **Enlaces → Proveedores y cuentas**, o pulsa `F10` en la lista de la terminal y elige **Proveedores y cuentas**. El catálogo distingue las pruebas de archivos públicos en Windows de las pruebas locales y los servicios que faltan por comprobar.

Para buscar una acción, usa `Ctrl+K` o `Ctrl+P` en el escritorio y `:` o `Ctrl+P` en la TUI. La barra lateral se contrae al reducir la ventana. Los iconos conservan sus nombres accesibles. Para cambiar de idioma, usa el selector lateral o pulsa `F4` en la lista de la terminal. [Atajos en ambas interfaces](PARIDAD.md#accesos-habituales)

En un perfil sin descargas, el acceso **Integración del navegador** abre la pantalla de revisión. Conectar el navegador es opcional. El servicio local solo configura la asociación cuando aceptas el plan de instalación. [Extensión y permisos](../apps/browser-extension/README.md)

En **Ajustes → Apariencia** puedes activar **Lista compacta** para ver más archivos. Por defecto se pide confirmación al cerrar con transferencias activas. **Recordar y cerrar** guarda tu elección para este perfil y espera a que el servicio la confirme. Para volver a ver el aviso, activa **Preguntar al cerrar con transferencias activas** en Ajustes. Estos dos cambios se comparten con la terminal.

Desde la CLI, sustituye la URL y la ruta por las tuyas. El primer comando guarda la descarga y devuelve un UUID. Usa ese identificador en los siguientes comandos.

```sh
liquid --profile personal add https://example.org/archivo --output ./archivo --hold
liquid --profile personal start UUID
liquid --profile personal inspect UUID
```

La CLI ofrece ayuda desde cualquier grupo, por ejemplo `liquid providers resolve --help`. Con `--json`, los programas pueden leer los recibos y estados del daemon. Un plazo de espera vencido tiene código 5 y deja el trabajo en el perfil. `liquid events --help` describe la lectura incremental de cambios. [Comandos y códigos de salida](CLI.md)

## Consultar archivos y torrents

En **Descargas**, abre **FTP, FTPS y SFTP** o **Descargas BitTorrent**. Si ya tienes descargas, el contador de cada categoría abre su historial. Usa `Ctrl+F`, escribe parte del nombre o identificador y pulsa `Enter`. Cuando el filtro deja la tabla HTTP vacía, **Transferencias recientes** muestra hasta dos coincidencias de cada categoría. Abre una fila para ver su avance, la comprobación de integridad o los archivos elegidos. `Esc` vuelve a la lista anterior. **Quitar filtros** recupera la vista completa.

En un torrent, desmarca los archivos que no quieras descargar. Pulsa **Revisar archivos seleccionados**, comprueba el recuento y elige un directorio de destino nuevo. En FTP conviene añadir la huella de referencia si la tienes. El detalle se actualiza mientras avanza la transferencia. Para consultar los identificadores y el diagnóstico del servicio, abre **Información técnica**.

En la TUI, `1` abre los archivos y `2` los torrents. Para buscar, usa `/` y confirma con `Enter`. [Atajos de la terminal](TERMINAL-WINDOWS.md#volver-al-historial) · [Componentes opcionales en Windows](AUXILIARES-WINDOWS.md)

## Elegir una operación

| Quiero | Dónde ir |
| --- | --- |
| Revisar varios enlaces o un Metalink antes de descargar | Enlaces permite detectar duplicados, seleccionar candidatos y formar paquetes. [Lotes](CLI.md#agrupar-filas-de-un-lote) · Descubrimiento |
| Repartir velocidad y prioridad | Colas y Ajustes permiten gestionar presupuestos, prioridades y perfiles. El modo automático mide si otro flujo mejora el caudal. Uso cotidiano |
| Elegir un archivo de un torrent o descargar por SFTP | En Descargas, abre los protocolos y revisa capacidades, identidad del servidor y archivos seleccionados. Protocolos e interfaces |
| Renovar un enlace caducado o elegir pistas de vídeo | Proveedores permite elegir cuenta y renovar el recurso. Multimedia muestra las pistas y los auxiliares disponibles. Proveedores · Pistas y captura |
| Subir, extraer o avisar al terminar | En Automatizaciones, revisa los filtros y etapas antes de guardar la regla. Un comando externo interrumpido puede requerir decidir si se repite. Etapas recuperables |
| Compartir un archivo con otro equipo | En Biblioteca, revisa la identidad del receptor, los archivos y el plazo. Puedes retirar el permiso después. Los enlaces de almacenamiento se gestionan en el destino configurado. Equipos · Destinos |

## Si una operación se detiene

Comprueba el estado del trabajo, el espacio libre en el destino y si el perfil está pausado por un horario o un volumen requerido. Ante una referencia SHA-256 incorrecta, verifica primero que corresponde al archivo y a la versión que elegiste. Para una herramienta externa, consulta el diagnóstico del backend en la misma pantalla o usa `liquid files capabilities`, `liquid torrents capabilities` o `liquid media components`. La matriz distingue los escenarios comprobados y sus dependencias. Compatibilidad · Sistemas y terminales

En Debian, una descarga iniciada con `liquid add` continuó tras cerrar la sesión de terminal con la política `KillUserProcesses=no`. Al iniciar sesión de nuevo, el cliente encontró el mismo trabajo en el perfil predeterminado. Si tu configuración detiene el daemon al salir, abre el mismo perfil y usa **Reanudar** si figura como interrumpido. También puedes ejecutar `liquid --profile personal resume UUID` con el nombre de tu perfil. En el ensayo con un daemon supervisado por `systemd --user`, Liquid recuperó los 4 MiB ya guardados. Arranque habitual y segundo inicio · Pruebas con el gestor de usuario

El historial y las estadísticas se guardan en el perfil. En Automatizaciones puedes exportar un informe local o borrar sus agregados. Comprueba siempre el contenido de cualquier archivo que decidas compartir para diagnosticar un fallo. Datos y retención · Comunicar una regresión

## Comprobar una instalación solicitada para otra plataforma

El control nativo crea un perfil temporal, pausa una descarga de loopback y reinicia el daemon. Exige el mismo checkpoint, una petición condicional desde el offset correcto, el SHA-256 de los 4.194.317 bytes publicados y el rechazo de una referencia incorrecta. En Windows sustituye `liquid` por `liquid.exe`. Conserva el JSON con el identificador del build utilizado. [Guion](../scripts/qa-f10-native-recovery.py) · Tareas de accesibilidad y hardware por plataforma

```sh
python3 scripts/qa-f10-native-recovery.py --cli target/debug/liquid --report native-recovery.json
```

El repositorio incluye un workflow manual para construir y ejecutar esta comprobación en Windows y Linux. Cada ejecución registra el compilador, su target, la revisión, los hashes y las observaciones del daemon. La matriz detalla las pruebas que requieren hardware físico y una instalación limpia. Workflow manual · Matriz
