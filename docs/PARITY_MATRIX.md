# Matriz de paridad

**Revisión base `86a18a7` · CFG-03 y UPD-02 actualizados en `c0947a5` · [Port original demostrado](UI05_PORT_QA.md) y [lanzamiento integrado verificado en QA Windows](UI05_IPC_QA.md). No es un candidato certificado.** La entrada normal (`src/main.js`) llama a `startLauncher()` sin Arcade; el port conectado vive en `tests/arcade-port/ipc.js`. No se cuentan borradores locales ni la [reconstrucción anterior](UI05_ARCADE_A.md).

Para decidir el siguiente trabajo, consultar [las 31 filas revisadas](#evidencia-de-la-migración-y-brechas), no los pendientes históricos de F0. En [el plan](MIGRATION_PLAN.md) las casillas indican cierre de fase, no ausencia de implementación.

| ID | Funcionalidad | Criterio |
|---|---|---|
| UI-01 | Squad Arcade, bienvenida, landing, overlays, login, ajustes | Capturas reales, navegación, animaciones e idiomas equivalentes |
| AUTH-01 | Microsoft/Xbox/Minecraft, cuentas y renovación | Flujos válidos, expiración, errores, logout y almacenamiento seguro |
| DIST-01 | Firebase/Nebula, caché, módulos y servidores | Contratos reales, offline y errores equivalentes |
| DL-01 | Assets, librerías, mods, reparación | Hashes, rutas, reintentos y recuperación |
| JAVA-01 | Detección, descarga, selección y validación Java | Runtimes compatibles por plataforma |
| RUN-01 | Vanilla/NeoForge y variantes soportadas | Argumentos, classpath:false, módulos y lanzamiento real |
| MOD-01 | Mods locales y opcionales | Selección, persistencia y archivos correctos |
| CFG-01 | Ajustes y rutas | Persistencia propia, respaldo y rollback |
| SVC-01 | Estado servidores, Discord, skins | Comportamiento y errores equivalentes |
| UPD-01 | Actualizaciones e instaladores | Firma y actualización segura entre versiones Rust; primera instalación manual |
| OS-01 | Windows, macOS Intel/ARM, Linux | Build, instalación y ejecución reales |

No cerrar una fila sin evidencia reproducible. Ampliar inventario desde código y ejecución original en F0.

La migración de instalaciones Electron y los parches diferenciales quedan fuera de alcance. Verificar instalación manual inicial y actualización completa firmada entre versiones Rust.

## Evidencia de la migración y brechas

Revisión del código versionado, historial y pruebas documentadas frente a `bb83228` (v1.1.12). No se repitieron las ejecuciones. Los SHA identifican cortes de evidencia, no necesariamente el último cambio de cada archivo. **Código** indica una diferencia concreta; **QA**, una verificación pendiente, no código por rehacer. **Aceptado** se limita al alcance confirmado por el usuario. Los casos sin evidencia no se dan por fallidos ni por aprobados.

| ID | Estado verificado | Qué falta para cerrar |
|---|---|---|
| UI-01 | [P4 Windows](UI05_P4_VISUAL.md): Acceso, Inicio, Cuenta, Ajustes, Mods y diálogos integrados en QA. | **Código:** completar la fidelidad visual antes de sustituir la entrada normal según ADR-007. **QA:** escalas, animación y accesibilidad. |
| UI-02 | Marco de 22 px, arrastre probado en Windows (`ab65838`). `5bd9b6d` alinea título y controles, recupera la atenuación y verifica minimizar, maximizar, restaurar y cerrar. | **Código:** diferencias de fuente e iconos. **QA:** otros escritorios. |
| UI-03 | `intro.js`: inicio, omisión, Continuar, movimiento reducido y audio con control de foco (`ddafde8`). `5bd9b6d` recupera la marca en dos líneas; WebView2 comprobó tamaño estándar y compacto, foco y guardado de la preferencia. | **QA:** reproducción audible y comparación de animación completa. **Visual:** fuente original y detalles de la escena. |
| UI-04 | [Acceso](UI05_P4_VISUAL.md#acceso--segunda-comparación) y espera con OAuth simulado. En `bb83228`, `uibinder.js:89–105` usa `VIEWS.welcome` para la intro. | **QA:** primera apertura y retorno del navegador en el port. No asumir que hay una segunda bienvenida independiente. |
| UI-05 | [Inicio nativo](UI05_VISUAL_COMPARISON.md#quinta-medición-ventanas-nativas-de-windows): Jugar estable a 980 × 552 y 125 %. Cuatro temas, persistencia y versión nativa verificados en `5bd9b6d`; [icono de AxiosMC](UI05_P4_VISUAL.md#icono-del-servidor-en-windows) y skin (SVC-02). | **Visual:** fuentes, arte y diferencia de fundido con movimiento reducido (se respeta la preferencia). **QA:** otros tamaños y escalas. |
| UI-06 | [Fatal y espera](UI05_P4_VISUAL.md#espera-de-microsoft-y-fatal-de-arranque): errores sin caché y de configuración, cierre por Enter y foco. Selector con tarjetas, cancelación, confirmación y persistencia verificados en WebView2; `76a80ac` elimina la sombra provisional y deja el marco fuera del desenfoque. | **QA:** lector de pantalla y cuentas reales. **Visual:** diferencias de espera, fondo y tipografía. |
| UI-07 | Español e inglés por idioma del sistema, con español de respaldo y sobrescritura de producto. Chrome verificó ambos idiomas y el respaldo; WebView2 verificó diagnósticos y Ajustes en Windows, y la respuesta HTTP local se probó sin cuenta real (`58f46a2`, [evidencia](PROGRESS.md#ui-07-y-cfg-01--localización-y-recuperación-de-ajustes)). | **QA del candidato:** ciclo nativo con Windows configurado en inglés, retorno real de Microsoft y otros escritorios. No se añadió selector manual. |
| AUTH-01 | Microsoft, Xbox y Minecraft en `auth/`; ingreso real Windows (`829fac8`, `75c7b6c`) y [renovación real](https://github.com/wally720/mcsquad-launcher2/commit/2b59713). Metadatos separados del almacén de credenciales. | **QA:** expiración y errores con el port actual; almacenes de Linux y macOS. No confundir el prototipo con el candidato. |
| AUTH-02 | `account_commands.rs`, `accounts.js`: selección, cancelación y cierre local. `tests/accounts.html` y `access-check.html` cubren rutas simuladas. | **QA:** cambio entre cuentas reales, cancelación nativa y cierre de la última cuenta con reinicio. |
| DIST-01 | Nebula 1.0.116 y caché en Windows (`c5f6279`); selección real de servidor desde el port en [P3](UI05_IPC_QA.md). | **QA:** repetir con el catálogo objetivo del candidato, no rehacer el selector. |
| DIST-02 | Arranque sin red en Windows y Linux (`6acdad8`); `distribution/remote.rs` prueba recuperación de disco, memoria y fallo de ambas fuentes. | **QA:** recuperación del candidato instalado ante caché inválida y caída de red. |
| DIST-03 | [Contrato F0](F0_EVIDENCE.md), 170 destinos contrastados (`a12ac08`); `distribution.rs` y `layout.rs` resuelven módulos y rutas. | **QA:** variantes no presentes en la muestra; no extrapolar a todos los manifiestos. |
| DL-01 | Windows: 170/170 instalados, 1 reparado y 169 intactos, tercera pasada sin reemplazos (`a33e6ed`). `downloads.rs` prueba integridad y conservación ante fallos. | **QA:** instalación limpia y reparación del candidato, política de reintentos y otras plataformas. |
| DL-02 | [Progreso y cancelación](UI05_IPC_QA.md#cancelar-preparación-en-windows): error y cancelación en ambos modos, también en NSIS QA. `d1dabdf` verificó recuperación de controles. | **QA:** recorrido completo del candidato. Cancelar preparación no detiene Java ya iniciado. |
| JAVA-01 | Detección, selección compatible, descarga y reutilización de Java 21 en Windows (`dc43f5f`); [selector nativo](UI05_P4_VISUAL.md#selector-nativo-de-java) con instalaciones sintéticas (`5097b9e`). | **QA:** arranque con ejecutable elegido en el candidato y aprovisionamiento por plataforma. |
| JAVA-02 | [RAM automática en Windows y perfiles manuales](UI05_P4_VISUAL.md#memoria-jvm-por-servidor) (`13fdf8b`), [G1](UI05_P4_VISUAL.md#perfil-jvm-g1-por-servidor) y flags manuales efectivos en Java 21 y 25. [Plan NeoForge real](UI05_P4_VISUAL.md#preparación-neoforge-con-el-catálogo-real) validado sin iniciar el juego. | **Código:** medición física fuera de Windows. **QA:** partida del candidato en automático y con perfil personalizado. |
| RUN-01 | NeoForge 1.21.1 real, unido y desacoplado (`1ecae33`, `aa8f236`); [P3](UI05_IPC_QA.md) verificó ventana, cierre y limpieza. | **QA:** candidato instalado y otros escritorios. La base Vanilla no demuestra lanzamiento independiente sin NeoForge. 26.4.1/Java 25 solo si entra en el catálogo objetivo. |
| RUN-02 | `launch.rs`: classpath, exclusiones, nativos, argumentos y módulos. [Recuperación de sesión](https://github.com/wally720/mcsquad-launcher2/actions/runs/50859031504/attempts/2) con Java sintético en Linux/macOS. | **QA:** comparación semántica completa de argumentos y diagnósticos por variante. |
| MOD-01 | Opcionales persistentes por servidor; [NeoForge real](UI05_IPC_QA.md#repetir) omitió un mod desactivado y conservó otros 97. | **QA:** comportamiento en el paquete candidato. |
| MOD-02 | [JAR locales](UI05_P4_VISUAL.md#mods-locales-en-windows): abrir carpeta, recargar, importar desactivado, activar, arrastrar, [cargar Dynamic FPS](UI05_IPC_QA.md#jar-local-desde-el-explorador) (`c1d1c99`) y [enviar a la papelera](UI05_P4_VISUAL.md#papelera-de-mods-locales) (`52cec63`). | **QA:** comprobar el rechazo en un volumen sin papelera. La prueba de Windows verificó el contenido reciclado, no la restauración manual. |
| MOD-03 | **Aceptado** (`d5b5efc`): selección, desactivación, persistencia de Iris y [renderizado con Complementary](UI05_P4_VISUAL.md#renderizado-real-con-iris). | No repetir este caso sin regresión o cambio relevante. |
| CFG-01 | TOML validado con respaldo, restauración y restablecimiento explícito sin borrar los bytes dañados. Prueba Rust con dos procesos y WebView2 con copia inicial, rechazo, restauración y restablecimiento, sin modificar cuentas ni partida de prueba (`58f46a2`). | **QA del candidato:** repetir la recuperación desde el instalador y por plataforma. No confundir esta recuperación de ajustes con la del actualizador. |
| CFG-02 | `preferences.js` declara siete pestañas. [Cuenta, Minecraft y Mods](UI05_P4_VISUAL.md#cuenta-minecraft-y-mods--segunda-comparación) coinciden en geometría; teclado y foco verificados. Bloqueo y recuperación en preparación (`d1dabdf`); fase de juego simulada (`abf8d70`). | **QA:** controles con Java real en ejecución, incluidos los límites del modo desacoplado; revisar fidelidad del resto de pestañas. |
| CFG-03 | `ArcadeChange`: resolución, pantalla completa, autoconexión, desacoplado, tema, intro, RAM, G1 y [preliminares](UI05_IPC_QA.md#versiones-preliminares-en-windows) (`c0947a5`). [Directorio de datos en Windows](UI05_P4_VISUAL.md#directorio-de-datos-en-windows) (`f8418d0`): selección nativa, persistencia y restablecimiento. | La carpeta seleccionada no reubica Java administrado. **QA:** partida en la nueva raíz y otras plataformas. |
| SVC-01 | [Estado en línea y sin conexión](UI05_P4_VISUAL.md#estado-del-servidor-en-windows), AxiosMC real y [SRV local](UI05_P4_VISUAL.md#resolución-srv) con reintentos (`518394f`). | **QA:** dominio público SRV cuando esté disponible; el catálogo probado usaba IP y puerto. |
| SVC-02 | **Aceptado** (`f2bfd81`): [skin 3D y giro](UI05_P4_VISUAL.md#skin-de-la-cuenta-en-windows) con perfil real. Alternativa estática y cambio de cuenta con datos sintéticos. | No reabrir skin ni giro. La prueba con dos cuentas reales corresponde a AUTH-02. |
| SVC-03 | Discord (`9fbbd7f`): cuatro estados con IPC simulado, captura con Java 25. [Enlaces](UI05_P4_VISUAL.md#enlaces-externos): despacho simulado, validación de IDs y apertura real de GitHub desde el pie (`6c27ec7`). | **QA:** Discord real durante carga, entrada y cierre; el aviso de entrada depende del mensaje en inglés del jugador local. Verificar los demás destinos externos. |
| UPD-01 | [NSIS x64](UI05_IPC_QA.md#instalador-windows-de-qa) por usuario y [actualización firmada de QA](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows) 0.0.0 → 0.0.1 → recuperación 0.0.2 (`cc91b91`). Rechazó paquete sin firma y versión inferior; preservó datos sintéticos. | **Distribución:** canal, firmas y flujo de publicación del producto. **QA:** instalación, partida autenticada y recuperación del candidato; no repetir como si no existiera el actualizador. |
| UPD-02 | Acerca de, versión, consulta explícita, notas, errores y bloqueo de actualización en partida simulada (`fa76468`). [Selección de versiones](UI05_IPC_QA.md#versiones-preliminares-en-windows) con manifiestos locales, reinicio y rechazo de ofertas obsoletas (`c0947a5`). | **Código:** sin canal o fuera de Windows el actualizador devuelve `Disabled`. **Distribución y QA:** configurar los manifiestos del candidato y validar paquetes firmados en ambos canales. |
| OS-01 | Windows x64 con WebView2 y juego real. [F1 Linux](F1_EVIDENCE.md) probó la ventana nativa; no el port completo. | **QA:** instalación, interacción y juego por SO y arquitectura, incluido macOS Intel/ARM. |
| OS-02 | [Paquetes QA históricos](https://github.com/wally720/mcsquad-launcher2/actions/runs/50864052651) `.deb` Linux x64 y `.dmg` macOS ARM64 (`bc47fef`); NSIS Windows probado por separado. | **QA:** instalar y ejecutar candidatos, registrar tamaños comparables por plataforma. La AppImage de F0 corresponde al original. |

### Corte de aceptación UI-05 — Windows

Aplicar [P0–P4 y sus criterios de salida](ARCADE_ROADMAP.md). Registrar por separado origen autorizado, port aislado, integración y fidelidad final. Los puntos 2 y 3 se verifican respectivamente en P2 y P3.

1. Usar la pantalla autenticada de v1.1.12 como referencia. Consultar el [inventario UI-05](UI05_ASSET_INVENTORY.md) antes de incorporar recursos. Si falta evidencia de licencia, no copiar el recurso ni presentar un sustituto como paridad.
2. Demostrar que se renderiza la presentación original trazable en WebView2. Comparar ventana completa y estados, no solo medidas o tres zonas. No cambiar launch_game ni las cuentas durante la prueba aislada.
3. Desde la pantalla recuperada, abrir NeoForge con el perfil aislado de QA y confirmar el cierre normal y la limpieza. La prueba anterior de Jugar valida el backend, no el nuevo punto de entrada. Guardar el commit y la evidencia sin datos de cuenta.

La prueba interactiva del port en Linux/macOS sigue pendiente y no bloquea este corte de Windows. La actualización y recuperación firmadas ya se demostraron en QA Windows; F6 exige repetir el ciclo con el candidato.

## Inventario F0

Rutas relativas a `app/` del original salvo indicación. «Observado» se refiere al launcher 1.1.12. Esta tabla conserva los casos de referencia; el avance del cliente nuevo se registra arriba.

| ID | Función o pantalla | Referencia original | Caso y estado F0 |
|---|---|---|---|
| UI-02 | Ventana, minimizar, maximizar, cerrar y arrastrar | `frame.ejs`, `assets/js/scripts/uicore.js`, `index.js` | Ventana y controles visibles en Linux; acciones y menús nativos pendientes |
| UI-03 | Espera, intro, omisión, audio y continuado | `waiting.ejs`, `assets/js/scripts/uibinder.js`, `assets/css/squad-arcade-intro.css` | Intro lista y transición tras «Continuar» observadas; audio y ajuste de omisión pendientes |
| UI-04 | Bienvenida y opciones de login | `welcome.ejs`, `loginOptions.ejs`, `assets/js/scripts/loginOptions.js` | Opciones de login observadas; bienvenida heredada identificada en fuente, verificar alcanzabilidad |
| UI-05 | Inicio Arcade, selector de tema, animaciones y accesibilidad | `landing.ejs`, `assets/js/scripts/squad-arcade.js` | Comparar presets, fondo, transiciones, foco, teclado y movimiento reducido; pendiente de cuenta |
| UI-06 | Overlays, fatal de inicio, selección de servidor y cuenta | `overlay.ejs`, `assets/js/scripts/overlay.js`, `assets/js/scripts/uibinder.js` | Fatal sin catálogo ni caché observado; verificar selección, cierre, confirmación y restauración de foco |
| UI-07 | Textos localizados | `assets/js/langloader.js`, `assets/lang/` | Confirmada carga de base y sobrescrituras en fuente; español observado, probar claves de respaldo |
| CFG-02 | Ajustes Arcade, navegación y guardado | `settings.ejs`, `assets/js/scripts/squad-arcade-settings.js` | Verificar siete pestañas, guardar y volver, orden de foco y reapertura |
| CFG-03 | Ajustes Minecraft y launcher | `settings.ejs`, `assets/js/scripts/settings.js`, `assets/js/configmanager.js` | Cambiar resolución, pantalla completa, conexión automática, proceso desacoplado, carpeta, intro y preferencia de versiones preliminares |
| AUTH-02 | Ingreso, renovación, selección y salida de cuentas | `assets/js/authmanager.js`, `assets/js/scripts/settings.js`, `index.js` | Cuenta válida y selección persistida observadas en el original Windows; quedan cancelación, expiración, selección alternativa y salida de la última cuenta |
| DIST-02 | Inicio y refresco con catálogo local | `assets/js/distromanager.js`, `assets/js/preloader.js`, `assets/js/scripts/uibinder.js` | Original arranca con caché sembrada; lector compara JSON real y saneado; recuperación controlada por HTTP 404 y JSON corrupto, y fallback en memoria comprobados |
| DIST-03 | Contrato de módulos y ruta | Nebula fijado y fixture F0 | Observadas 170 entradas, 5 exclusiones de classpath y 19 rutas explícitas; faltan variantes restantes de Nebula |
| DL-02 | Preparación, progreso y error de lanzamiento | `assets/js/scripts/landing.js`, `assets/js/scripts/squad-arcade.js` | Comparar fases de validación, descarga y recuperación tras corrupción; pendiente |
| JAVA-02 | Preferencias por servidor, memoria y descarga | `settings.ejs`, `assets/js/scripts/settings.js`, `assets/js/scripts/landing.js` | Java efectivo observado en lector para catálogo disponible; verificar binario, rango y RAM |
| RUN-02 | Permisos de módulos, cargador, librerías, nativos y argumentos | `assets/js/processbuilder.js` | Constructor original ejecutado con manifiestos reales y entradas sintéticas; cinco exclusiones verificadas; Java con sesión observado en Windows; captura real resumida sin secretos en F0_EVIDENCE |
| MOD-02 | Mods requeridos, opcionales y locales | `assets/js/scripts/settings.js`, `assets/js/scripts/squad-arcade-settings-mods.js`, `assets/js/dropinmodutil.js` | Activar, desactivar, retirar a papelera, recargar, abrir carpeta y persistir por servidor |
| MOD-03 | Shaderpacks | `settings.ejs`, `assets/js/scripts/settings.js` | Enumerar, elegir, desactivar y persistir; pendiente |
| SVC-02 | Skin 3D y alternativa estática | `assets/js/scripts/squad-arcade.js` | Probar carga, cambio de cuenta y error de recurso; pendiente |
| SVC-03 | Estado de servidor, Discord y enlaces | `assets/js/serverstatuscontroller.js`, `assets/js/discordwrapper.js`, `landing.ejs` | Comparar estados en línea, fuera de línea y error, presencia y navegación externa |
| UPD-02 | Acerca de, notas y actualizaciones | `settings.ejs`, `assets/js/scripts/settings.js`, `index.js` | Comparar estados visibles, notas y errores con actualizador oficial del nuevo producto |
| OS-02 | Instalador y ventana Linux; tamaños por plataforma | Release v1.1.12 | AppImage descargada y ejecutada; Windows y macOS con tamaños de release verificados |

Capturas, versiones, condiciones y pendientes de la baseline en [F0_EVIDENCE.md](F0_EVIDENCE.md).
