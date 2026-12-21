# Matriz de paridad inicial
Estado de todas las filas: pendiente de caracterización; no es inventario exhaustivo. Codex debe añadir IDs por función/pantalla, archivo original, caso de prueba, evidencia y resultado.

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

## Inventario F0

Rutas relativas a `app/` del original salvo indicación. «Observado» se refiere al launcher 1.1.12. La comparación con el launcher nuevo queda pendiente en todas las filas.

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
