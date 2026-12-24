# Liquid · Guía para cambios en el gestor de descargas

## Invariantes de una transferencia

- Usa el Rust fijado en `rust-toolchain.toml` y las dependencias de `Cargo.lock`. Un único servicio por perfil es dueño de la cola. Escritorio GPUI, TUI, CLI y navegador son clientes. Mantén el núcleo independiente de la interfaz y los bytes de descarga fuera de los mensajes de control.
- Una orden nueva requiere revisar el contrato en liquid-protocol, el comportamiento del servicio, el error visible y las acciones equivalentes en escritorio y terminal. Prueba con dos clientes del mismo perfil y otro perfil aislado. Evita bloquear la interfaz o retener un bloqueo durante una espera asíncrona.
- Para cambios en el motor usa un servidor local determinista y un directorio temporal. Comprueba pausa y reanudación, cancelación seguida de reinicio, servidor que ignora Range y cambio de versión del recurso. Un escritor antiguo no puede guardar bytes después de confirmar una pausa. La longitud por sí sola no acredita la integridad del archivo.
- Revisa accesos directos, traducciones, accesibilidad y la terminal estrecha. En Windows conserva los lanzadores portables. En Linux distingue escritorio X11, Wayland y uso sin entorno gráfico. No des por comprobado un sistema operativo por haber compilado para otro.

## Comprobaciones

1. Ejecuta `cargo fmt --all -- --check` y `cargo metadata --locked --no-deps --format-version 1`.
2. Ejecuta `cargo test --locked -p liquid-protocol -p liquid-i18n --lib` y las pruebas del crate modificado. Para cambios de interfaz ejecuta también `node scripts/check-theme-contrast.mjs`.
3. Cuando cambien dependencias o rutas valida los inventarios de licencias y prueba el archivo extraído en una carpeta nueva. Los archivos JSON de `docs/evidence` que usa la suite son entradas de prueba y deben permanecer disponibles.

## Alcance de cada contribución

- Trabaja sobre el estado real del repositorio. Lee las instrucciones del módulo, revisa `git status --short` y conserva cualquier trabajo ajeno. Antes de editar, escribe qué cambia para la persona usuaria, qué debe seguir igual y cómo reproducir el problema.
- Limita cada PR a un comportamiento verificable y reversible. Como guía, si el cambio supera 300 líneas de lógica escritas a mano o cruza más de dos módulos, identifica cortes independientes. Si dividirlo rompe el contrato entre módulos, explica por qué deben viajar juntos. Cuenta pruebas, traducciones y código generado por separado.
- Separa las actualizaciones de dependencias, movimientos de archivos y reformateos generales. Prefiere ampliar un punto de extensión existente. Evita crear una capa de abstracción para un único caso o añadir otra responsabilidad a un archivo grande.
- Sigue la llamada desde la entrada hasta los datos y de vuelta a la interfaz. Anota consumidores, valores por defecto, permisos, persistencia y tareas concurrentes afectados. Revisa al menos un flujo vecino que comparte el mismo estado.
- Para corregir un fallo, reproduce el caso antes y añade una prueba que falle por la causa correcta. Verifica el camino esperado, una interrupción o error y la recuperación. No rebajes aserciones, ignores pruebas ni desactives controles para conseguir una ejecución verde.
- Si cambia un formato persistente, prueba la actualización desde datos de una versión anterior y conserva una salida segura para volver atrás. Distingue un cambio compatible de uno que exige migración.

## Antes de integrar

Revisa el diff completo y ejecuta `git diff --check`, también con `--cached` si hay cambios preparados. Mantén fuera claves de firma, datos de uso, credenciales, logs privados y salidas de compilación. Usa datos de prueba inventados y acotados. No registres tokens ni enlaces firmados.

En el PR deja una lista breve de los archivos o contratos afectados, la regresión que cubre cada prueba, los comandos y resultados reales, las plataformas pendientes de verificar y cómo deshacer el cambio. Si falla una comprobación requerida, documenta la causa y resuélvela antes de integrar. No publiques un binario desde una rama de contribución.
