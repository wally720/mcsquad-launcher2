# P4 · Comparación visual de Arcade en Windows

**Corte de Windows del bloque 4 verificado.** Los apartados posteriores conservan los cortes históricos por pantalla. La sustitución de la entrada normal se verificó en el [bloque 5](UI05_IPC_QA.md#arcade-como-entrada-normal-de-windows).

## Cierre del bloque 4 · Windows

Con la autorización del titular se incorporaron las tres fuentes usadas por Arcade, el fondo de la captura de referencia para el error de arranque y el gráfico de espera original. La espera conserva Cancelar y el anuncio accesible del estado; el gráfico queda estático si se solicita movimiento reducido. En Ajustes, Minecraft explica el modo de proceso separado debajo de su etiqueta y Mods vuelve a distinguir la versión de Minecraft de la del pack.

- WebView2: Intro con y sin movimiento reducido, tamaño normal y compacto, Continuar por teclado y omisión persistente; Acceso con el mismo rectángulo de referencia; ambos fallos de arranque, foco y cierre. El fatal mide `(340; 137,85; 300; 298,3)` CSS frente a `(340; 138; 300; 298)` y el botón Cerrar queda en `y=400,95` frente a `401`. Se mantiene una sombra de texto por legibilidad.
- Cuenta, Minecraft y Mods mantienen el rectángulo de referencia `(214,22,766,530)`, con cambios guardados tras reinicio. Servidores conserva geometría, selección, confirmación y foco; los cuatro temas y la geometría de Jugar se mantienen.
- La galería incluye los 37 fondos originales. Se sortea uno por apertura y se conserva durante la navegación y los cambios de tema. El error fatal conserva su fondo específico.
- Chrome verificó la espera de Microsoft, el foco y la cancelación con IPC simulado, en inglés, español y con respaldo español. Los perfiles, catálogos y cuentas de estas pruebas son sintéticos; las animaciones avanzan según la preferencia del sistema.
- Evidencia local: `.atl/block4-evidence/full4/` (Intro) y `.atl/block4-evidence/gate4/` (resto). Se cierra el trabajo visual del port para Windows, no la certificación del instalador, el inicio de sesión real ni la matriz Linux/macOS.

## Bloque 4 · Marco, intro, temas y selector de servidores

En `5bd9b6d` se corrigió el port QA existente, sin portar el marco heredado ni empaquetar fuentes nuevas. El fondo del marco vuelve a atenuarse al terminar la preparación, sin oscurecer dos veces el acceso. El título del marco empieza a 12 px CSS y los tres botones ocupan 39 px CSS cada uno. La marca de Intro conserva sus dos líneas aun sin Ringbearer; el texto auxiliar usa un respaldo sans de sistema.

| Verificación Windows | Resultado |
|---|---|
| Intro a 980 × 552 CSS y escala 125 % | Movimiento normal y reducido: sello de 124 × 124 px CSS, marca en dos líneas, «Continuar» y opción de no mostrar de nuevo separados. En los PNG de 1225 × 690, el borde naranja de «Continuar» cae en `x=730` (referencia: 729) y empieza en `y=530` en ambas. Tres muestras del fondo del marco quedaron a un nivel RGB o menos por canal de las de Electron. |
| Vista compacta emulada a 520 × 400 CSS | Sin desbordamiento, con 29 px CSS entre «Continuar» y la casilla. Enter abrió Acceso y guardó la preferencia. Se esperaron dos cuadros tras emular el tamaño para evitar medir durante el redimensionado. No equivale a cambiar la escala del escritorio. |
| Inicio y marco nativo | Cuatro temas con colores distintos; foco restaurado al cerrar el selector, Nether restaurado tras reiniciar, `v0.0.0` corresponde al binario QA y Jugar quedó en `(22,420,936,84)` con tolerancia de 1 px CSS. Windows verificó maximizar, restaurar desde la ventana y desde el sistema, minimizar y cerrar. |
| Servidores (`76a80ac`) | Se eliminó la sombra heredada del diálogo provisional y el desenfoque empieza por debajo del marco. Panel conservado en `(296,7; 88,25; 386,6; 397,5)` CSS; cancelar no escribió cambios, confirmar guardó y el reinicio restauró selección y foco. |
| Acceso y espacio de trabajo | Acceso conservó la geometría frente a Electron y el recorrido por teclado. Cuenta, Minecraft y Mods conservaron `(214,22,766,530)` CSS y el guardado verificado tras reiniciar. |

Build `arcade-ipc` del código versionado, perfil aislado y catálogo saneado. Evidencia local en `.atl/block4-evidence/`: `final/` (Intro y espacio de trabajo), `retake/` (Acceso y temas) y `backdrop/` (Servidores). Para repetir, usar el build visual con sufijo nuevo y `node tests/arcade-p4-visual.mjs <salida> <sufijo> intro` o `themes`; la suite `server` reutiliza `electron-server.json`. No se abrió una cuenta real, se ejecutó Minecraft ni se volvió a probar skin o shaders. Quedan diferencias de tipografía, detalles de arte y revisión de animación y otras escalas. Las capturas no se subieron.

## Condiciones

- Referencia: Electron v1.1.12, `bb83228`, ejecutado desde la copia de QA ya preparada. Se reutilizó la captura estable de Inicio; se capturaron seis pantallas adicionales, con perfiles sintéticos.
- Candidato: WebView2 del frontend de `59b0ef8` exportado del índice, sin trabajo local ajeno, y nueva pasada con las dos correcciones de esta revisión. Ambas: 980 × 552 CSS, escala 125 %, PNG 1225 × 690 y Overworld. Se compararon estados estáticos; en Electron se aplicó movimiento reducido después de iniciar, por lo que no se acredita fidelidad de la animación.
- Evidencia local: `.atl/arcade-p4-comparison/`, retoma `retake/` y referencia de Inicio en `.atl/arcade-port-evidence/electron-reduce.{png,json}`. Se revisaron las imágenes completas; las medidas son CSS salvo que se indiquen píxeles físicos. No se incluyeron capturas ni perfiles en Git.

## Diferencias por pantalla

| Pantalla | Observación y trabajo pendiente |
|---|---|
| Marco | Ambos reservan 22 px. Difieren la posición del título, la intensidad del fondo y el aspecto de los iconos. En Windows el arrastre desplazó `(84,54)` píxeles físicos tanto desde el título como desde el tramo vacío, sin redimensionar. No cubre otras plataformas. |
| Preparación | No se capturó la transición equivalente de Electron en este corte. WebView2 dejaba una franja de 22 px debajo del marco por aplicar el desplazamiento dos veces. Corregido: la superficie volvió de `(0,44,980,508)` a `(0,22,980,530)`. |
| Intro | Ambas ocupan `(0,22,980,530)` y se compararon con Continuar habilitado. WebView2 muestra la marca en una línea y Electron en dos; difieren tipografía, posición del sello y espaciado. La preferencia de no volver a mostrar es visible en la captura QA, no en la captura original. |
| Acceso | La primera pasada mostraba un bloque QA de 310 × 101,2 px, fondo claro y título partido. La [segunda comparación](#acceso--segunda-comparación) recuperó el fondo atenuado, la superficie completa y la composición centrada. |
| Inicio | Delta 0 px CSS en marquesina, cartucho, P1, Jugar y pie. Jugar coincide en `(22,420,936,84)`. Persisten el cambio de tipografía y salto del título, la etiqueta `QA`, los remplazos del icono y avatar, y la falta de datos de estado en vivo. |
| Servidores | La primera pasada QA era un selector de 238,4 × 156,8 px. La revisión recuperó las tarjetas, descripción y desenfoque: ambos paneles miden 386,6 × 397,5 px y ocupan `(296,7; 88,25)` CSS. Persisten diferencias de tipografía, sello de respaldo y sombra del diálogo. |
| Cuenta | La primera pasada de QA abría un diálogo sobre Inicio. La segunda recuperó la pestaña de Ajustes con navegación lateral y tarjeta Microsoft. La gestión de cuentas sigue usando el diálogo nativo del cliente; el avatar es local y no se muestra el UUID. |
| Ajustes de Minecraft | La primera pasada de QA usaba un diálogo de 401,7 × 350 px. La segunda recuperó el panel de 766 × 530 px y los controles de resolución y lanzamiento. [Java y Acerca de](#acerca-de-y-java) tienen un primer corte funcional; Actualizaciones sigue pendiente. |
| Mods | La primera pasada de QA usaba un diálogo vertical. La segunda recuperó la franja del servidor, el bloque de mods adicionales y las columnas de módulos requeridos y opcionales. La edición de opcionales se conserva; añadir archivos locales y shaderpacks sigue pendiente. |
| Error de distribución | El [segundo corte](#espera-de-microsoft-y-fatal-de-arranque) compara el fatal de Electron y el fallo real sin caché de WebView2. También distingue el rechazo por ajustes inválidos. |

## Acceso · Segunda comparación

Con el perfil sin sesión y sin cuentas guardadas, el QA usa el mismo fondo propio, una atenuación del fondo y el botón de Microsoft con marca decorativa. No incorpora la plantilla ni las fuentes heredadas. El título vuelve a una sola línea; Segoe UI de sistema sigue siendo una alternativa a Avenir y no produce los mismos glifos.

| Rectángulo `(x, y, ancho, alto)` en CSS | Electron v1.1.12 | WebView2 QA |
|---|---|---|
| Vista de acceso | `(0, 22, 980, 530)` | `(0, 22, 980, 530)` |
| Título | `(333,44; 219,10; 313,11; 32,80)` | `(333,83; 219; 312,34; 33)` |
| Botón de Microsoft | `(361,99; 271,81; 256; 50)` | `(362; 272; 256; 50)` |

La prueba nativa de teclado, en un segundo arranque con una cuenta guardada sintética y ninguna seleccionada, confirmó foco visible al llegar a Microsoft con Tab, siguiente Tab a cuentas guardadas, Enter para abrir y enfocar la lista, y Escape para cerrar y devolver el foco al disparador. No abrió OAuth ni comparó visualmente la lista de cuentas o el estado «esperando navegador».

Evidencia local: `.atl/arcade-access-comparison/{electron,webview}-signed-out.{png,json}`. Para repetir solo Acceso, capturar `signed-out` con `tests/arcade-reference.cjs` en ese directorio y ejecutar `node tests/arcade-p4-visual.mjs .atl/arcade-access-comparison access` con el build visual y perfil QA nuevo.

## Cuenta, Minecraft y Mods · Segunda comparación

En `8523d92`, las tres pestañas coincidieron con v1.1.12 en el rectángulo `(214, 22, 766, 530)` CSS a 980 × 552 y 125 %, sin desbordamiento del documento. Se reutilizaron las métricas y capturas de Electron. El CSS de Arcade recupera la barra, el encabezado y las columnas; aún difieren la fuente, el fondo del marco, el avatar/sello y los detalles de algunas filas. Muchas etiquetas del catálogo se sanearon para QA. No se comprobó la animación de Ajustes ni otras escalas o plataformas.

La prueba verificó navegación con flechas y End entre pestañas habilitadas; foco de vuelta después de cerrar los selectores de cuenta y servidor; Escape sin guardar; rechazo de ancho cero; y persistencia de ancho 1440 y un mod opcional tras reiniciar. Mods se abrió al inicio de la lista. Ambos arranques cerraron con código 0; no se inició OAuth ni Minecraft.

Evidencia local: `.atl/arcade-workspace-comparison/{electron,webview}-{account,settings,mods}.*` (las capturas de referencia Electron siguen en `.atl/arcade-p4-comparison/`). Para repetir, copiar las tres métricas `electron-*.json` existentes al directorio de salida. Usar el build visual con un identificador de QA nuevo; **el sufijo pasado al script debe coincidir con el identificador incorporado al binario**. Por ejemplo:

```powershell
$config = Get-Content tests/arcade-port/visual.conf.json -Raw | ConvertFrom-Json
$config.identifier += '-workspace-nuevo'
$config | ConvertTo-Json -Depth 8 | Set-Content .atl/workspace-run.conf.json
npm run tauri -- build --debug --no-bundle --config .atl/workspace-run.conf.json
node tests/arcade-p4-visual.mjs .atl/arcade-workspace-comparison -workspace-nuevo workspace
```

## Papelera de mods locales

`52cec63` recupera la acción de `bb83228:settings.js:864` y `dropinmodutil.js:98–100`. Tras confirmar, Rust reserva el juego y vuelve a buscar el nombre exacto en la lista local del servidor seleccionado. Usa [ITransferSource::RecycleItem](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem) sin alternativa de borrado. `windows` 0.62.2 (MIT o Apache-2.0) ya estaba en el lockfile.

En WebView2, `node tests/arcade-p4-visual.mjs .atl/recycle2-dc0744a -recycle2-dc0744a picker` simuló las respuestas a la confirmación. Cancelar y mantener `game.lock` ocupado conservaron la copia desactivada. Al confirmar sin bloqueo, desapareció de la lista y del disco de la instancia. El SHA-256 del archivo en la papelera, filtrado por carpeta de origen del perfil de prueba, coincidió con el JAR sintético original. Repetir con un sufijo nuevo en el build y el comando. No se vacía la papelera.

## Importar un JAR en Windows

`db592c5`: el panel de Mods Adicionales mantiene la apertura de carpeta de `bb83228:app/settings.ejs` y añade una acción de importación en el texto de ayuda. El usuario elige el archivo con Tauri Dialog; el renderer no proporciona rutas. Rust verifica que el archivo sea regular, tenga extensión JAR y contenga la ruta de un descriptor de NeoForge o Forge. No extrae ni ejecuta el contenido. Se copia como `.jar.disabled` en la instancia activa; la activación es independiente.

Con el build visual de sufijo `-mods-ab7d50`, `node tests/arcade-p4-visual.mjs evidence -mods-ab7d50 picker` comprobó cancelar, rechazo de contenido no ZIP, copia idéntica al original con el interruptor apagado y protección de duplicados. Para repetir usar un sufijo nuevo en configuración y comando. La captura a 125 % muestra el panel en (214, 22, 766, 530) CSS. El JAR sintético solo prueba el flujo de archivos, no la carga de un mod en Minecraft.

`413c0d9`: el canal de arrastre nativo usa las coordenadas físicas y la escala de WebView2 para aplicar el estado `[drag]` de la hoja original únicamente sobre el botón de Mods. El identificador de una entrega se invalida al consumirlo, después de cinco segundos o al comenzar otro arrastre. No se aceptan rutas suministradas por el frontend ni se otorgan permisos genéricos de archivos.

La suite `picker` comprobó el registro del canal y rechazó un ID inexistente sin abrir el diálogo. Un build local de prueba independiente inyectó eventos en el manejador Rust usando solo un JAR sintético. A 125 %, al situarse cerca del borde interno se resaltó el botón, al salir se quitó el resaltado y al soltar fuera no se creó archivo. Al soltar dentro apareció la copia `.jar.disabled` idéntica y la lista mostró ambos mods desactivados. El inyector no forma parte del producto. El [arrastre real y la carga en NeoForge](UI05_IPC_QA.md#jar-local-desde-el-explorador) se comprobaron con `233e48a`. Al volver del Explorador se conserva el control enfocado si no cambian el servidor ni los nombres de archivo. La suite `picker` verificó el foco con `-modfocus-2067aa`.

En `c1d1c99`, el botón **Agregar Mods** abrió la carpeta `mods` de la instancia activa en el Explorador. Al soltar el JAR 65 píxeles físicos por debajo del punto de entrega del botón no apareció ninguna copia. Dentro del botón se creó la copia desactivada. Al repetir el mismo nombre, apareció el aviso de colisión; la fecha de modificación y el SHA-256 del destino no cambiaron. El original mantuvo su SHA-256 y no apareció una copia activa. Se retiró únicamente el archivo de prueba.

## Espera de Microsoft y fatal de arranque

En Electron v1.1.12 se ejecutaron el manejador fatal y la transición a espera en un perfil sintético, sin abrir Microsoft. En WebView2 (`dd7ec26`), sin caché y con el proxy de QA inaccesible, el backend real mostró el fatal sin usar `--preview-startup-error`. A 980 × 552 CSS y 125 %, el panel mide `(340, 141,13; 300, 291,75)` frente a `(340, 138; 300, 298)` en Electron; «Cerrar» difiere 2,73 px CSS en altura de colocación. El título, ambos párrafos y el botón tienen el mismo texto. El fondo difiere: Tauri atenúa el único fondo autorizado en este corte, no incorpora la imagen nocturna ni la fuente heredada.

Un segundo arranque con TOML inválido mostró el diagnóstico de ajustes en lugar de un falso error del catálogo. En ambos casos, preparación quedó oculta, «Cerrar» recibió el foco y Enter terminó el proceso con código 0. Evidencia local en `.atl/arcade-errors-comparison/`; con un build visual cuyo identificador termine en `-errors1`, el comando fue `node tests/arcade-p4-visual.mjs .atl/arcade-errors-comparison -errors1 errors` (usar un sufijo nuevo al recompilar). La captura de referencia se repite con `arcade-reference.cjs <copia> <salida> fatal` o `microsoft-wait`.

En `dca1532`, `access-check.html` prueba con IPC simulado un solo inicio, Escape, bloqueo de cancelaciones repetidas, fallo y reintento y descarte de respuestas tardías. Verifica retorno de foco a Microsoft y, dentro del diálogo de cuentas, retorno a Añadir sin cerrar el diálogo. Se ejecutó en Chromium y como entrada de un build aislado WebView2, sin navegador OAuth, usando `#capture-wait` para pausar la fixture durante la medición. WebView2 dio superficie `(0, 22, 980, 530)` idéntica a Electron y altura del título `y=296` frente a `295.91`; Cancelar quedó debajo del título y enfocado. No se importó el spinner heredado ni se acreditó la equivalencia tipográfica. Las capturas locales están en `.atl/auth-wait-39a226c/.atl/native-wait/`.

El build integrado repitió los dos fallos reales con la suite `errors`: Cerrar mantiene el foco inicial y describe el título y el párrafo diagnóstico visibles. En el fatal de catálogo se mantuvo la tolerancia de 1 px CSS y ambos procesos cerraron al pulsar Enter. El color del fondo no se alteró. Evidencia en `.atl/auth-wait-39a226c/.atl/native-errors/`. Quedan pendientes el ingreso/cancelación mediante el navegador Microsoft y la prueba con lector de pantalla.

## Carpetas locales por servidor

`58862ff`: recupera los controles de navegación al sistema de archivos de `bb83228:app/settings.ejs`. Solo admite Mods/Shaderpacks para la instancia seleccionada; no concede permiso genérico de apertura de rutas ni implementa arrastrar archivos, listarlos o activarlos.

- `node tests/arcade-p4-visual.mjs .atl/arcade-content-comparison -content1 workspace`, con métricas de Electron reutilizadas: Cuenta, Ajustes y Mods conservaron `(214, 22, 766, 530)` CSS; Mods abrió al inicio del panel. El guardado y reinicio de un módulo del catálogo y de la resolución siguieron pasando.
- Los dos controles estuvieron habilitados con servidor. El IPC rechazó el servidor obsoleto y el tipo inválido sin crear carpetas. Una prueba Rust creó cada carpeta en su respectiva instancia temporal y comprobó que no se reemplaza un archivo preexistente. No se comprobó el Explorador ni la carga de contenido dentro de Minecraft.

## Mods locales en Windows

`1078bf3`: muestra JAR locales y su estado en el bloque original «Mods Adicionales». Vuelve a leer la carpeta al mostrar Mods o regresar al launcher. Opera sobre archivos regulares en `mods/` de la instancia activa, excluye los que administra Nebula y protege la partida en curso. El cambio reusa la convención `.disabled`; [MoveFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefilew) no reemplaza un destino existente.

- `node tests/arcade-p4-visual.mjs .atl/arcade-local-mods-comparison -localmods1 workspace`: WebView2 mostró un JAR sintético, lo desactivó en disco, lo leyó desactivado tras reiniciar y mantuvo la geometría de las tres pantallas comparadas. No arrancó Minecraft ni usó red para autenticar.
- La prueba Rust valida la exclusión de archivos gestionados, extensiones ajenas, directorios y rutas externas, y comprueba que ambos archivos sobreviven a una colisión. No copia archivos mediante arrastre, no implementa formatos heredados fuera de NeoForge ni valida otras plataformas.

## Skin de la cuenta en Windows

Referencia de presentación: `bb83228:app/assets/js/scripts/squad-arcade.js`, visor, marcha, giro y alternativa estática. El port mantiene el panel de Inicio, giro inicial de −30°, velocidad 0,65 y flechas de ±0,2 radianes. Pausa con foco perdido, movimiento reducido o Inicio inactivo. SkinView3D 3.4.2 se carga bajo demanda; el bloque generado supera el umbral de aviso de 500 kB. Licencias en `public/SKIN_LICENSES.txt`.

Para no enviar el UUID a otro proveedor, Rust lee el perfil público de la cuenta seleccionada en `sessionserver.mojang.com`, decodifica la propiedad de texturas con base64 0.22.1 y reconstruye la URL HTTPS exclusivamente en `textures.minecraft.net`. No acepta destinos del renderer ni redirecciones. Límite de 64 KiB por respuesta, PNG de 64×64 o 64×32. No se usan tokens ni se amplía la CSP. Si falla WebGL, se usa un retrato frontal local (también en Cuenta); si no hay textura se conserva el marcador original. No se guarda una copia para uso sin conexión.

- `cargo test --locked --bin mcsquad-launcher account_skin`: identidad, dominio, ruta y dimensiones. Clippy con advertencias como errores y compilación IPC debug bloqueada correctos.
- WebView2: en una copia de QA separada, usar `skin-check.html` como entrada con la plantilla original conservada para el import raw. Resultado PASS con una textura generada en memoria: visor, teclado, pérdida de contexto, retrato con píxeles, ausencia de textura, respuesta tardía, recuperación y salida de cuenta. No se incluye la prueba en la entrada del producto.
- Build IPC real: continuar la intro con perfil QA activo. Windows detectó el control «Avatar 3D» de 208 × 310 píxeles físicos y confirmó el foco tras Flecha derecha. No se capturaron nombres, UUID ni imágenes de la cuenta. El usuario confirmó el funcionamiento de la skin y el giro con ratón. Se acepta el bloque; el cambio entre cuentas se ensayó con datos sintéticos.

## Selector de Iris en Windows

`d4f5cc4`: usa las propiedades `shaderPack` y `enableShaders` del [contrato de Iris 1.21.1](https://github.com/IrisShaders/Iris/blob/1.21.1/common/src/main/java/net/irisshaders/iris/config/IrisConfig.java). Ofrece ZIP y carpetas de shaders presentes en la instancia; no modifica los paquetes ni sobrescribe configuraciones gestionadas por Nebula. Se fija [`javaproperties 0.1.3`](https://crates.io/crates/javaproperties/0.1.3) (Apache-2.0, sin dependencias transitivas nuevas) para escapes y codificación Java. El build incluye sus archivos `LICENSE` y `NOTICE` como recursos de Tauri. Se preservan los demás valores, aunque el formato y los comentarios pueden normalizarse.

- `node tests/arcade-p4-visual.mjs .atl/arcade-iris-comparison -iris1 workspace`: el fixture seleccionó un ZIP sintético, conservó `colorSpace`, restauró la selección al reiniciar y desactivó los shaders sin borrar el valor anterior. Cuenta/Ajustes/Mods conservaron la geometría de referencia.
- La prueba Rust también verificó nombres Unicode y valores continuados, rechazó rutas externas y comprobó que una configuración perteneciente al catálogo no se modifica. Esa prueba no abre Minecraft.

### Renderizado real con Iris

Build IPC de Windows de `c1d1c99`, Minecraft 1.21.1, NeoForge 21.1.248, Iris 1.8.14-beta.1 y cliente a 1280 × 720. Con el perfil de QA y sin autoconexión:

1. En Mods, bajar hasta Shaderpacks y seleccionar **ComplementaryUnbound_r5.8.1.zip** del catálogo. Se observó «Selección guardada», `enableShaders=true` y el nombre exacto en `shaderPack`.
2. Jugar, abrir un mundo local creativo y observar la escena sin HUD. El registro nuevo identificó Complementary y el perfil HIGH. Se creó la canalización de Overworld y se observaron reflejos en el agua, nubes e iluminación. Captura local: `.atl/live-mod-3612d76/iris/high.png`.
3. Iris avisó que no pudo resolver `inPaleGarden` ni `endFlashFactor`. No se observó fallo de compilación ni desactivación del paquete. No se verificaron esos efectos concretos. La tecla O también está asignada a otros mods y abrió Inventory HUD; usar el selector del launcher.
4. Cierre normal confirmado por el registro y sin sesión temporal restante. Se restauró `iris.properties` verificando SHA-256. El mundo `qairis2401` permanece solo en QA para repetir la escena. El intento con Bliss se interrumpió al perder el foco antes de seleccionarlo; no acredita su renderizado.

## Acerca de y Java

`49036e5` recupera la navegación y las superficies de las dos pestañas: `(214, 22, 766, 530)` en Electron v1.1.12 y WebView2 a 980 × 552 CSS y 125 %, sin desbordamiento del documento. Conserva la tarjeta de versión y las secciones de servidor, memoria e instalación de Java usando el CSS propio ya trazado. No traslada los iconos heredados. Los cortes posteriores añadieron [edición de RAM](#memoria-jvm-por-servidor), [selección de ejecutable](#selector-nativo-de-java) y [opciones G1 tipadas](#perfil-jvm-g1-por-servidor).

«Acerca de» presenta la versión real del binario QA (`0.0.0`, no una versión de release). Java usó metadatos locales sintéticos para 21, cambió de servidor a un rango de Java 25, anticipó el aprovisionamiento y detectó Temurin gestionado al reabrir la pestaña tras sembrar un fixture. No ejecutó Java, no escribió en el directorio de runtimes al consultarlo y no abrió un juego. Los datos de RAM son recomendaciones de Nebula, no preferencias aplicadas.

Evidencia local: `.atl/arcade-info-comparison/{electron,webview}-{about,java}.{png,json}`. Repetir con `tests/arcade-reference.cjs <copia> <salida> info` y `node tests/arcade-p4-visual.mjs <salida> -info-nuevo info`; el sufijo debe corresponder con el identificador del build QA.

## Memoria JVM por servidor

`ca738cb`: en Windows la pestaña Java conserva los bloques de la referencia y añade los campos inicial y máximo (MiB). El límite reserva para el sistema el mayor entre 1 GiB y un cuarto de la memoria física informada por [GlobalMemoryStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex).

`13fdf8b`: al jugar sin perfil manual, se usa `javaOptions.ram.recommended` o, si falta o es nulo, 4096/3072/2048 MiB para equipos con al menos 8/6/menos de 6 GiB respectivamente (`bb83228`, `uibinder.js:291` y `configmanager.js`, `resolveSelectedRAM`). Se igualan `-Xms` y `-Xmx` sin guardar un perfil. Se respeta el mínimo del servidor (al menos 512 MiB) y el límite del equipo; si no caben, se detiene la preparación. Sin medición física, incluido fuera de Windows, el modo automático sigue delegando en la JVM.

- **Pruebas:** Rust comprobó umbrales, prioridad manual, reserva, mínimo incompatible y el plan NeoForge con 4096/4096 MiB recomendados frente a 2048/4096 manuales. WebView2 `info` con sufijo `-heap-3fbf9b4` mostró el mínimo de 1024 MiB sin inventar una recomendación en el segundo servidor y verificó persistencia y retorno a automático tras reiniciar. No se inició Minecraft.

- **WebView2:** el modo `info` rechazó inicial > máxima sin alterar el TOML; guardó 2048/3072 MiB en el servidor principal y 1024/2048 MiB en el secundario. Cambiar de servidor descartó un borrador. Tras reiniciar, volver a automático eliminó solo la preferencia del secundario. Evidencia local: `.atl/arcade-heap-comparison/webview-java.{png,json}`. Se repite como el modo `info` anterior, usando un perfil nuevo.
- **Java real:** la prueba `launches_java_with_the_configured_heap` (con `MCSQUAD_TEST_JAVA` y `--ignored`) verificó los tamaños inicial y máximo de HotSpot en el proceso y la eliminación del archivo temporal de argumentos. El plan NeoForge con fixture también verificó que los flags preceden a la clase principal y se omiten cuando no hay personalización. No se abrió Minecraft ni se usaron cuentas.

## Selector nativo de Java

`5097b9e`: el botón «Elegir ejecutable» usa el diálogo nativo de Windows. El renderer muestra el modo elegido y la versión mayor, no la ruta; el control se guarda al confirmar, a diferencia del borrador de RAM. El estado automático se restaura por servidor. La validación no garantiza la autenticidad del binario: se debe elegir una instalación de Java de confianza.

El recorrido `node tests/arcade-p4-visual.mjs .atl/arcade-picker-comparison -java-picker2 picker` verificó el diálogo real con un perfil sintético: cancelar o elegir Java 25 conservó el TOML, elegir `javaw.exe` de Java 21 guardó su `java.exe` local, y al reiniciar se conservó la elección hasta volver a automático. La prueba controla solo el diálogo con título y PID de la aplicación QA. Navegación con foco de vuelta a Ajustes y cierre normal en ambos arranques. Evidencia local en `.atl/arcade-picker-comparison/webview-picker.{png,json}`. Usar un identificador nuevo al repetir. No se ejecutó un juego ni los binarios sintéticos.

## Directorio de datos en Windows

`f8418d0`: en **Ajustes → Launcher**, el diálogo nativo guarda la selección al confirmar, sin esperar a «Hecho». La interfaz recibe el nombre de la carpeta, no la ruta completa. El destino debe ser una carpeta vacía y escribible de un disco fijo local, sin puntos de reanálisis en la ruta, o una carpeta inicializada por este selector con el archivo vacío `.mcsquad-game`. El cambio no copia ni elimina archivos. Volver a la carpeta predeterminada retira `launcher.data_directory` del TOML.

`Layout` dirige `common` e `instances` al destino. La caché de catálogo, las cuentas, los ajustes y Java administrado permanecen en el perfil del launcher. A diferencia del texto original de `bb83228:app/assets/lang/en_US.toml:86`, el selector no cambia la ubicación de Java. Un directorio nuevo no contiene los mundos ni los mods locales del anterior; al volver a elegir el anterior se recupera el acceso a sus archivos.

Prueba `picker` de `tests/arcade-p4-visual.mjs` con un sufijo nuevo y el build visual correspondiente: cancelar y elegir un directorio ajeno ocupado no cambiaron el TOML; una carpeta vacía se conservó al reiniciar y el restablecimiento retiró la preferencia. WebView2 a 980 × 552 y 125 %: panel `(214, 22, 766, 530)` CSS sin desbordamiento del documento. Rust verificó la reserva de partida, el cambio de raíz, la reutilización y la conservación de archivos sintéticos. No se inició Minecraft.

## Enlaces externos

`026282f`: los cinco destinos del pie coinciden con `_custom.toml` del original autorizado (`bb83228`); «Acerca de» enlaza al repositorio actual y a sus issues. La interfaz envía un identificador tipado al opener nativo, no una URL, sin ampliar permisos del WebView.

- `node tests/arcade-p4-visual.mjs .atl/arcade-links-comparison -links1 info`: WebView2 verificó los enlaces de «Acerca de», rechazó un identificador desconocido y conservó el panel de 766 × 530 CSS.
- La fixture `tests/arcade-port/access-check.html` verificó los cinco enlaces del pie, el despacho simulado y el aviso al fallar. No se abrió el navegador predeterminado ni se validó disponibilidad de los destinos.

## Preparación NeoForge con el catálogo real

- En Windows, con `MCSQUAD_TEST_JAVA` apuntando a HotSpot 21: `cargo test --manifest-path src-tauri/Cargo.toml --locked --bin mcsquad-launcher neoforge_dry_run_uses_the_selected_servers_java_settings -- --ignored --nocapture`.
- La primera ejecución completa leyó 1.0.116 y falló en preparación, antes de Java. El error genérico no permite atribuir la causa. La prueba ahora muestra el error de preparación solo bajo `cfg(test)` y reutiliza su perfil bajo `src-tauri/target/neoforge-dry-run-cache`; ni lee ni escribe el perfil del usuario. El lanzamiento autenticado no se valida con esta prueba.
- La segunda ejecución ubicó el `NotFound` en la instalación de artefactos; la biblioteca Guava siguiente tenía una ruta de 282 caracteres. Una regresión local devolvió Win32 3 antes de la corrección y pasó con `3fd55a3`. La reejecución con la misma caché pasó con HotSpot 21: 82 entradas de classpath, 8 de módulos, 98 mods, RAM 2048/4096 MiB, G1 75/15 y limpieza del staging. Se usó `--dry-run`, no se inició el juego.

## Perfil JVM G1 por servidor

`afdc655`: la pestaña Java ofrece modo automático o G1, pausa objetivo (1–1000 ms) y reserva (1–50 %). Solo Rust genera `-XX:+UseG1GC`, `-XX:MaxGCPauseMillis` y `-XX:G1ReservePercent` antes de la clase principal. Son límites de la interfaz, no límites generales de HotSpot ni una recomendación para todos los equipos. La pausa es un objetivo, no una garantía. [Manual de Java 21](https://docs.oracle.com/en/java/javase/21/docs/specs/man/java.html), [guía de ajuste G1 en Java 25](https://docs.oracle.com/en/java/javase/25/gctuning/garbage-first-garbage-collector-tuning.html). El perfil explícito requiere metadata de HotSpot (21 o posterior). Si un manifiesto habilita otro recolector o deshabilita G1, Jugar devuelve un error claro en vez de quitar sus argumentos. No se porta el campo libre ni se habilitan flags experimentales.

- **WebView2, Windows:** el modo `info` rechazó 0 ms sin escribir. Guardó 65 ms/15 % y 90 ms/10 % en servidores distintos; cambiar de servidor descartó el borrador, y el reinicio conservó el perfil activo. Volver a automático retiró solo ese perfil. Evidencia local en `.atl/arcade-g1-comparison/`; repetir con un build visual que use un sufijo de QA nuevo.
- **Java real:** con `MCSQUAD_TEST_JAVA`, `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib launches_java_with_the_configured_heap_and_g1 -- --ignored` pasó con Temurin 21 y 25. Una clase sintética verificó G1 activo, 75 ms, 15 % y heap 512/768 MiB mediante HotSpot; el archivo temporal se eliminó. No hubo prueba de FPS/latencia ni juego autenticado.

### Ajuste de marco y fatal de catálogo

En `ab65838`, el marco usa el estado real de Windows para alternar Maximizar/Restaurar, incluso después de cambiar el estado fuera del launcher. `tests/arcade-frame-window.ps1` pasó ambas acciones, minimizar y cerrar. En `81a35ac`, el fatal de catálogo quedó en `(340, 138.125, 300, 297.75)` frente a `(340, 138, 300, 298)` de Electron; Cerrar quedó en `(462, 401.275, 56, 19.6)` frente a `(461.837, 401, 56.313, 20)`. La suite `errors` exige ahora una tolerancia de 1 px CSS por coordenada y sigue comprobando el texto y el cierre por teclado. No se cambió el fondo ni la tipografía.

## Estado del servidor en Windows

- `d8c5f98`: el inicio con IPC consulta solo la dirección del servidor activo del catálogo. Rust usa [Minecraft Server List Ping](https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping), sin login, y devuelve solo los conteos. Se rechazan destinos locales y la consulta expira en 5 s. Arcade consulta al cambiar de servidor y cada cinco minutos si está visible; descarta respuestas de una selección anterior.
- En TCP de prueba se verificaron el saludo y la petición, una respuesta fragmentada con `0/20`, el descarte de muestras de jugadores y el rechazo de paquetes inválidos. La regresión `tests/arcade-port/access-check.html` pasó en Chrome con IPC simulado. WebView2 verificó «Sin conexión» / `--`, rechazo de un ID obsoleto, persistencia y foco del selector. Para repetir, usar el build `visual.conf.json`, un perfil aislado y `node tests/arcade-p4-visual.mjs <salida> <sufijo> server`; reutilizar `electron-server.json` en la salida y hacer corresponder el sufijo con el identificador del build.
- `7527b73`: prueba local con un perfil nuevo, sin catálogo sembrado. El launcher descargó Nebula 1.0.116 y WebView2 mostró «En línea» con un conteo válido de AxiosMC-1.21.1. Solo se sembraron metadatos de cuenta sintéticos para mostrar Inicio; no hubo OAuth ni conexión de juego. No guardar conteos transitorios como referencia.
- Para repetir la prueba real, generar el build `visual.conf.json` con un sufijo nuevo en el identificador de QA (sin cambiar el nombre del binario). Ejecutar `node tests/arcade-p4-visual.mjs <salida> <sufijo> status-live` con el mismo sufijo. Es optativa porque depende de Nebula y de la disponibilidad de AxiosMC. Esa prueba cubrió una IP con puerto explícito, no un dominio con SRV.

### Resolución SRV

`518394f`: para el estado del servidor de catálogo, no para Jugar. Referencia funcional: `bb83228:app/assets/js/serverstatus.js`. Se usa [Hickory Resolver 0.26.4](https://docs.rs/hickory-resolver/0.26.4/hickory_resolver/) con los DNS del sistema para evitar un analizador propio o código nativo específico por plataforma. Versiones bloqueadas y avisos en `src-tauri/third-party/dns/`.

- Las IP omiten SRV. Para nombres se consulta `_minecraft._tcp` incluso si el catálogo fija puerto. Se conserva la dirección y puerto originales en el saludo de Minecraft. Se intenta primero la prioridad menor y, en empate, el peso mayor, como en la referencia.
- Si no hay registros utilizables o la consulta excede 1,5 segundos se usa el destino configurado. Un destino raíz explícito indica servicio no disponible. Se filtran las IP no públicas antes de conectar y se conserva el límite global de cinco segundos.
- `cargo test --locked --lib server_status`: 6 pasadas, incluidas ordenación, retirada, omisión para IP, cambio de destino, conteos y respuesta fragmentada. En una copia de QA con el resolvedor apuntando a un puerto efímero local, la consulta UDP por `_minecraft._tcp.play.example.` obtuvo `node.example.:25566` en lugar del puerto configurado 25565. El servidor simulado no se distribuye. La prueba no establece una sesión de juego.

## Icono del servidor en Windows

`90e0ef3`: con un perfil nuevo, `status-live` verificó que WebView2 decodifica la imagen servida por Nebula para AxiosMC tanto en el cartucho de Inicio como en el selector. La suite `server` pasó con el sello local en el catálogo de prueba y no cambió su geometría, selección ni foco. `access-check.html` también verificó fallback cuando falla una carga. El recurso remoto no se empaqueta; no es la skin de la cuenta.

## Repetir

```powershell
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/visual.conf.json
node tests/arcade-p4-visual.mjs .atl/arcade-p4-comparison
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/frame.conf.json
& tests/arcade-frame-drag.ps1 -Exe src-tauri/target/debug/mcsquad-arcade-frame-qa.exe
```

El comparador requiere un perfil QA nuevo y el puerto local 8451 libre. La pasada general cubre Inicio, Servidores, Acceso, Intro y Fatal; el modo `workspace` cubre Cuenta, Ajustes y Mods. Para la referencia, usar el ejecutable Electron de la copia de consulta con `tests/arcade-reference.cjs <copia> <salida> <p4|signed-out|intro>`, un modo por proceso. El arrastre no envía eventos si cambia el foco fuera de la ventana de QA.
