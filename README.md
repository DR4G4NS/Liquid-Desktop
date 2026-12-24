<p align="center"><img src="design/liquid.svg" width="80" alt=""></p>

# Liquid

Liquid gestiona las descargas de Windows x64 y Linux x86-64. El escritorio, la terminal interactiva y la línea de comandos comparten una cola por perfil. Puedes cerrar la ventana, comprobar el progreso en la terminal y volver al mismo trabajo más tarde. El servicio local se encarga de las transferencias.

[Descargas en GitHub](https://github.com/DR4G4NS/Liquid-Desktop/releases) · [Primeros pasos](docs/USO.md) · [Comandos](docs/CLI.md) · [Integración con el navegador](apps/browser-extension/README.md) · [DR4 Utilities](https://dr4g4ns.github.io/DR4-Utilities/#liquid)

## Windows x64

Extrae el ZIP portable en una carpeta con permiso de escritura. Conserva juntos los lanzadores y el directorio `bin`. Abre `liquid-desktop.exe`, pulsa **Ctrl+N** y elige la dirección y el destino. **Ctrl+K** abre la paleta de comandos. Desde PowerShell, en esa misma carpeta, usa `.\liquid.exe tui` o `.\liquid.exe jobs list`.

[Trasladar un perfil](docs/PORTABLE.md) · [Componentes opcionales](docs/AUXILIARES-WINDOWS.md)

## Linux x86-64

El archivo comprimido contiene ejecutables GNU/Linux compilados en Ubuntu 24.04. Extrae el directorio completo, entra en él y ejecuta `./bin/liquid-desktop`. El escritorio usa X11 o Wayland, Fontconfig y un controlador Vulkan. Sin sesión gráfica puedes ejecutar `./bin/liquid tui` o `./bin/liquid jobs list`.

En la terminal interactiva, pulsa **/** para filtrar la cola, **:** para buscar un comando y **F4** para cambiar el idioma. Si usas varios perfiles, añade el mismo `--profile NOMBRE` a cada cliente que deba compartir la cola.

## Compilar y ejecutar en Linux

Instala Rust mediante rustup, Python 3.12, Node.js y las bibliotecas de desarrollo del [flujo de paquetes](.github/workflows/release.yml). La herramienta de Rust y las versiones de las dependencias están fijadas en este repositorio.

```sh
cargo build --workspace --locked
./target/debug/liquid-desktop --profile personal
./target/debug/liquid --profile personal tui
```

## Pruebas y distribución

[CI](.github/workflows/ci.yml) comprueba la configuración, el formato y el contraste. Ejecuta pruebas del protocolo y de los catálogos de traducción. Los trabajos de paquetes se pueden ejecutar manualmente para revisar los artefactos antes de crear una etiqueta. Una etiqueta `v` seguida de la versión de Cargo activa la publicación preliminar si ambos paquetes superan sus comprobaciones. Los paquetes son preliminares, sin firma. Cada uno incluye sus avisos de terceros y tiene una suma SHA-256 separada.

La descarga HTTP y HTTPS funciona con el motor integrado. Los protocolos y formatos adicionales pueden requerir auxiliares instalados por separado. La extensión de navegador es opcional.

Licencias [MIT](LICENSE-MIT) y [Apache 2.0](LICENSE-APACHE). Las dependencias incluidas conservan [sus propios avisos](vendor/README.md).
