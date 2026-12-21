# UI-05 · Comparación visual en Windows

**La pantalla autenticada aún no tiene paridad visual con v1.1.12.** El primer corte de composición ya recupera la proporción entre partida y cuenta y la franja de **Jugar** a ancho completo, sin añadir recursos con licencia pendiente.

## Condiciones

- Original: fuentes de v1.1.12, commit `bb83228`, con plantilla, CSS, recursos y renderer de Arcade de esa revisión. Se ejecutó la capa de animación de su lockfile (`animejs` 4.5.0, integridad comprobada).
- Cliente nuevo: HTML, CSS y controles de cuenta publicados en `1d0f033`; no se incluyeron los cambios locales del selector de servidor.
- Windows, Edge `159.0.4402.72`, viewport 980 × 552 CSS px, escala 1 y pantalla emulada de 1920 × 1080. Tema Overworld Daybreak, español y los mismos datos sintéticos de partida, Minecraft 1.21.1, pack 5.1 y cuenta `ArcadeQA`. En el original se fijó el fondo `0.jpg`, en lugar de escogerlo aleatoriamente.
- Ambos renderers se ejecutaron en el mismo navegador con IPC/datos simulados. Se omitió la pantalla transitoria de arranque y se capturó sólo Arcade, con una muestra inicial y otra estable; se repitió con `prefers-reduced-motion: reduce`. No se usaron credenciales, servicios de avatar, ni se lanzó Minecraft. Esta prueba aísla frontend: **no es una comparación del ejecutable Electron contra WebView2 ni de la duración de la intro completa**.

## Diferencias observadas

| Área | v1.1.12 | Cliente nuevo (`1d0f033`) |
|---|---|---|
| Composición | Cabecera a todo el ancho con marca, Inicio, Mods, Ajustes y Tema. La partida ocupa 735 × 310 px; la cuenta, 190 × 310 px. | Cabecera centrada dentro de la tarjeta general, Inicio y Tema. «Launcher listo» permanece visible. Partida y cuenta miden 384 × 284 px cada una. Aparece una barra de desplazamiento vertical a 980 × 552. |
| **Jugar** | Franja propia de 936 × 84 px en `(22, 420)`, debajo de las dos tarjetas; incluye icono y texto de disponibilidad. | Botón de 346 × 54 px en `(110, 392)`, dentro de la tarjeta de partida. |
| Marca, fondo y cuenta | Sello, fondo texturizado, tarjeta clara, navegación de colores y marco para avatar; pie con enlaces. | Marca tipográfica, cuadrícula con gradiente oscuro, paneles oscuros y cuenta como selector. No hay avatar ni enlaces en el pie. El avatar remoto no se evaluó. |
| Tipografía | Avenir Medium y Book cargadas. Título de servidor de 24,5 px, transformado a mayúsculas. | `system-ui`, título de 18,72 px en caja mixta. El nombre de la partida ocupa menos espacio visual y pierde jerarquía. |
| Entrada y movimiento reducido | A 135 ms, la opacidad de la cabecera era `0,7193` con movimiento normal. Con reducción de movimiento era `1` a 139 ms. El renderer también secuencia entradas de tarjeta y controles. | Opacidad `1` en ambas muestras iniciales (141 y 137 ms); no se observó transición de entrada. El PNG estable es idéntico en ambas preferencias. |

## Evidencia

Se verificó que los componentes medidos fueran visibles, que la pantalla de arranque no tapara Arcade y que coincidieran el viewport y los datos sintéticos. Los PNG y `metrics.json` quedan **sólo en el equipo de QA**, en `%LOCALAPPDATA%\Temp\opencode\arcade-visual-1d0f033`; no se subieron capturas con arte original.

| Captura estable a movimiento normal | SHA-256 |
|---|---|
| `legacy-no-preference-stable.png` | `e29928e06f0f62f54023d6ee2d7516c80ede5fe176134885e75f29e2312ddf23` |
| `modern-no-preference-stable.png` | `eb441e5cdfe7ac4e8d3f62312ef557b178c9deaf530213d6d791db3fed2f2d11` |

## Segunda medición: composición

Mismo escenario en Windows; se probó la revisión preparada para commit, sin los cambios locales del selector. Las medidas están en píxeles CSS; el origen es la esquina superior izquierda del viewport.

| Región | v1.1.12 | Antes (`1d0f033`) | Corrección |
|---|---|---|---|
| Partida | 735 × 310 en `(22, 99)` | 384 × 284 en `(91, 181)` | 739 × 254 en `(22, 99)` |
| Cuenta | 190 × 310 en `(768, 99)` | 384 × 284 en `(491, 181)` | 185 × 254 en `(773, 99)` |
| **Jugar** | 936 × 84 en `(22, 420)` | 346 × 54 en `(110, 392)` | 936 × 84 en `(22, 365)` |

Se comprobó ausencia de desbordamiento a 980 × 552, también con movimiento reducido. El botón conserva su ID y su controlador; la prueba de cuentas en Edge pasó con IPC simulado. La franja queda 55 px más arriba que en el original: todavía no se recuperó la altura de las tarjetas. La captura estable de la corrección quedó en `composition/modern-no-preference-stable.png` en el directorio local anterior (SHA-256 `71ea7d3f3b5412c0dd68a8c438e20cb3e34c47923caa48be8882da009e56dd9e`).

## Tercera medición: altura y tipografía

**Jugar coincide con la posición y el tamaño de v1.1.12.** En Edge `159.0.4402.72`, a 980 × 552 y escala 1, el índice sin el selector local dio las mismas medidas con movimiento normal y reducido:

| Región o elemento | Medida |
|---|---|
| Partida | 739 × 309 px en `(22, 99)` |
| Cuenta | 185 × 309 px en `(773, 99)` |
| **Jugar** | 936 × 84 px en `(22, 420)`; texto de 22 px |
| Título de partida | 24 px, mayúsculas, `system-ui` (original: Avenir Medium, 24,5 px) |

El área cliente y la de desplazamiento midieron 980 × 552 px; los controles de cuenta no desbordaron. La primera medición del ajuste había dado 1 px de exceso vertical y una barra que quitaba 15 px de ancho; se corrigió compactando el pie, sin ocultar el desbordamiento. `height-type/metrics.json` y los PNG se guardaron en el directorio local de evidencia; la captura estable del cliente nuevo tiene SHA-256 `2acfc5900d4c7b775c7fcc0d86e329f6f98db589289f8227bcb255337bbe7b6b` en ambas preferencias.

## Cuarta medición: entrada de Arcade

**La entrada se omite con movimiento reducido y Jugar no se desplaza.** La cabecera y las tarjetas entran de forma escalonada; Jugar y el pie sólo cambian de opacidad. La animación está hecha en CSS, sin añadir dependencias ni modificar los controles.

| Preferencia en Edge para Windows | Opacidad de cabecera al inicio | Animaciones activas al inicio | Rectángulo de Jugar durante la entrada |
|---|---|---|---|
| Normal | 0,679 a 140 ms | 5 | `(22, 420, 936, 84)` en 44 muestras |
| Reducida | 1 a 136 ms | 0 | `(22, 420, 936, 84)` en 44 muestras |

El comparador leyó el índice sin el selector local (`ARCADE_REF=INDEX`, `ARCADE_HEIGHT=1`, `ARCADE_ENTRANCE=1`). Midió Jugar cuadro a cuadro durante los primeros 700 ms, a 980 × 552. No se detectó desbordamiento en el estado estable y ambos PNG finales coinciden con el corte anterior. `entrance/metrics.json` y las capturas quedan en el directorio local de evidencia.

## Quinta medición: ventanas nativas de Windows

**Jugar conserva casi exactamente la geometría original, pero la entrada visible todavía difiere.** A 980 × 552 CSS px y escala nativa **1,25**, la mayor diferencia del rectángulo estable fue 0,4 px CSS. En el original quedó un fundido de la pantalla aun con movimiento reducido; Tauri mostró Arcade inmediatamente con esa preferencia.

- Original: fuentes sin cambios de `bb83228` (v1.1.12), ejecutadas en Electron 45.5.0, Chromium `156.0.8078.109`. Se usó el modo de desarrollo y se desactivó el prólogo para medir el acceso directo a Arcade.
- Tauri: compilación local de depuración de `39d2761`, sin empaquetar, con identidad aislada de QA y WebView2 `159.0.4402.72`. Ambos clientes usaron perfiles sintéticos en disco; no se simuló IPC, no se usaron credenciales reales ni se pulsó Jugar.
- La captura se conectó a la ventana visible y se comprobó el área cliente del documento. Fue necesario ajustar el tamaño de contenido de Electron para llegar a 980 × 552 sin emular el viewport. Sólo se emuló la preferencia de movimiento. Se registraron la animación de cabecera antes y después de aparecer la pantalla y el rectángulo de Jugar en cada cuadro visible.

| Cliente y preferencia | Cuadros visibles | Entrada observada | Jugar `(x, y, ancho, alto)` |
|---|---:|---|---|
| Electron, normal | 107 | Cabecera animada en 21 muestras antes de mostrarse Arcade; fundido de la pantalla visible durante unos 984 ms. | `(22, 420, 936, 84)`, sin cambios |
| Electron, reducida | 108 | Cabecera sin animación; el fundido de la pantalla siguió activo durante unos 984 ms. | `(22, 420, 936, 84)`, sin cambios |
| Tauri, normal | 99 | Cabecera animada en 16 muestras ya visibles. El contenedor no cambia de opacidad. | `(21,8; 419,8; 936,4; 84)`, sin cambios |
| Tauri, reducida | 104 | Cabecera y contenedor visibles de inmediato, sin transición observada. | `(21,8; 419,8; 936,4; 84)`, sin cambios |

El script `measure.cjs`, los cuatro registros JSON cuadro a cuadro y los PNG estables quedan sólo en `%LOCALAPPDATA%\Temp\opencode\arcade-native-39d2761` (registros y capturas en `evidence/`). Esta medición no cubre el prólogo, la fidelidad de fuente y arte, ni una instalación candidata. Se mantiene la omisión total de animación en Tauri con movimiento reducido; no se agrega el fundido residual del original. El [inventario UI-05](UI05_ASSET_INVENTORY.md) sigue delimitando los recursos pendientes de permiso.

## Criterios visuales para la marquesina, el cartucho y Jugar

**Ninguna de las tres zonas pasa todavía el corte visual.** El rectángulo de Jugar ya está verificado; eso no demuestra que el botón tenga el mismo peso visual. El objetivo de este corte es recuperar la jerarquía de la v1.1.12 sin importar arte ni fuentes sin permiso.

| Zona | Brecha observada en las capturas nativas | Aceptar cuando se vea en la pantalla completa |
|---|---|---|
| Marquesina | En v1.1.12, la franja crema ocupa todo el ancho y agrupa marca, navegación y tema. En Tauri, una caja oscura con borde fino deja Inicio y Tema visualmente separados. | Franja clara y continua de borde a borde, debajo de la barra de ventana y con contraste respecto de la escena. Marca a la izquierda, navegación agrupada en el centro y Tema a la derecha; la pestaña activa se distingue por relleno y tratamiento de borde, no sólo por el texto. No añadir pestañas inertes para imitar la captura. |
| Cartucho | El original separa la banda superior, el marco y la superficie interior; la imagen enmarcada y los datos forman un bloque. Tauri muestra texto arriba sobre un solo panel oscuro. | Se distinguen una banda superior de contexto, un marco exterior y una superficie clara interior. La zona de imagen está enmarcada a la izquierda y alineada con el bloque de datos a la derecha. El nombre domina sobre descripción y versiones; la descripción larga de referencia se lee completa sin empujar Jugar. Un marcador gráfico propio permite evaluar la composición, no aprobar el icono final. |
| **Jugar** | El original combina verde vivo, brillo diagonal, marco, icono y texto de disponibilidad. En Tauri hay un relleno menta plano y un rótulo. | En estado listo, el botón sigue siendo la primera acción visible: verde dominante, brillo diagonal y borde diferenciado; icono triangular y texto principal/secundario agrupados al centro. La leyenda de disponibilidad sólo aparece si se puede jugar. Al deshabilitarlo, se distingue del estado listo; por teclado, el foco se ve sin alterar la geometría. |

**Control de la línea base.** Se revisaron `electron-no-preference-stable.png` y `tauri-no-preference-stable.png`, ambos de **1225 × 690 píxeles físicos** (980 × 552 CSS px a escala 1,25). Tres puntos de fondo equivalentes en el PNG —marquesina `(360, 55)`, banda del cartucho `(60, 150)` e interior `(750, 465)`— dan `#FFEFBB`, `#F1EACF` y `#F7F4DA` en el original; los tres dan `#101923` en Tauri. En Jugar `(250, 555)`, el original da `#7CDD43` y Tauri `#91E6C4`. Son muestras de la brecha, no colores obligatorios ni una prueba de contraste.

**Cómo revisar el siguiente corte.** Comparar capturas nativas estables de pantalla completa, con el mismo viewport, escala, tema Overworld, servidor, idioma y perfil sintético. Marcar cada zona por separado como cumplida o pendiente y citar el PNG que lo demuestra. Verificar además el foco y el estado no disponible de Jugar, y que su rectángulo siga en torno a `(22, 420, 936, 84)` sin desplazamiento durante la entrada ni desbordamiento a 980 × 552. Guardar también un registro con movimiento reducido. Una coincidencia geométrica no compensa un criterio visual pendiente.

El siguiente corte empieza por estas tres zonas. El panel del jugador, el prólogo, la navegación restante y la fidelidad de los recursos siguen abiertos incluso si las tres pasan. El selector se valida por separado y este corte no cambia `launch_game`.
