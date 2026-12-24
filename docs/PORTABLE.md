# Liquid Portable para Windows x64

Extrae **todo el ZIP** en una carpeta local privada donde puedas escribir. Abre `liquid-desktop.exe` para usar la aplicación o ejecuta `.\liquid.exe tui` desde PowerShell en esa carpeta. La edición `headless` sólo incluye la terminal y el servicio. Para comprobar el archivo antes de abrirlo, ejecuta `Get-FileHash -Algorithm SHA256 .\NOMBRE.zip` y compara el resultado con la huella de una fuente de confianza.

| En la carpeta extraída | Para qué sirve |
| --- | --- |
| `liquid*.exe` y `README.txt` de la raíz | Entradas de la aplicación e instrucciones rápidas. |
| `bin` | Ejecutables de la misma versión, marcador `liquid.portable` y documentación. En escritorio también incluye las extensiones. |
| `data\profiles` | Cola, configuración, historial y datos privados de cada perfil. Se crea al usarlos. |

La densidad de la lista y la confirmación al cerrar se guardan dentro del perfil. Puedes revisar ambas en **Ajustes → Apariencia** o con `.\liquid.exe appearance`. Para dejar de ver el aviso al cerrar, pulsa **Recordar y cerrar**. El servicio seguirá activo.

Usa siempre los lanzadores de la raíz. Elige un destino de descarga fuera de `bin` y `data`. Un ejecutable directo sin marcador puede usar el perfil de la instalación normal.

Si falta `liquid.portable` o el lanzador avisa que es inválido, extrae otra copia íntegra y aplica los pasos de actualización. Si hay un servicio activo y el error te impide detenerlo, recupera primero el marcador original de `bin` desde el ZIP verificado de esa misma versión. Evita crear o editar el marcador a mano.

## Antes de actualizar, mover o retirar la copia

1. Si activaste la integración del navegador, retira su asociación desde Ajustes y cierra el navegador.
2. Pausa las transferencias y espera la confirmación. Cierra escritorio y terminal. **El servicio sigue activo al cerrar las ventanas.**
3. En PowerShell, desde la carpeta de los lanzadores, detén cada perfil que hayas usado. Sustituye `NOMBRE` por el nombre del perfil. Puedes consultar los nombres en `data\profiles`.

```powershell
.\liquid.exe daemon-stop
.\liquid.exe --profile NOMBRE daemon-stop
```

4. Cuando haya terminado el servicio, guarda una copia privada de `data` completa y de los archivos de descarga importantes. Si Windows indica que un archivo sigue en uso, espera y comprueba qué cliente queda abierto. No sobrescribas la base de datos en uso.

## Actualizar conservando la cola

1. Extrae el ZIP nuevo de la misma edición en **otra carpeta**. Conserva la ubicación original de Liquid para que sigan coincidiendo las rutas.
2. Mueve `bin`, los lanzadores de Liquid de la raíz y `README.txt` antiguos a una carpeta de respaldo separada. Deja `data`, los destinos de descarga y tus demás archivos en su sitio.
3. Mueve los componentes nuevos a la carpeta original. Sustituye `bin` entero para evitar mezclar versiones. Abre Liquid y comprueba tu cola en cada perfil o ejecuta `.\liquid.exe --profile NOMBRE jobs list`.
4. Revisa de nuevo el host del navegador si lo utilizas. Conserva el respaldo hasta comprobar los perfiles y los archivos.

Si una actualización falla, detén los servicios antes de volver a la edición anterior. Restaura juntos los ejecutables antiguos y la copia de `data` correspondiente, conservando aparte cualquier cambio posterior. Una base de datos actualizada puede ser incompatible con versiones anteriores.

## Cambiar de carpeta, equipo o cuenta

Tras detener los perfiles, traslada la carpeta completa. Comprueba que la cuenta de destino tenga acceso privado a los archivos. Las rutas de descarga, archivos parciales y herramientas externas siguen siendo absolutas. Antes de reanudar, revisa que las unidades, los archivos y las rutas sigan disponibles. Consulta los [componentes opcionales](AUXILIARES-WINDOWS.md).

- **BitTorrent.** Para conservar descargas parciales, mueve la carpeta original dentro del mismo volumen y mantén el destino accesible. Al copiar un perfil, cambian los identificadores de las carpetas de piezas. Liquid bloquea la reanudación y la retirada si detecta esta sustitución (`torrent_stage_changed`). Vuelve al perfil original para continuar. Si necesitas empezar en otro volumen, conserva los archivos publicados y añade el torrent con un destino nuevo. Identidad de carpetas.
- **Navegador.** La asociación es opcional y escribe en el registro del usuario y en `%LOCALAPPDATA%`. [DPAPI de Windows](https://learn.microsoft.com/es-es/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) protege la asociación para ese usuario y normalmente ese equipo. Configúrala de nuevo en el destino. No copies claves del registro.
- **Credenciales.** El almacén de proveedores cifra los tokens guardados con tu frase de acceso. Necesitarás esa frase para desbloquearlo. Las autorizaciones guardadas sólo en memoria se pierden al detener el servicio. Si perdiste la frase, vuelve a autorizar las cuentas.
- **Privacidad.** El cifrado de tokens no cubre todo `data`. El historial y las rutas pueden contener información personal. Trata los perfiles, sus claves locales y sus copias como información privada. Evita compartir una carpeta de perfil entre equipos activos.

## Retirar la copia

Completa primero los pasos de cierre. Si instalaste una extensión en el navegador, retírala también allí. Saca de la carpeta las descargas, los perfiles y cualquier otro archivo que quieras conservar. Ya puedes retirar los archivos del ZIP. Los destinos elegidos fuera de esa carpeta y los componentes opcionales instalados aparte permanecen en su ubicación.
