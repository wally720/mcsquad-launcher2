# Auditoría del frontend original · F0

Base de destino: `830963f`. Fuente: [v1.1.12 fijada](https://github.com/wally720/MCSquad/tree/bb83228f65b2aaee4faa44af55bb48462ebf60a7/app). Revisión estática del árbol Git y dependencias, no prueba de ejecución, autoría ni aprobación de licencias. No se importó material. [Orden de ejecución](ARCADE_ROADMAP.md).

Este inventario es la foto histórica de F0, no el estado del candidato. Para los recursos ya integrados y las brechas actuales, consultar la [matriz](PARITY_MATRIX.md) y la [auditoría de Windows](WINDOWS_CANDIDATE_AUDIT.md).

## Hallazgos que cambian la decisión

- F1 probó [el error de arranque](F1_EVIDENCE.md), no la portabilidad del Inicio original. El prototipo de `3c7199d` evolucionó hasta la [reconstrucción](UI05_ARCADE_A.md) de `c005d10`. No hay prueba de que sea necesario redibujar Arcade.
- En el repositorio de origen, `e5b76fe` introduce cinco hojas de estilo y tres scripts específicos de Arcade. Revisar primero estos ocho archivos y el cambio de plantilla. `landing.ejs` ya existía en `ec9e95c`; de 110 líneas, Git atribuye 78 a `e5b76fe` y el resto a otras siete revisiones. No asumir que un fichero entero es propio ni que uno anterior es irrecuperable. Revisar bloques y dependencias, no porcentajes como prueba de permiso.
- El original **no arranca tal cual**: `landing.ejs` oculta #landingContainer y carga landing.js antes de squad-arcade.js. El segundo requiere @electron/remote antes incluso de buscar la raíz. Omitir los scripts sin sustituir el arranque deja la vista oculta; cargar ambos arrastra dependencias de escritorio. La prueba debe conservar el DOM y controlar explícitamente inicio, visibilidad y datos.
- No confundir fondo local, icono de catálogo y skin. El original lee rawServer.icon, con respaldo SealCircle.png. ServerSummary en `src-tauri/src/main.rs` entrega id, name, description, version y minecraftVersion, **no icon**. ServerChoice solo id y name. El avatar usa un servicio externo con UUID. Restaurar el CSS por sí solo no puede recuperar esas imágenes.

## Clasificación de los 99 archivos de app/ en bb83228

R = candidato a reutilizar sin rediseño; A = adaptar la parte autorizada; X = excluir del paquete y cubrir su contrato sin copiar código; P = retener por permiso. **R/A indican prioridad técnica, no autorización.** Rutas relativas a app/; grupos exhaustivos por función.

| Ruta | Clase | Tratamiento |
|---|---|---|
| app.ejs | A | Conservar estructura e inclusiones autorizadas. Resolver lang, bkid y parciales al compilar; revisar JPEG embebido, scripts y política de contenido. No importar la página entera a ciegas. |
| landing.ejs | A | Primer corte: preservar árbol, clases, atributos data-sa-*, diálogo y foco. Separar scripts de la plantilla. |
| frame.ejs, overlay.ejs | A | Conservar presentación admisible; controles de ventana, gestión de diálogos y retorno del foco con puente local. |
| waiting.ejs, welcome.ejs, loginOptions.ejs, settings.ejs | A | Portar por recorrido tras Inicio; revisar traducciones, visibilidad y enlaces a scripts de cada parcial. |
| assets/css/launcher.css | A | Base anterior a Arcade: aislar reglas globales necesarias, fuentes y rutas; no importar legado completo. |
| assets/css/squad-arcade.css, squad-arcade-startup.css, squad-arcade-intro.css, squad-arcade-settings.css, squad-arcade-settings-mods.css | R | Mantener cascada en este orden tras la base, variables, temas, estados y animaciones. No traducir a una hoja nueva por similitud visual. |
| assets/lang/_custom.toml, en_US.toml | A | Revisar texto por clave; conservar base y sobrescrituras, sin identificadores heredados de producto. |
| assets/js/scripts/squad-arcade.js | A | Priorizar lógica visual, entrada, tema y eventos. Separar conexiones según tabla inferior. |
| assets/js/scripts/squad-arcade-settings.js, squad-arcade-settings-mods.js, welcome.js | A | Conservar animación autorizada; revisar globales, Anime.js y ciclo de vistas. |
| assets/js/scripts/loginOptions.js, overlay.js, settings.js | A | Separar presentación de auth, archivos y configuración; no arrastrar módulos Node por transitividad. |
| assets/js/scripts/landing.js, uibinder.js, uicore.js | X | No cargar controladores completos: incluyen proceso, gestores, Electron o dependencias heredadas. Identificar eventos necesarios antes de sustituir la coordinación. |
| assets/js/safedom.js | R | Verificar procedencia y contexto de uso; mantener tratamiento seguro de textos incluso si se excluye. |
| assets/js/langloader.js, ipcconstants.js, isdev.js, preloader.js | X | Sustituir carga de idiomas, entorno, puente e inicio por build y contratos actuales. |
| assets/js/authmanager.js, configmanager.js, distromanager.js, processbuilder.js, dropinmodutil.js | X | Responsabilidad nativa; registrar carencias de configuración y mods, no reintroducir acceso a sistema desde la vista. |
| assets/js/discordwrapper.js, serverstatus.js, serverstatuscontroller.js | X | Servicios independientes SVC-01. No simular disponibilidad en producción. |
| assets/images/backgrounds/0.jpg…36.jpg, assets/images/icons/{discord,github,instagram,link,x,youtube}.svg, assets/images/{minecraft.icns,SealCircle.ico,SealCircle.png} | P | 46 archivos. Distinguir recursos de ventana, sello, enlaces y escena. |
| assets/fonts/Avenir-*.ttf (12), assets/fonts/ringbearer.ttf, assets/audio/intro-tormenta-arcade.wav | P | 14 archivos. Prioridad Book/Medium; no bloquear Inicio por audio de intro. |

Control: 8 EJS + 6 CSS + 2 TOML + 23 JS + 60 binarios/gráficos = 99. Fuera de app/: index.js y empaquetado Electron excluidos; package-lock y avisos originales son evidencia, no dependencias a instalar en el producto.

## Puntos de adaptación de squad-arcade.js

| Líneas de origen | Conservar / conectar en destino |
|---|---|
| 4–45 | Versión desde el producto actual, no remote.app. Revisar paquetes exactos y avisos antes de integrar Anime.js o Skinview3D; no habilitar require en WebView. |
| 234–235, 549–559 | Tema de ConfigManager: UI local en prueba; persistencia real pendiente. Cuenta y servidor de prueba primero; luego list_accounts, initialize_launcher y select_server. Proyectar el resumen a la vista, no replicar todo DistroAPI. |
| 257–271, 319–356 | Datos del servidor y avatar. Comprobar fuente autorizada del icono, URL y respaldo sin red; no enviar UUID por defecto. No habilitar Jugar solo por existir servidor. |
| 433–457 | launchGame → launch_game; toggleServerSelection → selector; openSettings → destinos reales Mods, cuenta y ajustes. No conectar dos veces eventos del prototipo. |
| 537–570 | Revisar estado/progreso inicial y actualizaciones updateServer, updateAccount, updateStatus, setEnabled, setLaunching, setLaunchDetails, setLaunchPercentage. No inventar eventos o porcentajes que Rust no emite. |

Comandos adicionales registrados en destino: close_launcher, sign_in_microsoft, cancel_account_operation, select_account, forget_account. Conservar aislamiento de credenciales, bloqueo y cancelación de operaciones. No existe en esa lista persistencia de tema, consulta de jugadores ni comando de mods. Registrar brechas antes de ampliar IPC.

## Permisos y reproducción

El LICENSE.txt de origen incluye un aviso MIT de tercero. ADR-005/006 y AGENTS.md siguen vigentes. No quitar avisos, no copiar código excluido ni deducir titularidad por nombre de archivo o commit. [Inventario gráfico](UI05_ASSET_INVENTORY.md). Para cada bloque a incorporar, registrar ruta y rango, revisión, procedencia, permiso verificable, avisos, alcance de uso y decisión. Si hay duda, pedir al responsable de MCSquad evidencia concreta del bloque, sin solicitar secretos ni subir documentos privados. **No hay autorización nueva acreditada por esta auditoría.**

Reproducción opcional de la inspección, en la referencia original de solo lectura, no en el destino. No hace falta ejecutar Electron ni instalar dependencias:

- `git rev-parse bb83228^{commit}` → comparar SHA completo con [F0](F0_EVIDENCE.md).
- `git ls-tree -r --name-only bb83228 app` y `git show bb83228:app/app.ejs` → inventario y orden.
- `git diff 4aac664 bb83228 -- app/landing.ejs` y `git blame bb83228 -- app/landing.ejs` → distinguir cambios del marcado base.
- `git log --diff-filter=A --name-only bb83228 -- app/assets/css app/assets/js/scripts` → localizar altas. No equivale a verificar derechos.
