# Seguimiento

### Publicación · Windows x64 v2.0.0

- [Primera release estable](https://github.com/wally720/mcsquad-launcher2/releases/tag/v2.0.0), integrada a `main` en `7a7bd9d` y publicada desde la etiqueta protegida `v2.0.0`. El [flujo aprobado](https://github.com/wally720/mcsquad-launcher2/actions/runs/51716256256) produjo un NSIS, una firma y `latest.json`.
- Antes de publicar se verificaron firma y versión con la clave pública custodiada, instalación aislada, clave incrustada, contenido de siete avisos y desinstalación. Después se descargaron los tres activos por HTTPS y se cotejaron con el borrador. [Ruta y SHA-256](WINDOWS_RELEASE.md#primera-release-estable-v200).
- Solo Windows x64. El NSIS no lleva Authenticode, y todavía no hay una segunda versión pública para probar una actualización real por el canal estable.

### Preparación de producción Windows x64 · v2.0.0

- `b263123` fija `2.0.0` en Cargo y el lockfile. `30c2e43` incorpora los avisos nativos y sus fuentes, y restringe la preparación de release a una etiqueta protegida con commit en `main`. Pasaron contrato de release y regeneración reproducible del aviso.
- En el NSIS local de QA `2.0.0` se cotejaron siete avisos instalados y se verificaron versión, acceso/teclado WebView2 y desinstalación. [Evidencia y método](WINDOWS_CANDIDATE_AUDIT.md#seguimiento-de-v200).
- [PR de integración #1](https://github.com/wally720/mcsquad-launcher2/pull/1). El entorno protegido tiene revisión del propietario, etiquetas `v*` inmutables y tres entradas de firma registradas, sin inspeccionar sus valores. Actions habilitado con lista restrictiva. [Protocolo](WINDOWS_RELEASE.md#primera-release-estable-v200). En este corte no se publicó ni se verificó aún el paquete firmado de producción.

### Entrega local de Windows y orden del repositorio

- Sobre `6b8b843`, se consolidaron [estado y plan](MIGRATION_PLAN.md), [rendimiento frente al original](WINDOWS_STARTUP_COMPARISON.md) y [entrega de QA](WINDOWS_RELEASE.md#instalador-local-de-qa). Se verificó por SHA-256 la copia del NSIS x64 de bloque 8 en `.atl/entrega-windows/`; no es un paquete de producción ni una release.
- El borrador alternativo P4 quedó en el commit local `c014ae4` (etiqueta local `archive/local-p4-draft-6b8b843`), fuera de la rama de producto y del remoto público. No se incorporan cachés de Vite. Se retiraron `codex/f0-caracterizacion` local/remota (puntero duplicado de `backup/pre-port-830963f`) y `feat/native-play` local (su historial ya es ancestro). Se conservaron la rama activa, `main` y el respaldo inmutable.
- **Siguiente:** completar avisos de dependencias nativas y diagnosticar la primera apertura; bloque 9 para Linux/macOS. No hay aprobación de producción ni evidencia de instalación en una segunda máquina.

### Bloque 8 · Rendimiento y auditoría Windows

- [Comparación directa con Electron v1.1.12](WINDOWS_STARTUP_COMPARISON.md): 20 aperturas controladas en el mismo Windows. Tauri quedó atrás con perfiles de navegador nuevos (medianas 2274 → 2688 ms) y por delante al reabrir (2795 → 2417 ms), con 17,1 MiB menos de memoria privada en reapertura. Conserva los datos de las cinco parejas por condición; no certifica el arranque en línea ni modifica el bloqueo de licencias.
- `f38c410`: carga concurrente de Arcade y su puente nativo. En seis aperturas por build el desfase de solicitud bajó de 11–14 a 0–1 ms. La mediana de reapertura fue 2445 → 2401 ms; no se acredita una mejora global de arranque o RAM. `9938bb1` midió 88,6 ms de mediana en cinco repeticiones de reparación local validada de 16 MiB, sin red.
- Pasaron formato y Clippy estricto, 98 pruebas Rust (5 omitidas en la suite normal; el benchmark pasó por separado), verificación web, contrato de release, build con lock, acceso/teclado, cuatro temas y Cuenta/Ajustes/Mods en WebView2. NSIS x64 QA (18 895 065 bytes, sin firma de producción): instalación aislada, acceso/teclado desde el ejecutable instalado y desinstalación. [Método, hallazgos y evidencias](WINDOWS_CANDIDATE_AUDIT.md).
- `506b3d6`: incluye la licencia MIT de Tauri JS. Los barridos de npm y RustSec no detectaron vulnerabilidades conocidas en este corte, pero queda un aviso de mantenimiento de `chrono` en Windows y falta completar los avisos nativos (incluida fuente MPL para lo distribuido). No se habilitaron Actions ni se publicó. **Siguiente:** completar ese requisito de auditoría y conservarlo como puerta de publicación; bloque 9 corresponde a Linux/macOS. Esfuerzo y tokens sin medición fiable.

### Limpieza de instalaciones de QA en Windows

- Sobre `8735ca0` se desinstalaron las 11 copias de prueba identificadas bajo `.atl/`, sin eliminar datos. Se comprobaron el acceso original, el hash del ejecutable habitual y los hashes de cuentas, ajustes y opciones del perfil QA activo.
- Los dos ensayos NSIS de `tests/arcade-windows-*.ps1` usan `/NS` y desinstalan en `finally`. Pasaron la cadena firmada estable (`.atl/qa-cleanup-8735/.atl/updater-8396189789c3`) y la limpieza ante un fallo inducido tras instalar el paquete. Resultado: cero registros de QA y cero accesos de QA en escritorio e Inicio. No se modificó el instalador de producción.

### Bloques 6 y 7 · Candidato Windows, instalación y actualización

- `7831bc2` limita los reintentos al error 5 de Windows al reemplazar atómicamente un archivo (cuatro esperas de 10 ms). Se reprodujo en el reemplazo de ajustes y de su respaldo, sin identificar qué bloqueó el archivo. Una denegación persistente conserva el original y devuelve error. Pasaron 98 pruebas Rust, 4 omitidas, Clippy estricto y 12 repeticiones de concurrencia. Evidencia: `.atl/block6-06428ee/{postfix,stress*,clippy}.log`.
- Desde NSIS x64 aislado, la prueba con RAM automática restauró un objeto faltante del índice 17 con su SHA-1 exacto y conservó el hash de los ajustes. El paquete optimizado posterior con el cambio de `7831bc2` (versión local `0.0.1`, 18 892 193 bytes, firma de QA) actualizó la instalación sin alterar los ajustes. Con RAM manual 6144/8192 MiB abrió Minecraft y cerró limpiamente. El inicio interactivo desde Cuenta volvió del navegador y actualizó el índice de cuentas. Evidencias saneadas: `.atl/block6-06428ee/installed-live/`, `.atl/b7/live-manual/` y `.atl/b7/oauth-result.txt`.
- Con directorio de juego inicialmente vacío y RAM automática, el primer intento volvió a Inicio antes de abrir Java (1601 archivos presentes; causa no determinada). Al pulsar Jugar de nuevo en el mismo directorio se completó la preparación, abrió Minecraft con NeoForge y 97 mods, excluyó Dynamic FPS y cerró limpiamente. Se restauraron los ajustes de QA. Esto demuestra recuperación al reintentar, no una descarga inicial sin interrupciones ni un reintento automático. Evidencia: `.atl/b7/live-fresh/`.
- Desde otra instalación aislada pasaron las cuatro pruebas WebView2 de ajustes (sin respaldo, rechazo, restauración, restablecimiento). Con los manifiestos estáticos pasaron también selección de canal estable, reinicio y versión preliminar instalada. Evidencia: `.atl/b7qa/.atl/{recovery,channels,channels-preview}/`.
- `f28f281` ensayó dos rutas con frontend normal, manifiestos `windows-x86_64` y firmas desechables: estable `0.0.0 → 0.0.1 → 0.0.2` y preliminar `0.0.0 → 0.0.1-1 → 0.0.2`. Ambas rechazaron el archivo sin firma y la degradación directa y por canal. La recuperación reconstruyó `e9a64ed` con versión superior. Tras cada reapertura coincidieron los hashes de ajustes, cuenta sintética y opciones. Evidencia: `.atl/b7qa/.atl/updater-99b2f8e9496b` y `updater-9dd05693279d`.
- `ebb7c6c` incorpora [preparación protegida del borrador Windows](WINDOWS_RELEASE.md). Pasaron `node tests/windows-release.test.mjs` y la generación local de `latest.json` contra el NSIS y la firma de QA, sin carga remota. No se habilitaron Actions ni se publicaron versiones. La firma de producción y los canales HTTPS públicos requieren el entorno protegido, versión aprobada y autorización de publicación; la prueba local no los acredita.

### Bloque 6 · Verificación inicial

- Exportación de `06428ee` sin borradores locales. Pasaron `npm run check`, `npm run build` y el build Tauri `--debug --no-bundle -- --locked` con la entrada normal y la identidad aislada `com.mcsquad.launcher.qa-arcade-live`. Evidencia local: `.atl/block6-06428ee/`.
- `cargo test --locked` falló inicialmente en `settings::tests::recovery_and_writes_are_serialized` (Windows, acceso denegado al guardar, `settings.rs:567`). Pasaron cinco repeticiones aisladas y la suite completa posterior (97 correctas, 4 omitidas). Causa sin determinar; no se considera corregido.
- Con el perfil QA autorizado y la sesión existente, el candidato `06428ee` renovó la sesión y abrió Minecraft con NeoForge sin autoconexión. Jugar quedó bloqueado durante la preparación. La lista excluyó Dynamic FPS y conservó 97 mods. Cierre normal confirmado por Arcade y el registro de NeoForge, sin Java hijo ni directorio de sesión residual. Se restauró el ajuste de Dynamic FPS. Evidencia: `.atl/block6-06428ee/live/`.
- `d0c4f5f`: `tests/arcade-ipc-live.ps1` distingue la casilla de su etiqueta y comprueba el botón original aunque su texto cambie con la etapa. Las pruebas posteriores se registran arriba.

## Relevo vigente · port original, no reconstrucción

### Mejora futura · sincronizar fondos después de abrir

- [Especificación de fondos remotos](ARCADE_BACKGROUND_SYNC.md): catálogo estático, sincronización de altas/cambios/bajas en segundo plano sin inicio de sesión, fondo aleatorio estable por sesión y última copia válida sin red.
- Pendiente de implementar y de elegir alojamiento. No altera el orden de los bloques ni el comportamiento actual.

### Bloque 4 · Fidelidad visual de Arcade en Windows

- `8fc2fe8` restaura Avenir y Ringbearer, la espera de Microsoft, el fondo específico del error fatal, la indicación de desacople y las versiones de Minecraft/pack en Mods. `c9e332a` restaura los **37 fondos originales**: un sorteo por apertura del launcher, sin cambiar al navegar o al aplicar temas.
- WebView2 verificó Intro normal y reducida a 980 × 552 y 520 × 400, Acceso y foco, Fatal, selector de servidores y Cuenta/Ajustes/Mods. El marco nativo ya pasó minimizar, maximizar, restaurar y cerrar en el corte anterior. Evidencia: `.atl/block4-evidence/` y [comparaciones](UI05_P4_VISUAL.md). Cinco sorteos controlados del build normal devolvieron cinco JPEG distintos y decodificables; WebView2 confirmó que los cuatro temas conservan el JPEG de la sesión.

### Bloque 5 · Squad Arcade es la interfaz predeterminada

- `e9a64ed` monta el port original con IPC desde `src/main.js` en el build normal de Tauri. La vista sintética sigue separada para QA y no aparece en el paquete normal. El backend, la identidad de producto y las rutas de datos no cambiaron.
- Pasaron `npm run check`, build web normal e independiente de vista previa, y build nativo Windows `--debug --no-bundle -- --locked`. En WebView2 con perfiles aislados y el **frontend de producción**, pasaron Acceso/teclado, temas y versión, Cuenta/Ajustes/Mods y persistencia, guardar/cancelar/cerrar servidor y reinicio, recuperación de ajustes, y fallo/cancelación de preparación en ambos modos de lanzamiento. Chrome también aprobó inglés, español y respaldo al español. Evidencia: `.atl/block5-evidence/`; [cómo repetir](UI05_IPC_QA.md#arcade-como-entrada-normal-de-windows).
- **Siguiente:** bloque 6, pruebas reales integrales del candidato Windows; después instalador y actualizaciones de producción. Estos cortes no ejecutaron OAuth ni una partida reales y no publicaron una release.

### UI-07 y CFG-01 — Localización y recuperación de ajustes

- **Bloques 2 y 3 implementados y verificados en el port de QA de Windows** (`58f46a2`). Java espera el catálogo al cambiar de servidor, toma la información del servidor seleccionado y libera el bloqueo antes de comprobar el runtime. Los selectores nativos de directorio, Java y mods usan español o inglés; la respuesta local del navegador identifica su idioma.
- Los cambios de servidor, preferencias, mods opcionales, carpeta y Java leen y guardan el TOML bajo un mismo bloqueo entre procesos. Si el archivo vigente es válido, se crea el respaldo ausente o se reemplaza el respaldo inválido después de conservar sus bytes. Si no hay una copia válida, cerrar no altera los ajustes; el restablecimiento explícito conserva los dañados.
- Sobre el árbol versionado, sin los borradores: **97 pruebas Rust pasaron y 4 quedaron omitidas**. Pasaron formato, Clippy estricto, controles y builds de frontend, y build de Tauri con `--locked`. Chrome verificó `en-GB → en`, `es-CO → es`, `fr-FR → es` y mensajes de error. El retorno local de Microsoft se probó con una respuesta sintética, sin cuenta real.
- WebView2 `info` pasó cambio de servidor y reinicio. `settings-recovery` pasó copia inicial sin respaldo, cierre sin cambios, restauración y restablecimiento, conservando los archivos de cuentas y la partida de prueba. Evidencia local: `.atl/blocks23-evidence/`. No se cambió el idioma de Windows ni se ejecutaron OAuth o Minecraft reales. Linux/macOS y la validación con el instalador candidato corresponden a los bloques posteriores.
- **Siguiente:** bloque 4, fidelidad visual del port original autorizado. No sustituir aún la entrada provisional ni reabrir skin y shaders aceptados. La partida con RAM automática del candidato sigue sin verificarse.

Punto de control anterior:

- `b4832cc`: respaldo `settings.toml.bak` antes de escribir, restauración automática del último válido, preservación `.damaged.N`, confirmación previa al restablecimiento y bloqueo entre hilos. Pasaron pruebas específicas, formato y Clippy.
- `eb664f3`, `5b731ec`, `92f3708`, `a517e73`: diccionarios español/inglés con respaldo español y sobrescritura de producto, detección de idioma del sistema, textos de interfaz e IPC y respuesta nativa del navegador. Chrome pasó claves, marcadores, respaldo y en/es en accesos, cuentas e introducción.
- WebView2 `-l2-errors` y `-l2-settings-recovery` pasó error fatal y recuperación al cerrar, restaurar o restablecer. Evidencia local: `.atl/locale-evidence-a1d223d/`. `info` quedó pendiente entonces por contención al cambiar de servidor; resuelto en `58f46a2`.

### JAVA-02 — Memoria automática en Windows

- `13fdf8b`: [cálculo al jugar](UI05_P4_VISUAL.md#memoria-jvm-por-servidor) con prioridad del perfil manual, recomendación de Nebula y alternativa por RAM física. Sin cambios persistentes en automático.
- Pasaron 67 pruebas de biblioteca y 22 del binario (cuatro omitidas en total), formato, Clippy estricto, controles web, build visual con lock y WebView2 `info` con reinicio. Evidencia local: `.atl/heap-3fbf9b4/webview-java.{png,json}`. Pendiente: partida del candidato y medición física en otros sistemas.
- **Siguiente:** UI-07. Contrastar claves, sobrescrituras y respaldo del original con el port antes de modificar los textos. No asumir que hay un selector de idiomas.

### MOD-02 — Papelera de Windows

- `52cec63`: [retirada recuperable de mods locales](UI05_P4_VISUAL.md#papelera-de-mods-locales). Pasaron dos pruebas Rust de mods (incluidos rechazos de archivo gestionado, ruta relativa externa, directorio, extensión incorrecta y nombre ausente), formato, Clippy estricto, comprobaciones web de los tres archivos modificados, build con lock y WebView2 `picker` con reinicio. Pendiente: volumen sin papelera.
- **Siguiente:** JAVA-02, solo cálculo automático. En `bb83228:configmanager.js`, `resolveSelectedRAM` usa la recomendación del servidor o 4/3/2 GiB según RAM física; `main.rs:447` pasa `None` sin perfil. Revisar los límites de seguridad antes de aplicar la equivalencia. La configuración manual ya existe.

### CFG-03 y UPD-02 — Actualizaciones preliminares

- `c0947a5`: [preferencia persistente y selección de versiones](UI05_IPC_QA.md#versiones-preliminares-en-windows) en Arcade. El canal adicional es opcional y se configura en la compilación. Se vuelve a comprobar la política al instalar. No se habilitaron canales públicos.
- Pasaron 22 pruebas del binario (una omitida), formato, Clippy estricto, comprobaciones web y builds visuales con lock. WebView2 con manifiestos locales: `channels`, `channels-preview` y `updater` sin paquete firmado. Captura y métricas en `.atl/channels-f0fd080/webview-channel-settings.{png,json}`: 980 × 552 al 125 %, panel de 766 × 530. No se instaló ni publicó una versión.
- **Siguiente propuesto:** verificar MOD-02 contra el original antes de incorporar la acción de enviar un mod local a la papelera. El canal y la firma del candidato siguen en F6.

### CFG-03 — Directorio de datos en Ajustes

- `f8418d0`: [selector y restablecimiento en Windows](UI05_P4_VISUAL.md#directorio-de-datos-en-windows). La ruta sale del diálogo nativo, no del renderer. Se conserva la ubicación de las cuentas y Java y no se trasladan partidas ni mods. Se bloquea el guardado si la reserva de Minecraft está ocupada.
- Pasaron nueve pruebas Rust de preferencias, rutas y configuración, formato, Clippy estricto, controles web y build visual debug con lock. `node tests/arcade-p4-visual.mjs .atl/data-directory-45a8129/third -folder3-45a8129 picker` verificó el selector de carpetas, la cancelación, el rechazo de un directorio ocupado, el reinicio y la vuelta al valor predeterminado, además de Java e importación de mods. El diálogo de carpetas exige navegar y luego confirmar la dirección; la automatización se limita al PID de QA. Captura y métricas locales en `third/webview-data-directory.{png,json}`.
- **Siguiente:** revisar la selección de versiones preliminares (CFG-03/UPD-02) contra el canal de actualizaciones. Sigue pendiente probar el juego en la nueva raíz. No se usó un perfil real ni se publicó una versión.

### Revisión de paridad sobre `86a18a7`

- La [matriz vigente](PARITY_MATRIX.md#evidencia-de-la-migración-y-brechas) separa las 31 funciones del inventario, la evidencia real o simulada y las diferencias de código. Los «Siguiente» anteriores son históricos. Antes de planificar, contrastar cada pendiente con el código y la evidencia posterior; no repetir pruebas aceptadas sin una razón concreta.
- Funciones ya implementadas: Discord, configuración manual de RAM y G1, selección de Java, selector de servidor, controles de ventana, intro, mods locales y actualización firmada de QA en Windows. Skin y shaders aceptados en el alcance documentado. El port conectado sigue separado de la entrada normal.
- Diferencias concretas: UI-07 (claves y respaldo), CFG-03 (directorio de datos y preliminares), MOD-02 (papelera) y JAVA-02 (cálculo automático). **Siguiente bloque propuesto:** CFG-03, empezando por el selector de directorio y su persistencia, sin mover instalaciones existentes. La prueba conjunta con el juego y Discord sigue siendo QA, no una reimplementación.
- Verificación documental: 31 identificadores únicos coinciden con el inventario, enlaces internos de la matriz resueltos, 25 referencias del historial local y el SHA de la consulta original contrastados. Sin ejecución de OAuth, juego, instaladores ni QA integral.

### SVC-03 — Estados de Discord durante la partida

- `9fbbd7f`: espera, carga, exploración y entrada del jugador local según las señales de `landing.js` y los textos de `en_US.toml` de `bb83228`. Rust solo canaliza stdout si la configuración de presencia es válida. Lee líneas de hasta 8192 bytes, descarta el resto y sigue vaciando la tubería si Discord se desconecta. No guarda la salida ni envía líneas o nombres de cuenta a Discord. El canal conserva el último estado y evita retrocesos.
- Pasaron `cargo fmt --check`, Clippy estricto para todos los objetivos, build debug con lock, 21 pruebas del binario (6 de Discord) y 12 de `launch::`. Además, `forwards_java_output_only_when_requested` pasó con OpenJDK 25.0.5: programa sintético con más de 256 KiB de salida, con y sin captura. En el log previo de QA se identificaron los patrones de ModLauncher y sonido, no el de entrada. No se registró contenido del log.
- **Siguiente:** comprobar el ciclo con Discord y Minecraft reales en un perfil autorizado, incluidos cierre y controles de Ajustes/Mods. El evento de entrada requiere el aviso en inglés del propio jugador; si el servidor lo oculta o cambia, no se presume conexión. No se validaron todavía otros sistemas operativos.

### P4 — Recuperación tras cancelar o fallar la preparación

- `d363f0e`: los archivos de `npm run check` conservan LF también con `core.autocrlf=true`. Pasaron formato y lint sin modificar el contenido de `package.json`.
- `34be060`: Vite ya no observa los perfiles y artefactos de `.atl/` ni `src-tauri/target/`. En Chrome, la petición del sello antes excedía el límite de 3 s; después terminó en 3 ms en una ejecución local. Pasó `access-check.html` completo con foco de ventana emulado, sin modificar la prueba ni el icono. Traza local: `.atl/discord-52d5aff/diagnostic.txt`.
- `d1dabdf`: WebView2 comprobó Ajustes y Mods habilitados antes de Jugar, bloqueados durante la solicitud pendiente de cancelación y habilitados tras error o cancelación en modo unido y desacoplado. La primera pasada agotó el tiempo al cancelar en modo desacoplado. El proxy ahora rechaza también las conexiones posteriores a la cancelación y la prueba distingue recuperación de controles y mensaje final. Pasaron los cuatro casos con `node tests/arcade-p4-visual.mjs .atl/discord-52d5aff/webview2 -lock-34be060 launch-progress` y build visual debug con `--locked`. Para repetir, usar un sufijo y perfil nuevos.
- **Siguiente:** comprobar los controles durante la ejecución real de Java y completar estados y validación de Discord con cuenta QA autorizada. Estas pruebas usan metadatos sintéticos y no ejecutan Minecraft.

### SVC-03 y P4 — Discord, enlaces y controles durante la partida

- `52d5aff`: al iniciar Java, el launcher y el proceso desacoplado usan el mismo ciclo de presencia local. Solo con configuración de Discord global y del servidor se envían estado, imágenes y hora de inicio. El cierre de la sesión descarta la conexión. No se infiere que el jugador haya entrado en un mundo. Pasaron formato Rust, Clippy estricto, build debug con lock y 19 pruebas del binario (una omitida); cuatro de Discord con datos sintéticos, sin publicar actividad real.
- En Windows, con el ejecutable IPC QA anterior al cambio, se invocó GitHub en el pie por UI Automation y se confirmó `github.com/wally720/mcsquad` en el navegador externo. No se comprobaron los demás destinos reales.
- `abf8d70`: Ajustes y Mods ya no parecen disponibles cuando el panel rechaza la apertura durante Jugar. Pasaron el control de formato y lint de los dos archivos modificados, la prueba aislada en Node y las nuevas aserciones de `access-check.html` en Chrome. La regresión completa se detuvo después en `Missing icon did not fall back` (3 s); evidencia local `.atl/discord-52d5aff/real-time.txt`. `npm run check` informó formato en `package.json` y `vite.config.js`, sin cambios respecto de HEAD.
- **Siguiente:** aislar el fallo del sello, comprobar los controles con Minecraft real y completar estados y validación de Discord con una cuenta de prueba autorizada. No se repitieron skin ni shaders.

### P4 · Arrastre de un JAR en Mods (Windows)

- `413c0d9`: el área original **Agregar Mods** acepta un JAR por entrega y conserva el clic para abrir la carpeta. Rust guarda la ruta y la interfaz recibe solo coordenadas e identificador temporal. La copia desactivada y los bloqueos son los mismos que en el selector.
- [QA del panel](UI05_P4_VISUAL.md#importar-un-jar-en-windows): Rust verificó expiración, descarte, consumo único y rechazo de múltiples archivos. WebView2 al 125 % con eventos simulados en Rust verificó resaltado, salida, entrega fuera del botón, copia y lista actualizada. Pasaron también el selector real, Clippy, el build con lock y la verificación web. Evidencia local en `.atl/drop-native-2e5ebef/evidence/`.
- `233e48a`: al volver del Explorador, la actualización ya no reemplaza el interruptor si la lista del servidor no cambió. Pasaron `npm run check`, build debug con lock y WebView2 `picker` con regresión de foco (`-modfocus-2067aa`).
- [Prueba en Windows](UI05_IPC_QA.md#jar-local-desde-el-explorador): arrastre desde el Explorador, copia desactivada verificada por SHA-256, activación y carga real de Dynamic FPS 3.11.4 en NeoForge. Cierre normal y selección restaurada. Evidencias locales parciales en `.atl/live-mod-3612d76/attempt5/`; la comprobación del juego se completó aparte.
- `c1d1c99` · [Explorador real](UI05_P4_VISUAL.md#importar-un-jar-en-windows): apertura de carpeta, entrega fuera del botón y duplicado verificados. Evidencia local en `.atl/live-mod-3612d76/iris/drop2/`.
- `cf27d62` · [Iris real](UI05_P4_VISUAL.md#renderizado-real-con-iris): Complementary Unbound r5.8.1 HIGH renderizó en un mundo local. Se restauró la configuración y se conservó el mundo de QA. **Cerrado por aceptación del usuario:** sin más pruebas de shaders. No se atribuye una pasada a Bliss.

### SVC-01 · Skin de la cuenta

- `3784faa` y `c80a47e`: [visor de Inicio y retrato de Cuenta](UI05_P4_VISUAL.md#skin-de-la-cuenta-en-windows). Textura oficial solo para la cuenta activa, giro, marcha y alternativa estática. No cambia el icono del servidor.
- Pasaron 2 pruebas Rust, Clippy, verificación web, build IPC debug con lock, escenario sintético de WebView2 y detección del visor con una cuenta de QA real. Evidencia local en `.atl/skin-465c4a2/`. Sin nueva autenticación ni Actions.
- **Cerrado por aceptación del usuario:** verificó personalmente que la skin funciona y gira con el ratón. El cambio de cuenta se comprobó con datos sintéticos, no con dos cuentas reales.

### SVC-03 · Estado de servidores por DNS SRV

- `518394f`: [resolución SRV](UI05_P4_VISUAL.md#resolución-srv), prioridad y peso, reintento con destinos alternativos y rechazo de conteos imposibles. No cambia la conexión de Jugar.
- Pasaron seis pruebas Rust de estado, Clippy con advertencias como errores, build IPC debug con lock y una consulta DNS UDP local con respuesta SRV controlada. Evidencias locales en `.atl/srv-d5b5efc/`. El catálogo de QA usa IP y puerto; no acredita el recorrido SRV de un dominio público.
- **Siguiente:** presencia de Discord y verificación de apertura de enlaces del pie. Skin y shaders aceptados; no reabrir esas pruebas.

### P4 · Importación de mods locales en Windows

- `db592c5`: **Mods → importa un JAR** usa el selector de Windows y copia el archivo como desactivado. Conserva el botón que abre la carpeta. Rust comprueba servidor, bloqueo de Jugar, nombres del catálogo y colisiones antes de publicar el archivo temporal sin reemplazo.
- [QA del selector](UI05_P4_VISUAL.md#importar-un-jar-en-windows): WebView2 pasó cancelar, archivo inválido, copia desactivada y duplicado con un JAR sintético. Pasaron también las dos pruebas Rust de mods locales, Clippy, build Tauri con lock, `npm run check` y la regresión del selector Java tras reiniciar. Evidencia: `.atl/mod-import-9b4a53c/evidence/webview-mod-picker.png`. Sin OAuth, Minecraft ni Actions.
- **Siguiente:** incorporar arrastre al panel original y verificar con un mod de confianza en el juego candidato. El descriptor no acredita seguridad o compatibilidad del JAR.

### P4 · Espera de Microsoft y diagnóstico de arranque en Windows

- `dca1532`: la espera de acceso agrupa el título, el estado del navegador y Cancelar sin cambiar el aspecto de Acceso. En el diálogo de cuentas el estado sigue dentro del diálogo. Escape cancela la petición activa, evita envíos duplicados y no saca el foco del botón; un fallo permite reintentar y una respuesta tardía no altera otro intento. Al enfocar Cerrar, el fatal asocia título y diagnóstico.
- [QA local](UI05_P4_VISUAL.md#espera-de-microsoft-y-fatal-de-arranque): WebView2 con OAuth simulado midió la misma superficie que el original, y el título quedó a menos de 0.1 px CSS en el eje vertical. Los dos fallos nativos de arranque cerraron por Enter y comprobaron la descripción accesible. Pasaron Chromium, `npm run check` y los builds Tauri con lock. Evidencia local en `.atl/auth-wait-39a226c/.atl/`. Sin abrir Microsoft, usar una cuenta real o iniciar Actions.
- **Siguiente:** validar el acceso cancelado con una sesión QA autorizada y cerrar las demás brechas visuales P4. No se portaron el spinner heredado, el fondo fatal original ni la tipografía sin permiso acreditado.

### F6 · Recuperación firmada sin bajar de versión en Windows

- `cc91b91`: Windows desactiva la instalación directa de versiones inferiores; se conserva la comparación oficial del actualizador. [ADR-009](DECISIONS.md#adr-009--recuperación-sin-bajar-de-versión-en-windows) define recuperar código estable en un NSIS nuevo y firmado, sin desinstalar ni modificar el perfil.
- [QA en Windows x64](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows): **0.0.0 → 0.0.1 → 0.0.2**, con código de `f044f89` en 0.0.0 y en la recuperación. Un NSIS inferior en modo silencioso y un manifiesto inferior se rechazaron. En las dos transiciones se reabrió WebView2 y coincidieron los hashes de ajustes, cuenta sintética y `options.txt`. Pasaron builds con lock y revisión de formato/web. Evidencia local: `.atl/recovery-f044f89/.atl/updater-4683e02ed71e/`. Actions apagado; sin publicación.
- **Siguiente:** cerrar las brechas de paridad P4 y lanzar NeoForge con una sesión QA autorizada desde el paquete candidato. En producción todavía hay que aprobar canal/firmas y ensayar recuperación con datos de la versión candidata: esta prueba no cubre migraciones de esquema ni credenciales reales.

### F6 · Actualizador oficial e instalación firmada de QA en Windows

- `fa76468`: **Actualizaciones** muestra la versión instalada y separa buscar de instalar. Rust conserva la oferta consultada y comprueba exclusión con Jugar y con operaciones de cuenta antes de descargar. Sin configuración no consulta la red; no se habilitó el canal de producción.
- [QA reproducible](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows): WebView2 verificó compilación sin canal, versión al día, versión nueva, notas como texto y rechazo sin descarga mientras el bloqueo de juego estaba tomado. Rechazó un archivo sin firma, y el NSIS completo firmado de QA pasó **0.0.0 → 0.0.1**, se reabrió y conservó `settings.toml`. Evidencia local en `.atl/updater-impl-6fb83a1/.atl/updater-a1320b7e1c07/`. Pasaron 73 pruebas Rust (3 de Java/red no se repitieron), Clippy con lock, verificación web, y WebView2 de Ajustes y NSIS. No se consumieron minutos de Actions.
- La recuperación firmada se probó en el corte posterior. El candidato Windows aún requiere validar Jugar con sesión real desde el instalador, completar la paridad de Arcade y aprobar el canal y las firmas de distribución. No se publicó nada ni se usaron credenciales de producción.

### F6 · Instalador interno Windows con Arcade integrado

- `8c7ff1a`: configuración NSIS x64 por usuario, con nombre, ejecutable e identidad exclusivos de QA; reutiliza el renderer portado `arcade-ipc` sin cambiar la entrada de producción. `tests/arcade-windows-package.ps1` instala en directorio nuevo, comprueba el desinstalador y ejecuta el smoke desde el programa instalado.
- PASÓ en Windows local: Acceso sin sesión, error y cancelación de Jugar en ambos modos y salida limpia. Se verificaron LICENSE/NOTICE instalados. Instalador debug sin firma: `MCSquad Launcher Arcade Windows QA_0.0.0_x64-setup.exe`, 7 130 117 bytes, SHA-256 `9b4e35034a2ce7a3d997f5f40884148ef6e2994928eba2e65173ea389024a86b`. Captura local en `.atl/arcade-windows-package-6f070fceecf140e2b97d20dcb2a4f494/`.
- El ejecutable instalado y el no empaquetado difieren únicamente en los tres bytes de tipo de bundle de Tauri (`UNK` → `NSS`). Quedan pendientes el candidato firmado, la prueba autenticada desde el instalador y el ciclo de actualización/rollback. Sin publicar ni usar Actions.

### F3–F4 / P4 · Cancelar preparación en Windows

- `b9235f6`: Arcade ya ofrece **Cancelar preparación** durante Jugar. La orden queda ligada al canal del intento actual. En modo unido y desacoplado se comprueba antes de las fases, durante lecturas de artefactos y antes de publicar un archivo o iniciar Java. Un intento cancelado no puede arrancar Java; la orden no detiene un juego ya iniciado.
- WebView2 pasó cuatro escenarios: fallo y cancelación con un proxy local detenido, en ambos modos, con recuperación de Jugar. Rust comprobó que la interrupción preserva el archivo previo, retira el temporal y no afecta a otro intento. Pasaron 73 pruebas Rust, Clippy, verificación web y build Tauri.
- El `dry-run` con HotSpot 21 y Nebula 1.0.116 pasó sin cuenta de juego. La cancelación es cooperativa: una llamada síncrona en curso puede demorar hasta el siguiente punto de control. Pendiente validar el candidato instalado con juego real. Sin OAuth ni Actions.

### F3–F4 / P4 · Progreso real de Jugar en Windows

- `eb888af`: la consola original de Jugar recibe etapas tipadas de Rust mediante un canal por invocación. Minecraft base y el pack muestran porcentajes separados de archivos verificados o reparados, no porcentajes de bytes ni del lanzamiento total. Java, sesión y arranque se muestran sin porcentaje. El supervisor desacoplado reenvía avances y solo confirma la ejecución al iniciar Java.
- WebView2 verificó Jugar con perfil sintético y fallo de red controlado en ambos modos: llegó la etapa nativa y se restauró el botón tras el error. Chromium verificó indicación medida, estados indeterminados y descarte de eventos después del cierre de la consola. Pasaron 70 pruebas Rust, Clippy, `npm run check` y build Tauri.
- El `dry-run` de AxiosMC con Nebula 1.0.116 y HotSpot 21 confirmó progreso creciente de 0 a 100 para base y pack; 82 entradas de classpath, 8 de módulos, 98 mods y limpieza de temporales. Sin uso de cuenta ni arranque del juego. **Siguiente:** cancelación cooperativa en preparación y prueba del candidato con el juego real. Actions sigue apagado.

### P4 · Iconos de servidor en Inicio y selector (Windows)

- `90e0ef3`: se recuperó el icono del catálogo en el cartucho y las tarjetas del selector. Rust y CSP limitan su origen al bucket de producción; solo se proyectan imágenes raster HTTPS sin consulta ni credenciales en la URL. Si no hay icono válido o falla la carga, se mantiene el sello local.
- WebView2 con Nebula 1.0.116 confirmó el mismo icono de AxiosMC en ambos sitios. El selector con fixture verificó respaldo local, cancelaciones, confirmación, foco y persistencia. Chromium verificó respaldo tras fallo de carga; pasaron la prueba Rust de URLs, Clippy y `npm run check`. Evidencia local en `.atl/server-icons-66e21a/`, sin OAuth ni Actions.
- **Siguiente:** icono de servidor y skin de la cuenta son recursos distintos; queda pendiente la skin 3D con alternativa estática. Continúan abiertos la espera nativa de Microsoft y el cierre de la intro.

### P4 · Marco y aviso fatal en Windows

- `ab65838`: el marco QA alterna el icono y el nombre accesible Maximizar/Restaurar según el estado nativo. UI Automation y Win32 verificaron ambos botones, incluida una maximización externa, minimizar y cerrar. Solo se añadió el [permiso de lectura del estado de Tauri](https://v2.tauri.app/reference/acl/core-permissions/).
- `81a35ac`: el fallo de catálogo recuperó la separación entre los dos párrafos. En WebView2 a 980 × 552 CSS y 125 %, el rectángulo y Cerrar quedaron a menos de 1 px CSS de Electron v1.1.12. El error de ajustes inválidos y el cierre por Enter pasaron sin cambios.
- Pasaron `npm run check` y las dos compilaciones Tauri QA (sin instalador). Evidencia local en `.atl/frame-fatal-ba4d6e/evidence/`. Sigue abierta la comparación de fondo, tipografía, intro y espera; sin OAuth ni Actions.

### P4 · Implementación agrupada: intro y acceso (Windows)

- `ddafde8`: el audio de la intro solo arranca o se reanuda si la ventana está visible, enfocada y la pista no terminó. Volver a mostrar una ventana aún desenfocada ya no reanuda la pista. Sin cambios en recursos ni en la secuencia de animación.
- `cd03587`: durante el acceso, Cancelar queda asociado al estado mediante `aria-describedby`, y el texto se establece antes de enfocar el botón. Se conserva la cancelación y el retorno de foco.
- Chromium local: regresiones de intro con audio simulado, movimiento reducido y acceso/espera (IPC simulado) aprobadas. Pasaron `npm run check` y el build web del port. Sin OAuth, prueba auditiva, lector de pantalla real ni Actions. Sigue abierta la comparación nativa de la intro y de la espera, incluidos sus recursos visuales.

### P4 · Lote local de acceso y errores (Windows)

- Sobre `ec84584`, tres comprobaciones aprobadas: (1) WebView2 comparó Acceso con Electron v1.1.12 y verificó la navegación por teclado y el retorno del foco; (2) WebView2 verificó catálogo ausente y ajustes TOML inválidos, con cierre por Enter; (3) Chrome verificó espera/cancelación de Microsoft con IPC simulado.
- Evidencia local: `.atl/p4batch-e96c16/` (perfiles aislados, sin OAuth ni Actions). No acredita paridad de la espera con Microsoft real ni del prólogo completo.

### P4 · Estado del servidor en Windows

- `d8c5f98`: Inicio QA consulta desde Rust el estado del servidor seleccionado en Nebula. Arcade muestra «En línea» y jugadores, «Sin conexión» o «Sin servidor»; no consume sesiones ni bloquea Jugar. La dirección sale del catálogo, no del renderer, y se rechazan destinos locales.
- QA local: 58 pruebas de biblioteca y 10 del binario; Clippy y build Tauri aprobados. Chrome verificó `0/20`, estados y respuestas obsoletas. WebView2 verificó IPC nativo, el estado sin conexión y selección/foco tras guardar y reiniciar. Las tres pruebas opcionales de Java no se repitieron.
- `7527b73`: la prueba opcional `status-live` pasó con un perfil QA nuevo y sin catálogo sembrado. WebView2 mostró «En línea» y un conteo válido para AxiosMC-1.21.1 después de descargar Nebula 1.0.116. Sin OAuth, lanzamiento de Minecraft ni Actions.
- **Siguiente:** comparación nativa de marco, intro y acceso, incluida espera y error. Quedan abiertos skin, Discord y DNS SRV; el catálogo actual contiene un servidor con puerto explícito.

### P4 · Selección de shaderpacks de Iris en Windows

- `d4f5cc402204dc5ccbc10f1f87aeb520d0697c7c`: Ajustes lista ZIP y carpetas de shaderpacks de la instancia con Iris activo; guarda la selección o la desactiva sin cambiar el paquete ni otras propiedades de Iris. Rechaza archivos ajenos a la instancia y no edita una configuración gestionada por Nebula.
- [QA local de Iris](UI05_P4_VISUAL.md#selector-de-iris-en-windows): 56 pruebas de biblioteca, 10 del binario, Clippy y WebView2. Se conservó la selección tras reiniciar y se comprobó la desactivación conservando la propiedad de color. Falta probar renderizado en Minecraft con ZIP real; Actions permanece deshabilitado.

### Windows · Plan NeoForge del catálogo real verificado

- `3fd55a3ac3887068f4d3330b13c47c29fc1ca228`: la descarga se detenía al publicar una biblioteca Guava en una ruta de 282 caracteres. Se reprodujo el error nativo 3 y se corrigió preparando temporales y destino con rutas extendidas de Windows. Pasaron las nueve pruebas de descargas, incluido rechazo de colisiones sin checksum.
- [Prueba real](UI05_P4_VISUAL.md#preparación-neoforge-con-el-catálogo-real): catálogo 1.0.116 y HotSpot 21 aceptaron el plan de AxiosMC (82 entradas de classpath, 8 de módulos, 98 mods), con RAM 2048/4096 MiB y G1 75/15. La prueba limpió el archivo de argumentos. Sin inicio de Minecraft, OAuth, servidor de juego ni release; Actions continúa deshabilitado.

### P4 · Mods locales de NeoForge en Windows

- `1078bf315d998885fdc51e6c2fb8c7edb2a3a6a7`: Mods lista JAR locales de la instancia activa y alterna `.disabled`; preserva los módulos gestionados por Nebula y rechaza colisiones sin reemplazar archivos. Añade solo una feature al `windows-sys` fijado, sin cambios al lockfile.
- [QA local](UI05_P4_VISUAL.md#mods-locales-en-windows): 54 pruebas de biblioteca, 10 del binario, Clippy y recorrido Cuenta/Ajustes/Mods en WebView2. El cambio sobrevivió al reinicio y se comprobó el nombre en disco con un JAR sintético. Actions está deshabilitado por la pausa solicitada, sin reactivación automática.
- **Siguiente:** validar un JAR real dentro de Minecraft con perfil QA autorizado. El selector de Iris y la comprobación del plan NeoForge tienen evidencia separada en los cortes anteriores de este relevo.

### P4 · Carpetas locales por servidor en Windows

- `58862ff188b6977125a5521c8de881ed12272698`: «Agregar Mods» y el botón `+` de Shaderpacks solicitan al backend las carpetas de la instancia activa. Rust valida el servidor y el tipo, rechaza enlaces/puntos de reanálisis bajo el directorio de juego y no reemplaza archivos. No se exponen rutas al renderer ni se modifica el almacén de Nebula.
- [QA de Mods](UI05_P4_VISUAL.md#carpetas-locales-por-servidor): build Tauri, 53 pruebas de biblioteca y 10 del binario, Clippy y comparación de geometría de Cuenta/Ajustes/Mods en WebView2. El IPC rechazó un servidor obsoleto y un tipo que pretendía salir de la instancia. No se abrió el Explorador en la fixture.
- **Siguiente:** listar y activar mods locales y comprobar cómo selecciona shaders la versión de Iris que trae AxiosMC. Mantener esos cambios separados de los mods requeridos de Nebula.

### P4 · Enlaces externos y prueba del plan NeoForge en Windows

- `026282f82fd0cc65c4e11e644c95bed64ea72c8b`: restaura los cinco enlaces oficiales del pie de Arcade y los destinos del proyecto/soporte en «Acerca de». Pasaron la compilación Tauri, la regresión de acceso con IPC simulado y el [recorrido de WebView2](UI05_P4_VISUAL.md#enlaces-externos) con rechazo nativo de un ID desconocido. No se abrieron páginas de terceros.
- `3fc38583bc99e03887eabd79081d3f8f1631aa8f`: comparte la preparación de Jugar con una prueba explícita de Java, RAM y G1 en el pack real sin credenciales. El catálogo remoto 1.0.116 se leyó correctamente, pero la preparación falló antes de ejecutar Java con el error genérico del launcher. La [prueba de diagnóstico](UI05_P4_VISUAL.md#preparación-neoforge-con-el-catálogo-real) conserva la caché aislada de QA para no repetir todas las descargas. No equivale a arrancar el juego.
- **Siguiente:** recoger el resultado de la prueba y continuar Mods/Ajustes: archivos locales y shaderpacks por instancia. OAuth, lanzamiento autenticado, servicios y actualización firmada no quedan cerrados por este corte.

### P4 · Perfil JVM G1 por servidor en Windows

- `afdc6555be24e0f4f72126eda5d34baf0ea33149`: Java en Ajustes QA permite modo automático o G1 personalizado con pausa objetivo y reserva. **Hecho** guarda la preferencia por servidor en la misma transacción que memoria y resolución. Automático no agrega flags ni cambia el comportamiento de perfiles existentes. No se acepta texto libre, opciones experimentales, agentes ni rutas desde este control.
- El plan común de Jugar exige HotSpot 21+ y detiene el lanzamiento si el pack selecciona un recolector incompatible; no quita flags de Mojang, NeoForge o Nebula para forzar G1. [Evidencia Windows](UI05_P4_VISUAL.md#perfil-jvm-g1-por-servidor): WebView2 rechazó un valor fuera de rango sin escribir, mantuvo perfiles independientes y persistió tras reiniciar; el retorno a automático solo limpió el servidor activo. Procesos sintéticos con HotSpot 21 y 25 confirmaron valores efectivos de heap, G1, pausa y reserva. Pasaron 52 pruebas de biblioteca, 9 del binario, Clippy y `npm run check`.
- **Siguiente:** comprobar el plan NeoForge del candidato Windows con Java, memoria y G1 personalizados, empezando por verificación sin credenciales. Ejecutar Minecraft real solo con un perfil QA cuya autorización se confirme; mientras tanto continuar los demás pendientes de P4. No se midió rendimiento, no se ejecutó Minecraft en este corte y el modo automático de memoria frente a v1.1.12 sigue pendiente.

### P4 · Elegir Java por servidor en Windows

- `5097b9e63db85edb974176b90490d5142fd95597`: Ajustes QA abre el selector de archivos nativo. Rust valida la instalación local y el rango del servidor activo sin ejecutar Java; una selección de `javaw.exe` se normaliza a `java.exe`. Se guarda al confirmar el diálogo; «Usar selección automática» retira solo la preferencia activa. Al jugar, los modos unido y desacoplado revalidan la selección, y si dejó de servir, devuelven el diagnóstico sin instalar ni elegir otro runtime en silencio. [ADR-008](DECISIONS.md#adr-008--selección-de-java-mediante-diálogo-nativo-aceptada-para-windows) registra los límites y licencias.
- [QA Windows](UI05_P4_VISUAL.md#selector-nativo-de-java): WebView2 + selector nativo pasaron cancelación, rechazo de Java 25 en un pack de Java 21, elección compatible, persistencia tras reiniciar y retorno a automático. Formato, Clippy, 51 pruebas de biblioteca, 8 del binario y `npm run check` pasaron. Los ejecutables eran fixtures; no se ejecutó Minecraft en este corte.
- **Siguiente:** opciones JVM seguras (sin texto arbitrario convertido en flags), y prueba con Minecraft real usando selección y memoria personalizadas desde el candidato Windows. No se incorporaron permisos de diálogo ni de archivos al renderer. Otras plataformas siguen fuera de esta validación.

### P4 · Memoria JVM por servidor en Windows

- `ca738cbb866d1052762cea8ed4bd3a65641ef45d`: Java en Ajustes QA permite elegir memoria inicial y máxima en MiB por servidor o volver a automático. **Hecho** guarda el cambio con el resto de los ajustes; Escape o cambiar de servidor descarta el borrador de memoria. El modo automático conserva el dimensionamiento anterior de la JVM para perfiles sin personalización.
- Rust rechaza un servidor distinto al activo, un valor inicial por debajo del mínimo del pack o superior al máximo, y un máximo superior al límite físico del equipo con reserva para Windows. La validación al lanzar usa el mismo criterio. Los modos unido y desacoplado comparten el plan que inserta `-Xms` y `-Xmx` antes de la clase principal. Se declaró acceso directo a `windows-sys 0.61.2` (MIT OR Apache-2.0, ya fijado transitivamente) solo para consultar memoria física.
- [QA Windows](UI05_P4_VISUAL.md#memoria-jvm-por-servidor): WebView2 verificó límites, rechazo sin escritura, guardado separado, reinicio y retorno a automático. Un proceso real de Java 21 verificó 512/768 MiB mediante los parámetros efectivos de HotSpot, con una clase sintética y sin credenciales. Pasaron formato, Clippy, 51 pruebas de biblioteca, 7 del binario y `npm run check`; la prueba Java se ejecutó aparte.
- **Siguiente:** selección de un ejecutable Java por servidor mediante selección local validada, y opciones JVM sin aceptar comandos arbitrarios desde el renderer. Quedan abiertas la política automática de memoria frente a v1.1.12, la paridad de los controles de Java y la prueba de un juego real con la memoria configurada. No se validaron otras plataformas en este corte.

### P4 · Acerca de y Java del servidor en Windows

- `49036e501bbab8d94c637f7c2186593464beda5b`: «Acerca de» usa el nombre y la versión que devuelve Tauri, con permisos limitados a esos dos campos. Java muestra rango, versión sugerida, memoria del catálogo y si se usaría Java local, Temurin gestionado o una instalación durante Jugar. La consulta no ejecuta binarios, no instala y no envía rutas del equipo al renderer.
- La vista y Jugar comparten el plan de selección en Rust. Si Nebula no especifica el requisito completo, la consulta usa el manifiesto de la versión de Mojang, sin pedir el índice de assets; si el contrato de Nebula está completo, funciona sin red.
- [QA Windows](UI05_P4_VISUAL.md#acerca-de-y-java): `node tests/arcade-p4-visual.mjs .atl/arcade-info-comparison -info2 info` pasó en WebView2 con catálogo y metadatos Java sintéticos. Verificó la versión nativa, el cambio de servidor y las tres fuentes de Java; también pasó el modo `workspace`. Referencia Electron y WebView2: paneles `(214, 22, 766, 530)` a 125 %. Pasaron 5 unitarias Java/preparación, 6 del binario, formato, Clippy y `npm run check`.
- **Siguiente:** cablear la memoria JVM por servidor de forma verificable; luego selección de ejecutable y opciones JVM sin aceptar comandos arbitrarios desde el renderer. Quedan abiertos los enlaces, las notas reales y las actualizaciones de «Acerca de», además de la comparación completa de la pestaña Java. No se lanzó Minecraft en este bloque.

### P4 · Espera de Microsoft y errores de arranque

- `dd7ec261772ce986b8fd39bc210cd00aa2b2925a`: el acceso QA muestra «Esperando a Microsoft...» y conserva Cancelar mientras la operación está pendiente. No se importó el spinner heredado ni se cambió la autenticación. El arranque compartido retira preparación al fallar, muestra el error correcto y enfoca Cerrar.
- [Evidencia Windows](UI05_P4_VISUAL.md#espera-de-microsoft-y-fatal-de-arranque): WebView2 pasó catálogo ausente sin caché y TOML inválido (sin forzar el error por argumento). Enter en Cerrar terminó ambos procesos con código 0. Edge con IPC simulado pasó espera, bloqueo de doble intento, cancelación y retorno de foco, además de las regresiones de cuentas y servidor. Compilaron la entrada de QA y la normal; pasó `npm run check`.
- **Siguiente:** revisar destinos pendientes de Ajustes en P4, empezando por «Acerca de» (identidad y versión reales) y Java (runtime efectivo y contrato por servidor). [Orden de aceptación de Windows](MIGRATION_PLAN.md#aceptación-de-windows-primero). Quedan pendientes la comparación nativa de espera con una operación Microsoft controlada, el spinner, la igualdad del fondo fatal y la paridad completa. No se usaron credenciales ni se midieron esfuerzo/tokens.

### P4 · Cuenta, Minecraft y Mods en el espacio original de Ajustes

- Implementación `8523d92d5dd6fe0b2b23bcc9b7153e333f65ee82`. Portadas sin cambios las hojas propias `app/assets/css/squad-arcade-settings.css` y `squad-arcade-settings-mods.css` de `bb83228` (alta `e5b76fe`; blobs `891a5ffd` y `2033e014`). El resto usa marcado de adaptación y controladores propios; no se importaron el borrador mixto de `settings.ejs`, fuentes ni gestores Electron. La entrada de producción y el backend quedan intactos; los demás borradores locales no se confirmaron.
- [WebView2 en Windows](UI05_P4_VISUAL.md#cuenta-minecraft-y-mods--segunda-comparación): mismo rectángulo de panel que Electron en las tres pestañas, sin scroll del documento. `node tests/arcade-p4-visual.mjs .atl/arcade-workspace-comparison -workspace5 workspace`: **PASS** para navegación, foco, validación de resolución, descarte y guardado, y persistencia de un opcional y del ancho al reiniciar. Perfil QA aislado y sintético. Pasaron también la compilación web normal, `npm run check` y las regresiones de cuentas y selector con IPC simulado en Edge.
- **Siguiente:** comparar el fatal de distribución y el estado de espera de Microsoft con el original usando fixtures separados; revisar luego las animaciones, idiomas y apariencia de Ajustes. Java, Acerca de, Actualizaciones, mods locales y shaderpacks siguen pendientes en el port. No se probó OAuth, Minecraft ni otras plataformas en este corte. Esfuerzo y tokens sin medición fiable.

### P4 · Selector de servidores con tarjetas en QA

El selector de QA recupera la lista de tarjetas, la descripción y el fondo desenfocado. Con el mismo fixture a 980 × 552 CSS y 125 %, su rectángulo `(296,70; 88,25; 386,60; 397,50)` coincide con Electron v1.1.12. Aún difieren la tipografía, el sello local de respaldo y la sombra del diálogo.

`node tests/arcade-p4-visual.mjs .atl/arcade-server-comparison -server server`: **PASS**. En WebView2, cambiar con flechas no escribió ajustes; Cancelar y Escape conservaron el servidor; Seleccionar guardó el nuevo servidor, volvió el foco al botón de origen y el reinicio restauró la tarjeta seleccionada y su foco al abrir. `cargo test --manifest-path src-tauri/Cargo.toml --locked --bin mcsquad-launcher`: 6 aprobadas. No se usaron cuentas reales.

**Relevo de ese corte:** Cuenta y Ajustes/Mods. La entrada de producción, las pruebas multiplataforma y los borradores locales restantes no cambiaron.

### P4 · Composición original de Acceso en QA

Se amplió Acceso al área completa bajo el marco, se recuperaron el fondo atenuado, el título centrado de una línea y el botón Microsoft con marca decorativa, sin cambiar IPC ni la entrada normal. En [la comparación puntual](UI05_P4_VISUAL.md#acceso--segunda-comparación) a 980 × 552 CSS y 125 %, la superficie coincidió exactamente. El botón conservó 256 × 50 CSS y quedó a 0,01 px de diferencia horizontal y 0,19 px vertical respecto a Electron v1.1.12. La fuente de sistema sigue difiriendo de Avenir.

`node tests/arcade-p4-visual.mjs .atl/arcade-access-comparison -access access`: **PASS** para captura sin sesión y recorrido nativo Tab → Microsoft → cuentas guardadas, Enter → lista, Escape → foco restaurado. Se usó un perfil aislado con datos sintéticos, sin OAuth. Capturas y métricas quedan locales.

**Siguiente:** Servidores, Cuenta y la composición original de Ajustes/Mods siguen pendientes.

### P4 · Comparación visual y arrastre en Windows

[Comparación por pantalla](UI05_P4_VISUAL.md) con Electron v1.1.12 y WebView2 a 980 × 552 CSS y 125 %. Se reutilizó Inicio y se capturaron seis pantallas más del original y nueve estados de QA. Inicio conserva cinco rectángulos con delta 0 CSS; la apariencia de Acceso, los selectores y Ajustes/Mods aún no tiene paridad.

- La segunda pasada de `tests/arcade-p4-visual.mjs` pasó los nueve estados sin scroll del documento: preparación pegada al marco en y=22 y Mods al inicio (`scrollTop = 0`).
- `tests/arcade-frame-drag.ps1` pasó desde el título y el espacio vacío: `(84,54)` píxeles físicos en ambos casos, sin redimensionar. No se repitió la prueba de los cuatro botones.

**Siguiente:** recuperar la composición original de Acceso y de las pantallas de Cuenta, Ajustes y Mods usando estas parejas como referencia. No sustituir todavía la entrada normal.

### P4 · Marco propio y controles nativos de ventana

El build integrado de QA conserva el alto de 22 px y conecta minimizar, maximizar, restaurar y cerrar al puente existente, con iconos propios y foco visible. No incorpora el marco heredado ni cambia la entrada normal.

- `npm run tauri -- build --debug --no-bundle --config tests/arcade-port/frame.conf.json` genera `src-tauri/target/debug/mcsquad-arcade-frame-qa.exe`.
- `tests/arcade-frame-window.ps1 -Exe src-tauri/target/debug/mcsquad-arcade-frame-qa.exe`: **PASS** en Windows/WebView2. UI Automation invocó los controles; Win32 confirmó maximización, restauración y minimización, y Cerrar terminó el proceso con código 0. Se usó el estado de error forzado, sin cuenta.

No se comprobó el arrastre ni se certificó la paridad visual o de controles en macOS y Linux.

### P4 · Selección de mods opcionales por servidor

Mods permite cambiar los módulos Forge opcionales del catálogo activo. Rust rechaza módulos obligatorios, hijos indisponibles y cambios para otro servidor. La selección se guarda por servidor y llega al mismo plan NeoForge en los modos unido y desacoplado. No cambia la reparación de artefactos: puede descargar un mod desactivado, pero el plan no lo carga.

- Rust: 6 pruebas del binario pasaron, incluidas persistencia y validación de servidor y módulo. También pasó `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib creates_a_mod_list_for_required_and_selected_optional_mods_only`.
- WebView2: `node .atl/arcade-startup-native.mjs --mods` confirmó guardado y foco; `node .atl/arcade-intro-native.mjs --mods` confirmó que la casilla se restaura después de reiniciar. Se usó un catálogo saneado, cuenta sintética y el binario QA de `.atl/arcade-mods.conf.json`.

- **Juego real (Windows, base `8acb08d`):** el [recorrido actualizado](UI05_IPC_QA.md) desactivó un mod opcional por IPC, abrió NeoForge y comprobó que la lista usada por el lanzamiento lo omitió y conservó 97 mods. El cierre fue normal, sin Java hijo ni directorio temporal de sesión; se restauraron los ajustes iniciales del perfil QA. Mods locales y shaderpacks siguen pendientes.

### P4 · Ajustes persistentes y Mods del catálogo en QA

El build integrado conecta los ajustes de ventana de Minecraft, pantalla completa, autoconexión, ejecución desacoplada, intro y los cuatro temas al archivo de ajustes propio. Los parches preservan el servidor elegido y los demás valores. Mods muestra los módulos requeridos y opcionales del servidor elegido en solo lectura; no modifica instalaciones ni shaderpacks. El build normal conserva su entrada actual.

- `cargo fmt --manifest-path src-tauri/Cargo.toml --check` y `cargo test --manifest-path src-tauri/Cargo.toml --locked --bin mcsquad-launcher`: 5 pruebas aprobadas. Cubren persistencia parcial, validación y proyección de módulos sin rutas de archivos.
- Windows/WebView2: `node .atl/arcade-startup-native.mjs --preferences` verificó la lista de mods del catálogo y guardó ancho `1440`, pantalla completa y tema Nether sin perder el servidor. `node .atl/arcade-intro-native.mjs --integrated` confirmó que el tema se restaura, que Ajustes puede reactivar la intro, que el motor reproduce el audio y que la intro vuelve a omitirse al guardar esa preferencia y reiniciar. Perfil aislado y cuenta sintética.

No se comprobó el efecto de pantalla completa, autoconexión o modo desacoplado al iniciar un juego en este corte. El marco, la paridad visual, la edición de mods y las plataformas restantes siguen pendientes.

### P4 · Acceso y selector de servidor en QA

El build integrado conserva el acceso y las cuentas guardadas, y el selector de servidor ahora distingue una elección provisional de una confirmada. Cancelar restaura el servidor anterior sin llamar a Rust; confirmar guarda una sola vez y devuelve el foco al disparador.

- Edge: `tests/arcade-port/access-check.html` pasó con IPC simulado. Cubre acceso con una cuenta guardada, cambio provisional sin escritura, descarte, confirmación y foco.
- Windows/WebView2: el build de `.atl/arcade-access.conf.json` y `node .atl/arcade-startup-native.mjs --access` pasaron con cuenta sintética y catálogo saneado. La selección cancelada no se guardó; la confirmada escribió `selected_server = "qa-secondary"` y devolvió el foco. No se inició sesión en Microsoft ni se lanzó Minecraft.

### P4 · Pantalla de arranque conectada al catálogo

El build integrado de QA muestra la pantalla de preparación de Squad Arcade mientras responde `initialize_launcher`, en lugar del encabezado anterior. Usa la hoja de estilos original de `bb83228` (objeto Git idéntico) y conserva el acceso y el error fatal existentes. La entrada normal no cambia.

- **Windows/WebView2:** `node .atl/arcade-startup-native.mjs`, perfil aislado `com.mcsquad.arcade-startup-qa` y movimiento reducido. Con una conexión demorada en bucle local, se observó «Preparando launcher» mientras el catálogo estaba pendiente. Al rechazar esa conexión, el catálogo saneado en caché llevó al acceso y ocultó la preparación. El arranque con `--preview-startup-error` mostró el error fatal y también retiró la preparación. Ambos procesos cerraron con código 0.
- Binario local: `npm run tauri -- build --debug --no-bundle --config .atl/arcade-startup.conf.json`. Usa el frontend `arcade-ipc`; el marco y las demás pantallas del borrador P4 no se incorporan en este corte. También compilaron los frontends QA y normal desde una copia del índice, sin los cambios locales pendientes.

**Siguiente:** validar acceso y overlays de P4 con perfiles sintéticos. No se verificó paridad visual completa.

### P4 · Intro original y regresión de teclado

Se incorpora el primer corte de la intro: plantilla adaptada de `app/welcome.ejs`, lógica visual de `app/assets/js/scripts/welcome.js`, CSS y WAV originales de `bb83228`. El CSS y el WAV coinciden con los objetos Git de referencia. Este corte no incorpora el marco ni cambia la entrada normal.

- El botón Continuar conserva el bloqueo hasta que el launcher esté listo y recibe el foco al habilitarse si nadie lo movió. El caso importa especialmente con movimiento reducido, cuando la intro termina antes de que responda el arranque.
- `npm run dev -- tests/arcade-port --host 127.0.0.1 --port 4178 --strictPort` y `/intro-check.html` en Edge con movimiento reducido: `PASS: Arcade intro regression`. Comprueba espera, foco, continuación y guardado simulado una sola vez.
- `npm run tauri -- build --debug --no-bundle --config tests/arcade-port/p4.conf.json` compiló el borrador integrado local con el WAV empaquetado.
- **WebView2 nativo en Windows, sobre `e37c10e` y el borrador P4 local:** `node .atl/arcade-intro-native.mjs` pasó con perfil nuevo `com.mcsquad.arcade-p4-qa`, catálogo saneado y sin cuenta. En movimiento normal, el audio sin silenciar avanzó a `0,223 s` durante la intro. «No volver a mostrar esta introducción» guardó `show_intro = false` por IPC; tras cerrar normalmente y reabrir, apareció la pantalla de acceso sin la intro. Ambas ejecuciones cerraron con código 0. Se comprobó reproducción en el motor, no la salida física de audio.

**Siguiente:** continuar con las pantallas restantes de P4. La prueba nativa de la intro no certifica la paridad visual ni las demás pantallas.

### P4 · Autorización del material propio y revisión de los bloques heredados

Base de revisión `6aa5e9e`, rama `codex/port-frontend-original`. El borrador local incorporaba marco, intro, acceso, overlays, cuenta, Mods y Ajustes en el build QA. Esta revisión no certificó el port ni modificó la entrada normal.

El titular ratificó la autorización de uso, adaptación y subida para todo el material de su autoría en MCSquad, no solo para Inicio. Esto incluye el audio propio de Arcade y no requiere confirmaciones por archivo. Sigue vigente ADR-006 para el código de terceros y se conservan los avisos legales aplicables.

| Bloque | Evidencia y límite |
|---|---|
| Marco y CSS base | `tests/arcade-port/frame.html` comparte marcado con `app/frame.ejs` de la referencia fijada `bb83228` (alta `582ea96`, atribuida en Git a Daniel Scalzi). `legacy-shell.css` conserva reglas de marco de `app/assets/css/launcher.css`. El aviso MIT del borrador no modifica ADR-006. |
| Pantallas mixtas y audio | `overlay.ejs`, `settings.ejs`, `loginOptions.ejs` y `waiting.ejs` preceden al cambio Arcade `e5b76fe`; falta separar bloques propios de heredados. El WAV se incorporó en `e5b76fe`, coincide con el objeto Git de la referencia y queda cubierto por la autorización ratificada para el audio propio. |
| Rust | `cargo test --manifest-path src-tauri/Cargo.toml --locked --bin mcsquad-launcher`: 5 aprobadas, incluidas preferencias y proyección de módulos, sobre el borrador local. No se ejecutó la ventana P4 ni se validó fidelidad visual. |

Los bloques restantes del borrador requieren la validación nativa por pantalla y la actualización de la matriz. P3 sigue siendo el último corte integrado validado.

### P3 · Inicio original integrado y NeoForge verificado

Base limpia `4cbba4d0c0921cd6d7fe130f1914fdbb7dd9c56b`. El [build QA de P3](UI05_IPC_QA.md) monta el Inicio portado sobre el arranque y el controlador de cuentas existentes. Lee el catálogo y la cuenta por IPC, conserva la selección y activa Jugar sin pasar credenciales ni argumentos Java al renderer. No se cambiaron comandos Rust, permisos ni la entrada normal: el prototipo sigue disponible.

**Windows/WebView2:** el selector del Inicio original guardó AxiosMC-1.21.1; Jugar quedó bloqueado mientras arrancaba el proceso Java hijo. NeoForge 21.1.248 sobre Minecraft 1.21.1 abrió en el perfil QA con autoconexión desactivada. Tras el cierre normal, la vista mostró «Minecraft se cerró.», el log registró `Stopping!` y no quedaron Java hijo ni directorios temporales de sesión. La regresión de cuentas con IPC simulado pasó; el build final confirmó selección tras reinicio y restauración de foco del selector. Evidencia saneada en `.atl/arcade-ipc-evidence`; no se publicaron logs originales ni datos de cuenta.

**Siguiente:** P4, portar las pantallas y los controles restantes. No retirar el prototipo ni cerrar UI-05/F1 todavía. No se midieron tokens ni esfuerzo con fiabilidad.

### P2 · Inicio original demostrado en WebView2

Sobre el port `45bcdac`, el ejecutable Tauri QA mostró Inicio original con ArcadeQA, AxiosMC, Minecraft 1.21.1 y pack 5.1. La [prueba nativa y comparación](UI05_PORT_QA.md) cubre seis capturas de ventana completa y teclado en Tema. Jugar quedó en `(21,6; 420; 936,8; 84)` CSS medido por accesibilidad nativa, con diferencia máxima de 0,8 px frente a Electron. Se comprobó que el CSS y los siete recursos coinciden por objeto Git con la revisión de origen; el build normal mantiene su entrada anterior.

**Siguiente P3:** integrar el Inicio portado detrás de un corte de QA con `initialize_launcher`, `list_accounts`, `select_server` y `launch_game` existentes. Probar estados, errores, cancelación y bloqueo primero sin credenciales; usar cuenta QA autorizada para comprobar el lanzamiento y cierre real antes de retirar el prototipo. P4 y cierre de UI-05/F1 pendientes. No hay cambios en Rust, IPC, credenciales ni paquetes publicados.

### P0–P1 · Autorización del titular y primer arranque nativo

El titular de MCSquad confirmó que autoriza adaptar y subir su código Arcade y sus recursos gráficos propios de `bb83228`. Se aplica solo al material propio listado abajo. No se incorporaron código de Helios, el marco de `frame.ejs`, las hojas base heredadas, ni binarios de fuentes de terceros; ADR-006 sigue vigente.

| Origen en `bb83228f65b2aaee4faa44af55bb48462ebf60a7` | Uso en `tests/arcade-port/` |
|---|---|
| `app/landing.ejs`, sección Arcade (2–107) | DOM y contenido originales; sin contenedor ni scripts de escritorio heredados, solo cierres estructurales en el marcado mixto. Enlaces resueltos desde las claves `landing.media*URL` del original, sin navegación externa en QA. |
| `app/assets/css/squad-arcade.css` | Cascada original íntegra. `base.css` aporta el contenedor y el marco de 22 px a partir del marco propio existente, no de `launcher.css`. |
| `app/assets/js/scripts/squad-arcade.js` 17–19, 25–34, 39–42, 48–111, 123–135, 147–156, 205–238, 458–477 | Entrada, tema, foco y reacción de Jugar extraídos. Sin persistencia ni gestores de escritorio. Adaptador local solo para datos de prueba. |
| `app/assets/images/{SealCircle.png,backgrounds/0.jpg,icons/{github,discord,instagram,x,youtube}.svg}` | Originales autorizados, sin modificación. El sello cubre el icono de servidor y el P1 usa el respaldo textual original sin solicitar skin. |
| `animejs@4.5.0` (MIT) | Misma versión que la referencia, fijada como dependencia de compilación. Aviso del paquete exacto en `public/THIRD_PARTY_NOTICES.txt`, incluido en el frontend QA. No se añadió el visor 3D ni sus dependencias. |

`npm run tauri -- build --debug --no-bundle --config tests/arcade-port/tauri.conf.json` produjo `src-tauri/target/debug/mcsquad-arcade-port-qa.exe`. El binario abrió el Inicio original con ArcadeQA y AxiosMC simulados; no replica ni lee sesiones, no inicia Minecraft y la vista QA no invoca comandos nativos. El build de producción mantiene su entrada y no incluye esta vista. Captura/estados comparativos y QA de foco en P2; no se declara paridad final.

### P0 · Registro previo a la autorización

Base del relevo `830963f`, respaldo remoto `backup/pre-port-830963f`. [Auditoría `6a843a4`](FRONTEND_AUDIT.md): se verificaron los 99 archivos de app/ por tipo en `bb83228`, procedencia de los bloques clave, dependencias y comandos actuales. Las notas de bloqueo siguientes describen ese momento, no el estado actual.

Reanudación en `D:\MCSquadLaunchers\ProdV2`, rama `codex/port-frontend-original`, base limpia `6e2ab1ee5a33ea6141e87ec5792348759c8eee8b`. El commit de esta entrada añade únicamente QA y seguimiento. Fuente verificada en lectura local: `bb83228f65b2aaee4faa44af55bb48462ebf60a7`.

| Bloque de Inicio (relativo a `app/`) | Decisión antes de incorporar |
|---|---|
| `landing.ejs` 1–107, 110 | Confirmar procedencia y permiso del marcado Arcade propio y de cualquier bloque base necesario. No incluir las cargas de scripts de 108–109. |
| `assets/css/launcher.css` y `assets/css/squad-arcade.css` | Confirmar el alcance de las reglas base imprescindibles y de la cascada Arcade. No importar la hoja base completa, fuentes ni fondos heredados. |
| `assets/js/scripts/squad-arcade.js` | Confirmar procedencia y permiso de los bloques visuales de tema, entrada y foco identificados en la auditoría. Excluir Electron, Node y gestores de escritorio; inyectar datos sintéticos solo en QA. |

Se solicitó acreditar alcance de adaptación y redistribución, por bloque y con sus avisos. El aviso MIT general de la referencia no resuelve la procedencia de los bloques mixtos bajo ADR-006. No se copiaron código ni recursos de la referencia. El sello, los SVG, las fuentes y las imágenes sin permiso siguen retenidos según el [inventario](UI05_ASSET_INVENTORY.md).

**QA independiente:** `node tests/arcade-port-baseline.mjs src-tauri/target/ui05-evidence` validó los dos PNG/JSON locales de Electron ya documentados en [Entrega A](UI05_ARCADE_A.md), sin repetir la ejecución. Confirma 1225 × 690 PNG, 980 × 552 CSS al 125 %, descripción, ArcadeQA y rectángulo de Jugar. Pasó formato/lint del script; un candidato simulado con +2 px en Jugar se rechazó. Las capturas siguen locales, fuera de Git; la referencia sin red no mostró skin ni icono remoto.

**Siguiente:** con el permiso acreditado, montar P1 solo en QA y mantener la entrada de producción. Para P2, pasar el directorio del port como segundo argumento al comparador: pares `ready-{no-preference,reduce}.png/json`, con los mismos campos de la referencia y `scroll: [ancho, alto]`. Los deltas por zona no sustituyen la revisión visual de la ventana completa. Verificar aparte visibilidad y foco por teclado, servidor ausente, sesión ausente y ausencia de errores de dependencias de escritorio. Sin captura del port: P1–P2 pendientes; P3–P4 no iniciados. Esfuerzo y tokens sin medición fiable.

## Historial anterior a ADR-007 · no ejecutar sus próximos pasos

**UI-05 · OAuth real confirmado:** el usuario vio la página de confirmación de la versión `75c7b6c` y el perfil QA aislado registró una cuenta activa. `fce846c` localiza en español las respuestas del navegador, con voz de MCSquad Arcade y sin anunciar que la sesión terminó antes de que el launcher la valide. Pasaron las 10 pruebas de autenticación; la regresión comprueba texto UTF-8 y longitud en bytes. Siguiente: seleccionar el servidor real, abrir NeoForge y verificar su cierre normal y limpieza antes de C.

**UI-05 · Entrega B (`75c7b6c`):** durante QA de OAuth el navegador mostró un error aunque el perfil aislado pasó a tener una cuenta activa. Se reprodujo en Windows que el callback respondía después de recibir solo la línea HTTP inicial. Ahora espera las cabeceras completas con límite y conserva la validación y el intercambio existentes. Diez pruebas de autenticación y Clippy de la biblioteca aprobados; la regresión descarta una petición truncada sin consumir el intento y comprueba la recepción completa del 200 al enviar una petición válida con cabeceras largas. Falta repetir OAuth real en navegador con el binario corregido antes de ejecutar NeoForge.

**UI-05 · Entrega A (`c005d10`):** [comparación nativa y reproducción](UI05_ARCADE_A.md). Inicio autenticado reconstruido como composición completa a partir del trabajo local revisado, sin cambiar `launch_game`. Seis capturas Tauri (listo, servidor ausente y sin cuenta, ambos modos de movimiento) y dos capturas Electron a 980 × 552 CSS / 125 %. Compilación web y binario QA, formato/lint incremental y prueba Rust del selector aprobados. B iniciado: recorrido Tab, diálogo de cuenta y selección por IPC con escritura de ajustes verificados. Paridad y UI-05 siguen abiertas. Se mantiene el [orden de recuperación](ARCADE_ROADMAP.md).

F0–F5 en curso. Los instaladores de F6 son evidencia de QA, no cierre de fase. La siguiente entrega es recuperar la pantalla principal autenticada de Squad Arcade en Windows según el [corte UI-05](PARITY_MATRIX.md#corte-de-aceptación-ui-05--windows). La evidencia existente y sus límites quedan registrados en la matriz; la actualización firmada y el rollback siguen pendientes según el [plan](MIGRATION_PLAN.md).

| Fase | Tareas verificables pendientes |
|---|---|
| F0 | Login y Java real verificados; faltan casos de cuenta no cubiertos, medición de reparación, licencias y completar el inventario. |
| F1 | Completar revisión visual, licencias de recursos y evidencia de la ruta normal en WebKitGTK. |
| F2 | Consulta real, arranque sin conexión y rutas de archivos reales verificados en Windows. Pendiente el arranque normal en WebKitGTK. |
| F3 | Verificar descargas, integridad, Maven, extracción segura, recuperación, Java e instalación limpia. |
| F4 | Comparar argumentos, reglas de plataforma, classpath, NeoForge y módulos; ejecutar juego real. |
| F5 | Verificar autenticación, cuentas, skins, mods, ajustes, estado y Discord con casos positivos y negativos. |
| F6 | Construir instaladores para los SO objetivo y probar instalación manual, actualización completa firmada y rollback; preparar candidato. |
| F7 | Ejecutar QA integral del candidato, auditorías de seguridad/licencias/identidad, comparación de rendimiento y revisión de paridad. |

## Sesión del 21 de diciembre de 2026 UTC

- Directorio `/workspace/mcsquad-launcher2`. Base `main` en `5c4c33e4150e3d3723b4a28e39a3328346e818fc`, clon limpio. Rama de trabajo `codex/f0-caracterizacion`. Bloque de caracterización publicado en `15052a46e2105424060da6ca7bfd396fc666b6fb`. La actualización de rendimiento se identifica con el commit que incorpora esta entrada.
- [Evidencias F0](F0_EVIDENCE.md). Lectura íntegra de AGENTS.md, README.md y documentación inicial, cuatro referencias fijadas, inventario inicial ampliado, catálogo real recuperado y saneado, tamaños de release contrastados, capturas Linux y tres mediciones de arranque y memoria.
- QA incremental del original. `npm ci --ignore-scripts --no-audit --no-fund` en una copia desechable y `npm test` con 2/2 pruebas aprobadas (render EJS localizado y API Adm-Zip). Advertencia de motor con Node 24/npm 11 frente a Node 26/npm 12 declarados. Se verificó también la comparación de los JSON con el lector original y la ejecución de la AppImage con perfil vacío y caché sembrada.
- Bloqueos de cierre F0. Hace falta autorización y acceso a una cuenta de prueba con Minecraft para caracterizar pantallas autenticadas y ejecutar Java. Para reutilizar fuentes, imágenes y audio hacen falta términos verificables de redistribución o autorización para tratar los recursos afectados. La reproducción del audio también requiere una salida disponible.
- GitHub informa visibilidad privada. El destino aprobado es público. El cambio de visibilidad queda pendiente de autorización para exponer el historial existente. Sin release.
- Siguiente tarea. Con los permisos indicados, completar el baseline original y el inventario F0 antes de incorporar la pantalla original en F1. Esfuerzo y tokens de sesión sin medición fiable.


## Continuación del 21 de diciembre de 2026 UTC

- Directorio `/workspace/mcsquad-launcher2`, rama `codex/f0-caracterizacion`, base de sesión `e260996efae63c4e8dc2194524b6e1a0625b84d8`, árbol inicial limpio. El SHA de este bloque se identifica por su commit Git.
- El usuario autorizó las pruebas de cuenta y aplazó el inicio de sesión manual. Se cerró el launcher de prueba y se eliminó el perfil temporal creado para el ingreso. Sin autenticación ni datos de cuenta registrados.
- QA incremental. Siete casos del lector original en HTTP local aprobados. Se verificaron los manifiestos Mojang 1.21.1 y 26.4.1 y NeoForge 21.1.248. Se ejecutó el constructor de argumentos original con entradas sintéticas, con cinco exclusiones de classpath confirmadas. Se corrigió la descripción previa del módulo sin MD5.
- Pendientes de F0. Ingreso interactivo, revisión de pantallas autenticadas, lanzamiento Java real con argumentos redactados, medición de reparación y autorización de redistribución de recursos. El ejercicio sintético sirve de referencia para F4. Repositorio aún privado y sin publicación de release. Esfuerzo y tokens sin medición fiable.

## Desarrollo autónomo del 21 de diciembre de 2026 UTC

- Directorio `/workspace/mcsquad-launcher2`, rama `codex/f0-caracterizacion`, base `f2cc8ecf3cc88188e9fd2ed6e1a230ffc2f56091` y árbol inicial limpio.
- El usuario pidió continuar sin intervención. F0 conserva pendientes las pruebas autenticadas y la autorización de recursos. Se inició F1 con el estado de error de distribución, reproducible sin cuenta ni recursos heredados.
- Se añadió la base de Tauri 2 y Vite+ con lockfiles, controles de ventana por IPC, permisos acotados a la ventana principal y QA en Linux sin publicación. La prueba muestra el error de distribución de forma deliberada. Usa tipografía del sistema e icono provisional propio. En fase F2 el núcleo de distribución deberá conducir los estados reales.
- Verificados `npm run check`, `npm run build` y `cargo fmt --check`. Compilación nativa, cierre por IPC y comparación visual pendientes en este bloque.

- El binario Linux x86_64 con frontend empotrado compiló en Debian 13 con WebKitGTK 2.54.3. La prueba de ventana local quedó limitada por el espacio del controlador de Docker, y se añadió la comprobación de cierre por IPC en GitHub Actions. La [comparación visual](F1_EVIDENCE.md) se ejecutó en Chromium a 980×552, escala 1.
- Se inició el contrato de F2 en Rust con Serde, fuera del código de ventana. El lector admite anidamiento, campos opcionales, selección de servidor principal, opcionalidad, exclusiones de classpath y rutas de artefactos. Cuatro pruebas sobre el fixture y rutas inválidas pasaron en el entorno local. La descarga, caché, configuración e integración con la vista quedan pendientes.
- F2 añadió HTTP con Reqwest y caché atómica en el directorio propio. La descarga válida se valida antes de reemplazar el archivo. HTTP 404 y JSON malformado conservan y usan la última copia válida. Pasaron ocho pruebas del núcleo Rust y Clippy sin avisos en un manifiesto aislado. Una prueba de solo lectura contra Firebase cargó 1.0.116, Minecraft 1.21.1 y 118 módulos de primer nivel. Quedan pendientes la integración con la vista, el respaldo en memoria durante refresco, los ajustes y las instancias.
- F2 incorporó ajustes TOML y rutas de aplicación, artefactos comunes e instancias, con escritura atómica compartida y valores iniciales del original. Pasaron 11 pruebas del núcleo Rust y Clippy en el manifiesto aislado. Quedan pendientes la conexión de estados reales a la ventana, la recuperación en memoria en refresco y la comprobación de archivos reales por instancia.

- F1 verificado en WebKitGTK 2.54.3 con ventana nativa de 980×552, captura y cierre por IPC con salida 0. La fuente provisional desplaza el botón y cambia los saltos de línea. La paridad visual de F1 queda pendiente de la revisión de recursos y fuentes. Las primeras pruebas gráficas de GitHub Actions fallaron al usar un identificador de ventana transitorio; se cambió a captura de la pantalla y búsqueda por geometría.
- F2 completó el respaldo de refresco en memoria cuando fallan la fuente remota y la caché de disco. El núcleo conserva el catálogo anterior y marca el origen en memoria. Pasaron 12 pruebas y Clippy en el manifiesto aislado. Se repitieron los checks de Vite+ y la build web. Pendientes la integración del núcleo con la vista y la validación de archivos instalados. F0 conserva la cuenta y los permisos de recursos como pendientes, sin solicitud de intervención para esta sesión. Sin release ni cambios en los repositorios de referencia.
- El arranque nativo ahora llama al núcleo de F2 por IPC. Usa los ajustes del directorio propio, consulta el catálogo de producción, conserva la última copia válida y muestra el resultado de la consulta. El modo explícito `--preview-startup-error` mantiene el caso de reproducibilidad de F1. Playwright verificó los tres estados de la vista y la llamada de cierre con IPC simulado. Queda por ejecutar el arranque normal del binario actualizado con WebKitGTK. Tampoco se han verificado instalaciones ni reparación.

## QA local en Windows — 21 de diciembre de 2026

- Base `48afca780f3f65a2351d4acd0061c3f8c2041462`, rama `codex/f0-caracterizacion`, árbol inicial limpio. Windows 11 x64, Node 24.22.1 y WebView2 159.0.4402.72. Instalados Rust/Cargo 1.100.1, MSVC 14.44 y Windows SDK 10.0.26100.
- `npm ci` terminó, pero omitió el binding nativo de Vite+ para Windows. La instalación explícita de `@voidzero-dev/vite-plus-win32-x64-msvc@1.11.1` sin guardar ni modificar el lockfile permitió completar `npm run build`. `npm run check` pasó en copia temporal con finales LF; el árbol de Windows con CRLF reportó diferencias de formato.
- `cargo build --manifest-path src-tauri/Cargo.toml --locked --features tauri/custom-protocol` se detuvo antes de generar el ejecutable. App Control bloqueó la ejecución de los binarios de compilación `build_script_build.exe` de dependencias (error 4551, eventos 3077 de Code Integrity). No se modificó la política del equipo.
- Pendiente en un entorno Windows autorizado para desarrollo: compilar con un identificador Tauri de QA aislado, abrir con red y comprobar que se escribe `catalog/distribution.json`. Reiniciar con salida de red bloqueada solo para el proceso, verificar «Launcher listo» y comprobar que el archivo no cambia. Control negativo: reiniciar sin red y sin ese archivo en el perfil de QA y comprobar el error de distribución. No se ejecutó ninguno de los tres arranques.

## Continuación del QA local en Windows — 21 de diciembre de 2026

- Base `10a56bfcd51c592b928ab7575e8f461ea26010a1` en `codex/f0-caracterizacion`. Tras el cambio manual de Smart App Control por el usuario, pasó la compilación de depuración x64 con frontend empotrado (`cargo build --locked --features tauri/custom-protocol`) y pasaron 12/12 pruebas Rust con el mismo lockfile.
- Prueba del arranque normal en WebView2 con identificador Tauri de QA y perfiles WebView separados por arranque, sin usar el perfil habitual ni instalar el launcher. Con red y catálogo inicialmente ausente, la interfaz mostró «Launcher listo» y guardó `catalog/distribution.json` versión 1.0.116 (80 469 bytes).
- Al reiniciar el ejecutable con caché, un proxy de bucle local configurado solo para el proceso rechazó la conexión al endpoint real del catálogo. La interfaz volvió a mostrar «Launcher listo» y la caché conservó su contenido y fecha de modificación. Con el archivo movido temporalmente fuera de su ruta esperada y el mismo bloqueo, apareció el error de distribución previsto. Se restauró el archivo; los tres procesos cerraron por IPC con código 0. No se desconectó la PC.
- Evidencia local: capturas WebView2 de 1225×690 píxeles y registro de los tres estados. No se probó instalación, reparación ni ejecución de Minecraft. Siguiente: comprobar archivos reales por instancia y reproducir la ruta normal en WebKitGTK.

## Cuenta, rutas reales e inicio de F3 en Windows

- Base `c5f6279448740db230a77683c1f812affcfa8332` en `codex/f0-caracterizacion`. Login positivo Microsoft y lanzamiento real de NeoForge 1.21.1 confirmados en el original v1.1.12 aislado. Los resultados redactados y los casos sin cubrir se registraron en [F0_EVIDENCE.md](F0_EVIDENCE.md). No se completó una prueba de reparación; se restauró el único archivo apartado.
- F2: comparación de sólo lectura del catálogo 1.0.116 con una instalación original Windows. Rust encontró 151/151 archivos comunes y 19/19 archivos por instancia en las rutas esperadas. Coincidieron 169/170 tamaños. La única diferencia fue un `File` sin MD5, que el original conserva mientras exista. No equivale a una comprobación integral de archivos ni certifica las rutas en todos los sistemas.
- F3: inspección local de sólo lectura para distinguir archivos ausentes, archivos con checksum coincidente, archivos corruptos y archivos que existen sin checksum. `md-5` 0.11.0 (MIT OR Apache-2.0, fijado en lockfile) se usa sólo por compatibilidad con Nebula, para detectar corrupción, no para autenticar el origen. Windows: 14/14 pruebas Rust y Clippy sin avisos. El transporte HTTP y la reparación integral aún no estaban implementados en ese bloque.

## F3 · Instalación local validada de artefactos

- Sobre `a12ac08`, el núcleo recibe un flujo de bytes y lo escribe en un temporal del directorio de destino. Comprueba la longitud exacta y el checksum de Nebula cuando existe; sólo entonces publica el archivo. Un flujo truncado, excedido, interrumpido o con checksum incorrecto conserva el archivo anterior. Para artefactos sin checksum, también se preserva un archivo que aparezca mientras se prepara el temporal.
- Windows: 17/17 pruebas Rust y Clippy sin avisos. Casos nuevos: instalación ausente, reemplazo verificado, tamaño corto y excesivo, contenido incorrecto, interrupción de lectura y publicación sin sobrescribir un archivo local. Sin automatización de ventanas ni cambios a la sesión de QA. Pendiente conectar el transporte HTTP, el plan completo de reparación y la UI.

## F3 · Descarga real y reparación de un artefacto

- Reqwest en worker síncrono: sólo HTTPS al bucket de producción de Nebula, sin redirecciones y con límites de conexión/transferencia. El flujo se valida en un temporal, no reemplaza archivos sanos y no publica respuestas inválidas.
- Windows: 19/19 pruebas y Clippy sin avisos. HTTP local cubre descarga, corrupción, respuesta truncada, 302 y 404. El catálogo 1.0.116 de producción se verificó con un File real de 87 bytes en directorio aislado: instalación desde cero, omisión cuando válido y reparación tras corrupción inducida. No se tocó ninguna instalación existente.

## F3 · Lote Nebula limpio y reparación

- Plan previo de destinos/URLs del servidor y módulos anidados, con rechazo de destinos duplicados y enlaces o puntos de reanálisis existentes dentro del directorio de juego. Transferencia atómica por artefacto, no por lote. Se recorren también los mods opcionales que permanecen en el almacén común.
- QA Windows, catálogo real 1.0.116 (804 492 348 bytes declarados) en un árbol nuevo: 170/170 archivos instalados en 50,8 s; tras dañar un archivo de la instancia de QA, 1 reparado y 169 intactos en 8,9 s. Una tercera pasada omitió los 170. Tiempos de una muestra local, no benchmark. No se escribió en la instalación original.
- Pruebas Rust del lote y transporte: 20/20 y Clippy sin avisos. Este lote sólo instala artefactos Nebula; no incluye todavía assets/bibliotecas base de Mojang, extracción ni Java automático.

## F3 · Selección de Java instalado

- El núcleo lee metadata local `release` sin ejecutar los candidatos, valida SO/arquitectura, aplica opciones Nebula de plataforma y compara rangos por versión mayor. Se prefiere la mayor sugerida si está presente. Formatos no admitidos se rechazan en vez de usar un runtime incorrecto; el caso de versión base sin opciones de Nebula usa la mayor del manifiesto Mojang.
- Windows: 22/22 pruebas y Clippy sin avisos. Validación local de JDK instalados: catálogo 1.0.116 seleccionó Java 21.0.12.1, rechazó Java 25.0.5 por el rango `>=21 <22` y el ejecutable seleccionado respondió a `-version`. Pendientes descarga de runtime y UI/selección persistida.

## F3 · Base de Mojang y extracción ZIP aislada

- Lectura del índice oficial de Mojang y verificación SHA-1 de los manifiestos antes de parsear. Pruebas reales de metadata: 1.21.1 / Java 21 (97 bibliotecas, 3913 referencias de assets) y 26.4.1 / Java 25 (115 bibliotecas, 5404 referencias). 26.4.1 sigue fuera del catálogo Nebula de producción observado.
- Plan de instalación de cliente, reglas de bibliotecas del SO y assets por hash deduplicado, con descargas validadas y escritura atómica. No se admiten aún clasificadores y layouts de assets heredados ni patrones de versión del SO; el plan falla explícitamente en esos casos. Instalación base real 1.21.1 terminada; ver resultados más abajo.
- Extracción ZIP/Deflate en un temporal privado con rechazo de enlaces, rutas no portables, duplicados y límites de tamaño/cantidad. `zip` 9.10.0 (MIT), sin compresores/funciones no usados. SHA-1 0.11.0 únicamente por el checksum publicado por Mojang (MIT OR Apache-2.0). Windows: 26/26 pruebas Rust y Clippy en verde.
- CI Linux del bloque previo detectó `ENOTDIR` al inspeccionar un descendiente antes de su padre. La validación ahora recorre desde la raíz elegida hacia el destino y rechaza un padre inválido antes de consultar hijos; se añadió una prueba Unix. Pendiente confirmar corrida Linux posterior.

## F3 · Java gestionado para Windows

- Descarga de Temurin por la API oficial para Windows x64/ARM, limitada a repositorio del major y una redirección oficial de GitHub. Verifica tamaño y SHA-256 antes de extraer, revisa el Java resultante y lo instala sólo en directorio propio. Si ya hay uno válido, lo reutiliza sin solicitar red; si el destino es inválido, no lo reemplaza.
- Windows x64: Java 21 se descargó y aprovisionó desde cero en directorio de QA, respondió a `java -version` y la segunda llamada lo reutilizó. No se modificaron PATH, JAVA_HOME ni runtimes del usuario. 27/27 pruebas Rust y Clippy en verde. En Windows ARM, Linux y macOS la provisión aún no se verificó.

## F3 · Preparación completa sin iniciar el juego en Windows

- Minecraft 1.21.1 completó la instalación base en el perfil nuevo de QA sobre el lote Nebula: 3950 archivos descargados y 11 ya válidos. La verificación posterior omitió los 3961. Cabe esperar que la primera ejecución sea más lenta por las peticiones de assets; 476,6 s en una sola medición local secuencial.
- El núcleo coordina manifiesto Mojang, Java compatible, base y Nebula sin iniciar el juego ni leer información de cuentas. Prueba real sobre esa instalación: Java 21 administrado, 3961 archivos Mojang intactos y 170 Nebula intactos. Un Java explícito incompatible devuelve error en vez de instalar otro sin avisar.
- CI Linux del commit `1159ccc` confirmó el arreglo de validación de rutas y completó el smoke de ventana existente. Pendiente repetir la preparación real en macOS, ARM y Linux.

## F4 · Primer plan NeoForge validado sin ejecutar el juego

- Plan de classpath y module path para NeoForge hospedado, sensible a los nativos del host. Verifica la identidad de ambos manifiestos, conserva el orden de precedencia, rechaza rutas de módulos fuera de librerías y excluye el JAR vanilla y los módulos marcados `classpath: false`.
- Con los manifiestos reales de Minecraft 1.21.1 y NeoForge 21.1.248 en Windows: 82 entradas de classpath, 8 en module path, 5 exclusiones y ningún duplicado entre ambos ni JAR vanilla. Coinciden los conteos de la referencia autenticada, no se ha probado la equivalencia completa de argumentos ni el arranque. El ID interno se publica como `neoforge-21.1.248`, aunque Nebula guarda el manifiesto por `21.1.248`.
- 30/30 pruebas Rust en Windows y Clippy sin avisos en el bloque de preparación/plan.

## F4 · Bootstrap de NeoForge comprobado con Java

- La preparación incluye ahora la configuración de logging de Mojang verificada por checksum. El plan expande variables JVM conocidas, conserva argumentos con espacios y aplica condiciones de plataforma; no consume credenciales ni construye argumentos de sesión en esta prueba.
- Windows, Java 21 administrado, catálogo real NeoForge 21.1.248 sobre Minecraft 1.21.1: `java --dry-run` cargó BootstrapLauncher y devolvió 0, con 27 argumentos (incluido el propio modo de prueba), 82 entradas en classpath y 8 en module path. No ejecutó el punto de entrada, no abrió el juego ni se conectó a un servidor. 31/31 pruebas Rust y Clippy sin avisos.

## F4 · Argumentos completos de prueba y selección de mods

- Selector único para librerías y mods: requeridos no se desactivan, opcionales respetan la preferencia y las dependencias de un módulo deshabilitado quedan fuera. Se escribe una lista propia de coordenadas Maven sin tocar mods del usuario. Los parámetros de juego aplican reglas del manifiesto, resolución, fullscreen, datos de cuenta entregados por el backend y autoconexión sólo si ambos ajustes la habilitan.
- Verificación con perfil sintético, sin cuenta real: NeoForge 21.1.248 reconstruyó 98 mods, 27 argumentos JVM y 40 de juego; `java --dry-run` con archivo temporal de argumentos devolvió 0 y el archivo se eliminó. No se emitió el token sintético por stdout ni por la línea de comandos. 34/34 pruebas Rust en Windows y Clippy sin avisos. No se ejecutó el punto de entrada ni se certificó el launcher autenticado.

## F5 · Inicio de sesión Microsoft con cliente propio

- Flujo nativo en navegador externo: código de autorización, PKCE S256, estado aleatorio, callback de loopback con puerto efímero, cancelación y tiempos/tamaños acotados. El callback rechaza origen, ruta, estado o parámetros duplicados inesperados. No se usa un secreto de una aplicación de escritorio ni se registran códigos o tokens.
- 37/37 pruebas Rust en Windows y Clippy sin avisos. Canje probado con un proveedor simulado: sólo envía el código y verificador al endpoint Microsoft previsto. Pendiente autorización real con un Client ID público propio registrado/acreditado para Minecraft Services; se puede reutilizar el registro público propio de MCSquad, pero no la sesión ni los tokens del launcher anterior.
- El smoke Linux de arranque normal vía IPC y recuperación desde caché pasó en `6acdad8` y `57d6681`. La consulta en vivo sigue verificada en Windows; en Linux se forzó un fallo de red sólo para el proceso y se comparó el fixture sin modificaciones.

## F5 · Intercambio Xbox/XSTS y custodia del refresh

- Encadenados Xbox User Token, XSTS, canje para Minecraft y consulta de perfil Java. Solicitudes a destinos oficiales fijos, sin redirecciones, con errores por etapa sin cuerpo ni credenciales. La ausencia de perfil y los rechazos se mantienen explícitos; no se declara comprobada la titularidad por separado.
- Renovación Microsoft y almacén nativo de refresh tokens por Client ID y UUID. Windows Credential Manager, Keychain y Secret Service seleccionados por destino (`keyring` 3.6.3, MIT OR Apache-2.0). No hay persistencia en archivos de ajustes ni modo alternativo en texto plano.
- Windows: 41/41 pruebas y Clippy. Simulaciones verifican orden de las cuatro solicitudes, rechazo sin solicitudes posteriores, rotación y borrado en un almacén de prueba que no accede al vault del usuario. Queda probar con el Client ID propio y credenciales reales, y conectar el ciclo de cuenta a la interfaz.

## F5 · Registro de cuentas y renovación

- Registro local por Client ID: sólo nombres/UUID y selección, nunca secretos. Inicio de sesión persiste el refresh en el almacén del SO; renovación confirma el UUID antes de guardar una rotación; cierre local borra la credencial correspondiente. Si falla la escritura del perfil, se intenta restaurar la credencial anterior en vez de dejar un cambio parcial.
- 43/43 pruebas Windows y Clippy sin avisos; las pruebas usan un vault simulado y verifican que un registro corrupto no se modifica ni guarda credenciales. Sigue pendiente el login real con app propia.

## F5 · Registro Microsoft existente de MCSquad

- Se contrastó el Client ID público de MCSquad con la referencia v1.1.12 fijada (`bb83228`). Una consulta anónima con `prompt=none` y PKCE S256 obtuvo `login_required` en el `https://login.microsoftonline.com/common/oauth2/nativeclient` existente, pero Microsoft rechazó los callbacks HTTP locales probados con `0x80049D57` y el mensaje de URI no registrada. Esto confirma aceptación del redirect anterior durante autorización sin sesión, no un canje autenticado.
- El launcher nuevo usa el mismo registro público. El navegador externo devuelve el código a `http://localhost:<puerto>/oauth/microsoft/callback`; el servidor escucha sólo en IPv4 de loopback. El propietario debe agregar `http://localhost/oauth/microsoft/callback` al registro de cliente de escritorio existente sin retirar la redirección original. Microsoft ignora el puerto para redirecciones de localhost. [Documentación de redirecciones locales](https://learn.microsoft.com/es-es/entra/identity-platform/reply-url).
- Los comandos nativos permiten iniciar/cancelar el intento, listar perfiles, seleccionar y olvidar una cuenta. Sólo se abre la URL generada por el backend en el navegador del sistema; no se añadió permiso al renderer para abrir URLs arbitrarias. No se automatizó ningún login ni se reutilizaron credenciales de la referencia. Quedan pendientes el control visual y el canje real tras registrar el callback.

## F5 — Controles de cuenta en el arranque

- Sobre `77369dd`, la pantalla de arranque muestra los controles de cuenta sólo cuando el catálogo está listo. Permite iniciar y cancelar el ingreso, consultar y cambiar la cuenta activa y cerrar su sesión local. Los controles se bloquean durante cambios y se vuelven a sincronizar con el registro nativo. La ventana no recibe ni almacena tokens. Interfaz provisional, sin incorporar recursos heredados.
- QA incremental Windows: build web y 44 pruebas Rust aprobadas. `tests/accounts.html` pasó en Edge headless a 1920×1080, escala 1, con IPC simulado: lista vacía, cancelación, ingreso, reversión visual al fallar una selección y cierre local. Para reproducirla, servir la raíz del repositorio por HTTP local y abrir `/tests/accounts.html`; debe mostrar `PASS: account controls`.
- Pendiente: probar ingreso y renovación reales en un perfil aislado y trasladar estos controles a las pantallas originales cuando se verifiquen sus recursos. Sin credenciales reales ni release en este bloque. Esfuerzo y tokens sin medición fiable.

## F5 — Redirección de Microsoft verificada

- Tras configurar `http://localhost/oauth/microsoft/callback` en el registro existente, una consulta anónima a `/consumers/oauth2/v2.0/authorize` con `prompt=none`, PKCE y un puerto de loopback devolvió un HTTP 302 al callback esperado, con `login_required` y el estado correcto. Confirma que Microsoft acepta la URI; no se solicitó ni canjeó un código de autorización.
- Windows: se compiló `829fac8` con frontend empotrado y un identificador Tauri exclusivo de QA. Se abrió la ventana y se comprobó la creación del perfil WebView y la caché del catálogo bajo ese identificador. Pendiente el ingreso interactivo con una cuenta de prueba y la renovación real; el almacén de credenciales sigue asociado al Client ID y a la cuenta.

## F5 — Ingreso real confirmado en Windows

- En el perfil aislado de QA de `829fac8`, el usuario completó el ingreso en el navegador. El launcher mostró una cuenta activa y la lectura local confirmó un único perfil activo persistido y únicamente los campos de metadatos esperados. No se registraron datos de la cuenta ni se inspeccionó el almacén de credenciales.
- Esto confirma el ingreso interactivo y la obtención del perfil de Minecraft Java. El perfil de QA se volvió a abrir con la red bloqueada para el proceso: la ventana quedó lista y mostró los controles de cuenta y cierre local. Esto verifica la restauración de la selección, no la renovación real ni el lanzamiento del juego.

## F4 — Argumentos JVM para ejecución

- `NeoForgePaths::launch_args` construye las opciones de JVM y la clase principal sin `--dry-run` y sin credenciales. `dry_run_args` antepone sólo el indicador de prueba a ese mismo plan, manteniendo el orden y las rutas con espacios.
- Windows: 45 pruebas Rust aprobadas, incluida la comparación exacta del plan normal con el plan de prueba. `cargo fmt --check` y Clippy sin avisos. Queda integrar la preparación y ejecución nativa antes del lanzamiento real.

## F5 — Renovación real de la cuenta activa

- Sobre `e110b30`, una prueba puntual autorizada ejecutó `AccountStore::renew_selected` con el perfil aislado de QA en Windows. Completó la renovación con Microsoft y el intercambio Xbox/XSTS/Minecraft. Se comprobó que la sesión devuelta corresponde al perfil activo anterior y que la selección y el número de perfiles se conservaron en disco.
- La prueba no pidió otro inicio de sesión ni emitió credenciales o datos de la cuenta. El lanzador temporal de QA no se incluye en el producto. Sigue pendiente arrancar Minecraft desde el launcher nuevo.

## F4 — Preparación y plan NeoForge integrados en Rust

- `prepare_neoforge_game` repara Mojang y Nebula y construye el classpath, module path, lista de mods y opciones JVM con la misma metadata validada. No vuelve a consultar Mojang para construir el plan, no usa una cuenta y no ejecuta Java. El directorio temporal para nativos vive mientras vive el plan; los JAR nativos modernos permanecen en el classpath.
- QA Windows con manifiesto y archivos sintéticos en un árbol temporal: plan sin `--dry-run`, module path esperado, directorio nativo disponible mientras existe el plan y eliminado al liberarlo. Suite Rust: 46 pruebas aprobadas; Clippy sin avisos. Pendiente conectar el plan a la sesión de Minecraft y al proceso Java, y verificar el arranque real.

## F4 — Ejecución Java supervisada en el núcleo

- El plan NeoForge puede esperar la salida del proceso Java. Reutiliza la serialización del modo de prueba: al proceso se le pasa sólo la ruta `@archivo`; la entrada, la salida y los errores estándar se descartan y se retiran las tres variables de opciones JVM. El archivo se elimina al salir normalmente el hijo o si falla el arranque.
- Windows: 48 pruebas Rust, formato y Clippy aprobados. Una comprobación independiente verificó la limpieza con salida normal, salida no cero y fallo de arranque, y comparó `--dry-run` con la base usando Java 21 y una clase sintética. No se activó un comando de juego ni se ejecutó Minecraft. Antes de usar una sesión se debe garantizar un directorio privado y resolver el cierre del launcher durante el juego; la limpieza tras una terminación abrupta no está garantizada.

## F4 — Minecraft abierto desde Jugar en Windows

- `Jugar` reserva la ejecución y las operaciones de cuenta, prepara NeoForge con el catálogo del backend y renueva la sesión activa sin enviarla a la interfaz. El launcher impide el cierre normal mientras supervisa Java. La versión actual ejecuta en modo supervisado incluso si los ajustes indican modo desacoplado; éste queda pendiente.
- En Windows, el primer intento de QA se detuvo porque la sesión renovada no incluía XUID. La corrección conserva `--xuid` con un valor vacío si Xbox no lo entrega, sin inventar un identificador. Con la misma cuenta de QA y autoconexión desactivada, **Jugar** abrió la ventana de Minecraft NeoForge 1.21.1. Después del cierre normal, la interfaz informó la salida sin error y el directorio temporal de argumentos desapareció.
- Pasaron 48 pruebas Rust, Clippy, build y check web, y la prueba de interfaz con IPC simulado en Edge. El perfil Windows de QA tenía permisos limitados al usuario, al sistema y a administradores. Quedan pendientes el cierre forzado, el modo desacoplado, comprobar permisos en otras instalaciones, la cancelación durante la preparación y el lanzamiento en otros sistemas. No se probó ingreso a un servidor de juego ni se publicó un release.

## F4 — Ejecución desacoplada en Windows

- `launch_detached` selecciona un proceso auxiliar sin ventana. El auxiliar renueva la cuenta dentro de su proceso, mantiene los temporales de Java y avisa al launcher cuando Java ya arrancó. El proceso principal entonces puede cerrarse sin detener el juego. En modo supervisado espera la salida como antes. Un bloqueo de archivo por perfil de launcher impide otra ejecución mientras el auxiliar siga activo.
- QA sintético: Java 21 recibió el valor de prueba a través de un archivo de argumentos. El proceso principal terminó antes que Java y el auxiliar retiró el directorio de sesión al finalizar Java. QA real en el perfil Windows aislado: cierre normal del launcher, ventana NeoForge 1.21.1 aún activa, cierre normal del juego y directorios de sesión `1 → 0`. Autoconexión desactivada.
- 49 pruebas Rust, Clippy y compilación web aprobados. Pendientes: cierre forzado del propio auxiliar, recuperación tras caída del sistema, cobertura de permisos en otras instalaciones y ejecución desacoplada en Linux/macOS. No se publicó un release.

## F4 — Recuperación de archivos de argumentos huérfanos

- Al iniciar y antes de jugar se revisan los directorios de sesión reconocidos bajo el perfil del launcher, con exclusión mutua respecto a la preparación. Java hereda un archivo de bloqueo vacío: si el supervisor cae, la recuperación conserva los argumentos mientras Java sostiene ese archivo. No se eliminan enlaces, archivos ajenos ni los directorios temporales con el formato anterior.
- QA Windows con Java 21 y un token sintético: se forzó la caída del supervisor, se comprobó que una ejecución de recuperación no borraba los argumentos con Java activo y se recuperó el directorio al salir Java. Se verificó por separado que un directorio con archivos no reconocidos se conserva. No se usó la cuenta real. Pendiente: validar el comportamiento tras una caída completa del sistema.
- [CI de `74668e5`](https://github.com/wally720/mcsquad-launcher2/actions/runs/50859031504/attempts/2): 2/2 pruebas con Temurin 21 en Ubuntu 24.04 y 2/2 en macOS 15 ARM64. Ambos registros confirman conservación con Java activo y limpieza tras su salida. El primer intento de macOS no resolvió `index.crates.io`; el reintento del mismo commit pasó sin cambios. No se usaron cuentas reales ni se ejecutó Minecraft en estos sistemas.
- Para verificar **Jugar** en Linux y macOS se prepararon binarios de QA con identificador separado y una [prueba de escritorio](F4_NATIVE_QA.md). El inicio de sesión y el cierre del juego en ambos sistemas requieren ejecución interactiva; la compilación no acredita ese resultado.
- En Linux y macOS, el launcher detecta Java instalado en los directorios habituales (`/usr/lib/jvm`, `/usr/lib64/jvm` y `Library/Java/JavaVirtualMachines` del usuario y del sistema) aunque la sesión gráfica no defina `JAVA_HOME` ni incluya Java en `PATH`. Conserva la verificación de versión y arquitectura. Si no encuentra uno compatible, muestra un error específico; no se añadió instalación automática para esos sistemas.

## F6 — Instaladores internos de QA para Linux y macOS

- La rama de trabajo genera un `.deb` x64 y un `.dmg` ARM64 con nombre, ejecutable e identificador separados del producto. CI comprueba contenido y arquitectura del `.deb`, y montaje, identificador, ejecutable y firma ad hoc del `.dmg`. Los paquetes se conservan como artefactos de QA, no como GitHub Releases. La instalación interactiva y **Jugar** se mantienen pendientes.
- [CI de `b1c57bd`](https://github.com/wally720/mcsquad-launcher2/actions/runs/50862365732): Ubuntu 24.04 y macOS 15 aprobaron todas las comprobaciones. Los dos instaladores validados están disponibles como `native-play-linux-deb-X64` y `native-play-macos-dmg-ARM64` en esa corrida privada.

## F6 — Instalador interno de QA para Windows x64

- La rama genera un instalador NSIS por usuario, con la misma identidad de QA aislada de los otros sistemas. CI comprueba la instalación silenciosa en un directorio nuevo, la presencia del desinstalador y la apertura y cierre normales del launcher instalado. El perfil aislado se inicia con un catálogo saneado y sin acceso al endpoint de distribución. No se usa una cuenta real ni se inicia Minecraft.
- El instalador es de depuración y no está firmado para distribución. No se publica un release; la actualización firmada, la vuelta a la versión anterior y la validación integral siguen pendientes.
- [CI de `97a339c`](https://github.com/wally720/mcsquad-launcher2/actions/runs/50864052651): Windows Server 2025 x64 aprobó instalación limpia por usuario, apertura con caché aislada intacta y cierre normal. El instalador verificado está disponible como `native-play-windows-nsis-X64`. Linux y macOS también pasaron en esa corrida.

## UI-05 — Inventario de recursos de la pantalla principal

- [Inventario UI-05](UI05_ASSET_INVENTORY.md) contrastado con el Git de referencia `bb83228`: existen las seis referencias gráficas locales únicas de la plantilla y 37 fondos JPG. Los avisos disponibles no acreditan el permiso de redistribución del sello, los SVG, las fuentes, los fondos ni el audio. No se incorporaron recursos ni se cambió la ejecución nativa.
- Siguiente: reconstruir la composición con código propio y recursos autorizados sin sustituir `launch_game`. Mantener la paridad visual abierta hasta resolver los recursos retenidos y verificar el corte en Windows.

## UI-05 — Primer corte autenticado de Squad Arcade

- Cabecera, tarjeta de partida, panel de cuenta y selector modal de las cuatro paletas, con HTML y CSS propios. El selector nativo conserva el foco al cerrar. El mismo botón invoca `launch_game` sin argumentos; no hubo cambios en Rust. No se incorporaron recursos retenidos ni dependencias.
- Windows: compilación web y binario QA con frontend empotrado aprobados. La prueba de cuentas en Edge pasó con IPC simulado. En WebView2 real, Espacio abrió Tema, Escape devolvió el foco, Tab llegó a Jugar y Espacio inició la preparación desde la pantalla autenticada.
- QA local de `61539eb`: se observó la ventana de Minecraft tras activar Jugar desde Arcade y el log del perfil aislado confirmó NeoForge sobre 1.21.1. Al solicitar el cierre, el log registró `Stopping!`, no quedó un proceso Java y los directorios temporales de sesión pasaron de 1 a 0. El script no pudo confirmar el código de salida; no se afirma que haya sido 0. Autoconexión desactivada.
- Sigue abierta la paridad visual: el tema no persiste, y faltan los recursos autorizados, datos de servidor, avatar, animaciones y destinos de navegación restantes. No se publicó un release.

## UI-05 — Tarjeta de partida conectada a Nebula

- La tarjeta recibe por IPC solo nombre, descripción y versiones de Minecraft y del pack. La tarjeta y el flujo nativo resuelven la selección con la misma regla: usar el servidor principal si no hay selección guardada; si el ID guardado ya no existe, mostrar que no está disponible y desactivar Jugar sin elegir otro servidor. `launch_game` conserva su cuerpo y su contrato.
- Windows/WebView2: el nombre y la descripción de la tarjeta coincidieron con el catálogo remoto de Nebula, así como Minecraft 1.21.1 y pack 5.1. Un segundo arranque con un ID ausente mostró el aviso, ocultó las versiones y bloqueó Jugar sin bloquear cuentas. Ambos procesos cerraron con código 0. Se usó un perfil aislado con metadatos sintéticos; no hubo OAuth ni arranque del juego en este bloque.
- Pasaron 52 pruebas Rust (una de recuperación que requiere Java quedó omitida), build web, formato/lint incremental y la prueba Edge con IPC simulado. El estado en línea, la cantidad de jugadores y el cambio de servidor desde la interfaz continúan pendientes.

## UI-05 — Comparación visual controlada en Windows

- [Evidencia visual](UI05_VISUAL_COMPARISON.md): comparación de `bb83228` con `1d0f033` en el mismo Edge de Windows a 980 × 552, escala 1, Overworld y con datos sintéticos. Se aislaron los renderers y se verificó movimiento normal y reducido. No se incluyó el selector de servidor de trabajo local ni se subieron imágenes del original.
- Prioridad: recuperar la composición a ancho completo, la proporción de partida/cuenta y la franja inferior de Jugar. La paridad visual sigue abierta; falta repetir la comparación con clientes nativos.

## UI-05 — Franja de Jugar y composición de Arcade

- En 980 × 552, la tarjeta de partida pasó de 384 a 739 px de ancho y la cuenta quedó en 185 px. Jugar es una franja inferior de 936 × 84 px, del mismo tamaño que en v1.1.12. El escenario medido ya no desborda la ventana. [Medidas y evidencia](UI05_VISUAL_COMPARISON.md#segunda-medición-composición).
- El cambio no modifica `launch_game` ni los controladores JavaScript. Pasó la regresión de cuentas y Jugar con IPC simulado. El selector local quedó fuera de este bloque. Pendientes la altura equivalente, la tipografía, las animaciones y la comparación nativa.

## UI-05 — Altura de tarjetas y jerarquía tipográfica

- Sobre `ff1af33`, el bloque modifica únicamente el CSS de producto. [Medición desde el índice en Edge para Windows](UI05_VISUAL_COMPARISON.md#tercera-medición-altura-y-tipografía): a 980 × 552, ambas tarjetas miden 309 px de alto y Jugar coincide con el original en tamaño (936 × 84 px) y posición `(22, 420)`. Título de 24 px en mayúsculas y Jugar de 22 px. Sin desbordamiento con movimiento normal ni reducido.
- Pasaron la comprobación de formato del CSS y `git diff --cached --check`. `launch_game` y el selector local quedaron intactos. Siguiente: entrada con movimiento reducido y comparación nativa; la fuente y el arte originales siguen fuera.

## UI-05 — Entrada de Arcade con movimiento reducido

- Sobre `7b60153`, CSS añade una entrada escalonada de cabecera, tarjetas, Jugar y pie. Sólo se activa con `prefers-reduced-motion: no-preference`; Jugar aumenta su opacidad sin trasladarse ni cambiar de tamaño.
- [Medición desde el índice en Edge para Windows](UI05_VISUAL_COMPARISON.md#cuarta-medición-entrada-de-arcade): cinco animaciones activas con movimiento normal y cero con reducción. En 44 muestras por escenario, Jugar siguió en `(22, 420)` con 936 × 84 px. Pasaron formato y `git diff --cached --check`. No cambiaron el selector local ni `launch_game`. Siguiente: comparación nativa; no se verificó la intro completa.

## UI-05 — Comparación de ventanas nativas en Windows

- [Medición nativa](UI05_VISUAL_COMPARISON.md#quinta-medición-ventanas-nativas-de-windows) de Electron v1.1.12 (`bb83228`) y Tauri (`39d2761`): cuatro escenarios a 980 × 552 CSS px, escala 1,25 y perfiles sintéticos. Jugar no se movió en ninguna muestra visible; el rectángulo de Tauri difiere del original como máximo 0,4 px CSS. El original conserva un fundido de pantalla con reducción de movimiento; Tauri no.
- La comparación no abarca el prólogo completo, juego ni paquetes candidatos. No se modificaron el producto, el selector local ni `launch_game`. Siguiente: verificar el selector de servidor en un bloque separado.

## UI-05 — Criterios visuales antes de implementar

- La revisión lado a lado de las capturas de `3309c5c` confirmó que la geometría no resuelve la jerarquía: la marquesina, el cartucho y Jugar siguen pendientes. Los [criterios por zona](UI05_VISUAL_COMPARISON.md#criterios-visuales-para-la-marquesina-el-cartucho-y-jugar) describen qué debe verse, cómo repetir la comparación y qué no acredita el corte.
- Se verificaron las dimensiones y muestras de color de los PNG existentes, sin repetir la prueba nativa. No hubo cambios de producto. Siguiente corte visual: reconstruir las tres zonas con recursos propios o autorizados; selector y lanzamiento quedan separados.
