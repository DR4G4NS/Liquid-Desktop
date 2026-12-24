# Componentes opcionales en Windows x64

Liquid descarga por HTTP y HTTPS con su propio motor. El ZIP no incluye los programas de terceros descritos aquí. Instala únicamente los que necesites y conserva sus licencias. Liquid no los descarga al iniciar.

## Qué necesitas

| Función | Componente y configuración |
| --- | --- |
| FTP y FTPS | Liquid comprueba los protocolos de `curl.exe` de Windows en `System32`. |
| SFTP | Requiere una compilación de curl con soporte para SFTP y comprobación de la clave del servidor. Coloca `curl.exe` y sus bibliotecas en el directorio de auxiliares y define `LIQUID_WINDOWS_CURL_SHA256`. |
| Combinar y comprobar pistas multimedia | Coloca `ffmpeg.exe` y `ffprobe.exe` en el directorio de auxiliares. Define `LIQUID_WINDOWS_FFMPEG_SHA256` y `LIQUID_WINDOWS_FFPROBE_SHA256` por separado. |
| Resolver enlaces multimedia compatibles | Usa `yt-dlp.exe` para Windows x64 de [yt-dlp 2026.12.06](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.06). Liquid ya conoce el SHA-256 de esta versión. |
| Extraer archivos | Requiere una instalación de confianza de CPython 3.12 x64 y el componente de Windows `System32\archiveint.dll`. Define `LIQUID_WINDOWS_PYTHON` con la ruta absoluta a `python.exe` y `LIQUID_WINDOWS_PYTHON_SHA256` con su huella. |
| BitTorrent | Requiere el mismo Python y [libtorrent 2.1.3](https://pypi.org/project/libtorrent/2.1.3/) para CPython 3.12 Windows x64. El módulo debe estar en `libtorrent\__init__.cp312-win_amd64.pyd` dentro del directorio de auxiliares. Liquid comprueba la huella del módulo. |

## Cómo configurarlos

1. Usa una carpeta de confianza, protegida contra cambios de otros usuarios. Por defecto Liquid busca los auxiliares en `C:\Program Files\Liquid\sidecars` si Windows está instalado en C. Para elegir otra carpeta, define `LIQUID_WINDOWS_SIDECAR_DIR` con su ruta absoluta. Evita vínculos, uniones y carpetas sincronizadas.
2. Verifica cada descarga con las firmas o sumas del proveedor. El SHA-256 configurado corresponde al **ejecutable extraído** y consta de 64 caracteres hexadecimales. La huella del ZIP es diferente.
3. Define las variables en la sesión que iniciará Liquid. Si el daemon del perfil ya estaba activo, ciérralo de forma normal y vuelve a iniciarlo desde esa sesión. Si cambias de equipo o unidad, revisa las rutas.

Este ejemplo en PowerShell muestra cómo consultar las huellas de dos auxiliares ya instalados.

```powershell
$env:LIQUID_WINDOWS_SIDECAR_DIR = 'D:\Herramientas\Liquid'
Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $env:LIQUID_WINDOWS_SIDECAR_DIR 'ffmpeg.exe')
Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $env:LIQUID_WINDOWS_SIDECAR_DIR 'ffprobe.exe')
```

Tras comprobar su procedencia, asigna cada huella a la variable correspondiente con la forma `$env:LIQUID_WINDOWS_FFMPEG_SHA256 = '…'`. Estos cambios duran hasta cerrar PowerShell.

Consulta el estado real desde la carpeta de los ejecutables con `.\liquid.exe media components`, `.\liquid.exe files capabilities` y `.\liquid.exe torrents capabilities`. Si falta un auxiliar o cambia su huella, revisa la versión instalada y su procedencia antes de actualizar la configuración.

## Qué se comprobó

El 12 de diciembre de 2026 se probaron estos recorridos en Windows 11 x64, compilación 26300, sobre NTFS y con servidores locales.

* **FTP** funcionó con curl de Windows 8.23.0. Con curl 8.21.0 y libssh2 pasaron 26 escenarios de FTP, FTPS y SFTP. Incluyeron pausa, reanudación y rechazo de certificados y claves de servidor incorrectos.
* **FFmpeg y ffprobe 9.1** combinaron y verificaron pistas HLS y DASH. El audio y el vídeo decodificados coincidieron con el original tras pausar y reanudar HLS junto con una descarga HTTP. También se probó HLS con AES-128 y acceso autorizado, incluido el bloqueo y la revocación de la cuenta. yt-dlp resolvió un recurso local sin credenciales.
* **CPython 3.12.14** con libtorrent 2.1.3 completó selecciones v1, magnet v2 e híbridas. Con libarchive 3.8.9 de Windows se probaron ZIP, tar y 7z, incluidas rutas peligrosas y límites de expansión.

Para la edición portable, elige una carpeta local en NTFS que permita crear enlaces físicos. Las pruebas no cubren unidades exFAT, recursos de red, cortes eléctricos ni todas las versiones de Windows. El soporte de un servicio multimedia concreto puede cambiar con el tiempo.
