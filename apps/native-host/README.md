# Instalar el puente de navegador en Linux

El paquete contiene dos ejecutables, `liquid-native-host` y `liquid-native-install`. Compílalos con `cargo build --release --locked -p liquid-native-host --bins`. Trabaja desde la cuenta que usa el navegador. El instalador escribe una copia privada del host, un manifiesto para Chromium, otro para Firefox y una configuración que fija el perfil de Liquid y el directorio de descarga.

Conserva los identificadores exactos de la extensión que vas a usar. El proyecto suministra [identidades de desarrollo](../browser-extension/development-identity.json). No son identificadores publicados en una tienda. En Bash, prepara los mismos argumentos para revisar y aplicar, por ejemplo con estas variables previamente definidas:

```bash
opciones=(--host "$HOST_ELF" --profile "$PERFIL" --intake "$CARPETA_EXISTENTE"
          --chromium-id "$ID_CHROMIUM" --firefox-id "$ID_FIREFOX")
liquid-native-install plan "${opciones[@]}"
liquid-native-install apply "${opciones[@]}" --plan "$DIGEST_REVISADO"
liquid-native-install doctor
```

Examina las cuatro rutas, el perfil, los IDs, el SHA-256 del host y el campo `applicable` del plan. Toma `DIGEST_REVISADO` del campo `plan_id`. Si la fuente o el destino han cambiado, vuelve a revisar el plan. `apply` muestra un `installation_id` y el `binding_id` que verá la extensión. El perfil de Liquid debe usar el mismo directorio de datos cuando se ejecute desde la sesión del navegador. Abre el daemon de ese perfil y comprueba la conexión desde la extensión.

En escritorio y TUI, abre **Ajustes → Integración del navegador → Preparar instalación**. Escribe la ruta absoluta de una carpeta existente para las descargas. Comprueba el perfil y las cuatro rutas y usa **Confirmar instalación** para registrar el host. En la TUI, `p` abre la revisión, `Enter` prepara el plan, `y` confirma y `Esc` descarta. La revisión utiliza el ejecutable `liquid-native-host` que acompaña al cliente y los identificadores de desarrollo del proyecto. **Revisar retirada** muestra la instalación antes de **Confirmar retirada**. En la TUI se abre con `r`. La terminal ofrece la misma consulta con `liquid --profile "$PERFIL" browser status`. La consulta lee el disco local y puedes ejecutarla con el daemon apagado. Si los archivos están instalados, usa la comprobación de conexión de la extensión para verificar el navegador y el daemon en esa sesión.

`doctor` muestra el estado y ruta de cada artefacto. Si falta alguno, solicita la reparación por ID. Puedes proporcionar otra copia del ejecutable original con el mismo SHA-256. Una retirada interrumpida se continúa por el mismo ID.

```bash
liquid-native-install repair --installation-id "$ID_INSTALACION" --host "$HOST_ELF"
liquid-native-install remove --installation-id "$ID_INSTALACION"
```

Un archivo ajeno o modificado permanece en su sitio. Inspecciónalo y muévelo si deseas reparar o retirar la instalación. Para cambiar perfil, destino, binario o extensión, retira la instalación anterior y revisa un nuevo plan. Los trabajos y las descargas se conservan al retirar el host.

El instalador admite rutas absolutas y directorios reales. Los directorios gestionados `liquid/native-host` y `liquid` requieren modo 0700 y propiedad del usuario. Se rechazan componentes simbólicos y directorios donde otros usuarios pueden escribir salvo ancestros de sistema con sticky bit, como `/tmp`. Cada filesystem de destino debe admitir atributos extendidos `user.*`, O_TMPFILE, enlaces, renameat2 sin reemplazo y sync de directorios. La comprobación se realizó en los directorios temporales del Linux documentado. Decisión y evidencia

Para el registro en Windows x64 se conserva el ejecutable en su ubicación revisada y se escriben manifiestos y entradas de usuario. Procedimiento en Windows.
