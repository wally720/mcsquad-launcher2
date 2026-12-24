# Matriz de paridad

**UI-05: [port original demostrado](UI05_PORT_QA.md) y [lanzamiento integrado verificado en QA Windows](UI05_IPC_QA.md); paridad final pendiente.** La [entrega A](UI05_ARCADE_A.md) evalúa la reconstrucción anterior, no la plantilla fuente. El OAuth histórico del prototipo no certifica todas las rutas nativas del port.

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

La evidencia corresponde a la plataforma, versión y alcance indicados. Una prueba del núcleo, una prueba con IPC simulado o un instalador que abre la ventana no sustituyen una prueba de paridad de la interfaz.

| ID | Estado verificado | Qué falta para cerrar |
|---|---|---|
| UI-01–04, UI-06–07 | Prototipo de error de arranque comparado con v1.1.12; ventana nativa y cierre por IPC en Linux ([F1](F1_EVIDENCE.md)). | Controles completos, intro, bienvenida, overlays, navegación e idiomas. La tipografía y el icono provisionales no acreditan fidelidad. |
| UI-01 · Cuenta, Ajustes y Mods | [P4 Windows](UI05_P4_VISUAL.md#cuenta-minecraft-y-mods--segunda-comparación): paneles originales con barra lateral, navegación por teclado, retorno de foco y módulos en columnas. Posición y tamaño del panel coinciden con Electron v1.1.12. | Tipografía, comparación del retrato de Cuenta, animaciones, idiomas y destinos aún no habilitados; confirmar otras escalas y plataformas. |
| UI-04 y UI-06 · Espera y error de inicio | [P4 Windows](UI05_P4_VISUAL.md#espera-de-microsoft-y-fatal-de-arranque): fallo real sin caché y ajustes inválidos con diagnóstico, descripción de Cerrar y cierre por Enter. WebView2 con OAuth simulado reprodujo superficie y posición vertical del título y verificó cancelación y foco. | Flujo con navegador Microsoft real, lector de pantalla, spinner y fondo fatal autorizados, fuentes, idiomas y otras escalas. |
| UI-05 | WebView2 verificó teclado y datos de Nebula, incluidos el estado en línea y el [icono de AxiosMC](UI05_P4_VISUAL.md#icono-del-servidor-en-windows) en Inicio y el selector. La [comparación nativa en Windows](UI05_VISUAL_COMPARISON.md#quinta-medición-ventanas-nativas-de-windows), a 980 × 552 y escala 1,25, confirmó que Jugar no se mueve y su geometría difiere como máximo 0,4 px CSS. Tauri omite la entrada con movimiento reducido; el original conserva un fundido. | Skin de la cuenta, recorridos y recursos restantes. Siguen abiertas la fidelidad del prólogo, las fuentes y el arte. |
| AUTH-01–02 | Ingreso real en Windows (`829fac8`) y renovación real ([registro](https://github.com/wally720/mcsquad-launcher2/commit/2b59713)); cancelación, selección fallida y cierre local cubiertos con IPC simulado. | Comparar expiración, cancelación, selección y cierre en el flujo nativo; no dar por verificados los almacenes de Linux/macOS. |
| DIST-01–03 | Consulta y caché en Windows (`c5f6279`); fallback desde disco con arranque nativo Linux (`6acdad8`); 170 destinos del catálogo 1.0.116 contrastados con una instalación Windows (`a12ac08`). | Variantes restantes de Nebula y selector de servidor original. |
| DL-01–02 | QA Windows instaló los 170 artefactos Nebula y reparó uno sin reemplazar los otros (`a33e6ed`). [Jugar](UI05_IPC_QA.md#progreso-de-jugar-en-windows) informa etapas y conteos de base y pack. WebView2 probó el error y la [cancelación](UI05_IPC_QA.md#cancelar-preparación-en-windows) en ambos modos; Rust verificó limpieza y conservación del archivo previo. | Verificar progreso, cancelación y cierre desde el paquete candidato; validar las plataformas restantes. |
| JAVA-01–02 | Windows aprovisionó y reutilizó Java 21 (`dc43f5f`); [Java en Ajustes QA](UI05_P4_VISUAL.md#acerca-de-y-java) consulta el plan sin instalar nada. [Memoria](UI05_P4_VISUAL.md#memoria-jvm-por-servidor), [ejecutable](UI05_P4_VISUAL.md#selector-nativo-de-java) y [G1](UI05_P4_VISUAL.md#perfil-jvm-g1-por-servidor) se guardan por servidor; Java 21 y 25 verificaron flags efectivos de heap y G1. | Memoria automática equivalente y prueba del juego candidato con ejecutable, memoria y G1 personalizados. La entrada libre de flags no forma parte del puente seguro. Preparación real por plataforma/arquitectura. |
| RUN-01–02 | NeoForge 1.21.1 abrió desde Jugar en Windows y siguió activo al cerrar el launcher en modo desacoplado (`1ecae33`, `aa8f236`). [CI de recuperación](https://github.com/wally720/mcsquad-launcher2/actions/runs/50859031504/attempts/2) probó Java con datos sintéticos en Linux/macOS. | Comparación semántica completa de argumentos, cancelación y diagnóstico, variantes y Jugar real en otros escritorios. 26.4.1/Java 25 queda condicionado al catálogo objetivo; no se observó en Nebula 1.0.116. |
| MOD-01–03, CFG-01–03 | WebView2 QA verificó ajustes, tema e intro tras reinicio, selección de mods opcionales, [activación](UI05_P4_VISUAL.md#mods-locales-en-windows) e [importación desactivada de JAR locales](UI05_P4_VISUAL.md#importar-un-jar-en-windows) y [selección de shaders en Iris](UI05_P4_VISUAL.md#selector-de-iris-en-windows) por servidor. [NeoForge real](UI05_IPC_QA.md#repetir) abrió con un mod de catálogo desactivado omitido de la lista de lanzamiento y otros 97 presentes. El modo desacoplado tuvo una verificación previa con juego real en Windows. | Se verificó [arrastre desde el Explorador y carga local de Dynamic FPS en NeoForge](UI05_IPC_QA.md#jar-local-desde-el-explorador). Se verificó apertura de carpeta, entrega fuera del botón, duplicado y [renderizado real con Complementary](UI05_P4_VISUAL.md#renderizado-real-con-iris). Shaders aceptados por el usuario. Falta probar el comportamiento de los ajustes durante el juego; revisar fidelidad de las pantallas originales. |
| SVC-01–03 | [Enlaces del pie y Acerca de](UI05_P4_VISUAL.md#enlaces-externos): despacho simulado, validación nativa de IDs y apertura real de GitHub desde el pie. Discord (`9fbbd7f`): cuatro estados por servidor con IPC simulado y captura de salida probada con Java 25. [Estado de servidor](UI05_P4_VISUAL.md#estado-del-servidor-en-windows): estados sin conexión y en línea en WebView2, este último con AxiosMC real y el catálogo 1.0.116. [Skin 3D](UI05_P4_VISUAL.md#skin-de-la-cuenta-en-windows) con perfil real, giro confirmado por el usuario y alternativa estática con textura sintética. [SRV](UI05_P4_VISUAL.md#resolución-srv) verificado con DNS local y pruebas de reintento. | Discord real durante la carga, entrada y cierre, y apertura de los demás destinos. El catálogo actual no permite validar SRV con un dominio público. |
| UPD-01–02, OS-01–02 | [NSIS x64 local con Arcade portado](UI05_IPC_QA.md#instalador-windows-de-qa): instalación manual por usuario, Acceso y error/cancelación de Jugar. [Actualizador Windows](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows): consulta explícita, notas, rechazo sin firma o con versión inferior, actualización completa 0.0.0 → 0.0.1 y recuperación como 0.0.2 con firma de QA. Se conservaron ajustes, metadatos sintéticos y opciones de la instancia. [QA histórico del `97a339c`](https://github.com/wally720/mcsquad-launcher2/actions/runs/50864052651): `.deb` Linux x64 y `.dmg` macOS ARM64 verificados como paquetes. | Arranque autenticado, firmas y canal de distribución, actualización y recuperación con el candidato y sus datos, y plataformas restantes. Los paquetes de depuración no son candidatos. |

### Corte de aceptación UI-05 — Windows

Aplicar [P0–P4 y sus criterios de salida](ARCADE_ROADMAP.md). Registrar por separado origen autorizado, port aislado, integración y fidelidad final. Los puntos 2 y 3 se verifican respectivamente en P2 y P3.

1. Usar la pantalla autenticada de v1.1.12 como referencia. Consultar el [inventario UI-05](UI05_ASSET_INVENTORY.md) antes de incorporar recursos. Si falta evidencia de licencia, no copiar el recurso ni presentar un sustituto como paridad.
2. Demostrar que se renderiza la presentación original trazable en WebView2. Comparar ventana completa y estados, no solo medidas o tres zonas. No cambiar launch_game ni las cuentas durante la prueba aislada.
3. Desde la pantalla recuperada, abrir NeoForge con el perfil aislado de QA y confirmar el cierre normal y la limpieza. La prueba anterior de Jugar valida el backend, no el nuevo punto de entrada. Guardar el commit y la evidencia sin datos de cuenta.

La prueba interactiva en Linux/macOS sigue pendiente y no bloquea este corte de Windows. La actualización firmada y el rollback quedan en F6; conservar los paquetes actuales como apoyo de QA.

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
