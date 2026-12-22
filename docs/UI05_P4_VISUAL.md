# P4 · Comparación visual Windows pendiente de paridad

**Inicio conserva sus cinco rectángulos principales y Acceso recuperó la composición sin sesión.** Servidores, Cuenta, Ajustes y Mods aún difieren del original. No sustituir la entrada normal con este resultado.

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
| Cuenta | El destino original del botón ocupa el espacio de Ajustes: barra lateral, tarjeta de Microsoft, avatar y acción de agregar. QA abre un diálogo de 213,7 × 220,4 px sobre Inicio. Son los destinos equivalentes del botón, no el mismo tipo de overlay. |
| Ajustes de Minecraft | Electron usa una pestaña de 766 × 530 px junto a la navegación lateral. QA usa un formulario modal de 401,7 × 350 px. Persisten controles y jerarquía distintos. |
| Mods | Electron coloca grupos requeridos y opcionales en paralelo, junto con servidor y mods adicionales. QA usa un diálogo vertical de 312,3 × 481,6 px. Se corrigió que el foco inicial saltara hasta los opcionales: ahora abre arriba (`scrollTop = 0`). Los nombres de módulos no se usaron como criterio visual. |
| Error de distribución | Solo se capturó el error forzado de WebView2 en este corte; no hay par comparable de Electron. El mensaje aparece fuera de preparación y tiene un botón de cierre. |

## Acceso · Segunda comparación

Con el perfil sin sesión y sin cuentas guardadas, el QA usa el mismo fondo propio, una atenuación del fondo y el botón de Microsoft con marca decorativa. No incorpora la plantilla ni las fuentes heredadas. El título vuelve a una sola línea; Segoe UI de sistema sigue siendo una alternativa a Avenir y no produce los mismos glifos.

| Rectángulo `(x, y, ancho, alto)` en CSS | Electron v1.1.12 | WebView2 QA |
|---|---|---|
| Vista de acceso | `(0, 22, 980, 530)` | `(0, 22, 980, 530)` |
| Título | `(333,44; 219,10; 313,11; 32,80)` | `(333,83; 219; 312,34; 33)` |
| Botón de Microsoft | `(361,99; 271,81; 256; 50)` | `(362; 272; 256; 50)` |

La prueba nativa de teclado, en un segundo arranque con una cuenta guardada sintética y ninguna seleccionada, confirmó foco visible al llegar a Microsoft con Tab, siguiente Tab a cuentas guardadas, Enter para abrir y enfocar la lista, y Escape para cerrar y devolver el foco al disparador. No abrió OAuth ni comparó visualmente la lista de cuentas o el estado «esperando navegador».

Evidencia local: `.atl/arcade-access-comparison/{electron,webview}-signed-out.{png,json}`. Para repetir solo Acceso, capturar `signed-out` con `tests/arcade-reference.cjs` en ese directorio y ejecutar `node tests/arcade-p4-visual.mjs .atl/arcade-access-comparison access` con el build visual y perfil QA nuevo.

## Repetir

```powershell
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/visual.conf.json
node tests/arcade-p4-visual.mjs .atl/arcade-p4-comparison
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/frame.conf.json
& tests/arcade-frame-drag.ps1 -Exe src-tauri/target/debug/mcsquad-arcade-frame-qa.exe
```

El comparador requiere un perfil QA nuevo y el puerto local 8451 libre; no sobreescribe un perfil existente. Para la referencia, usar el ejecutable Electron de la copia de consulta con `tests/arcade-reference.cjs <copia> <salida> <p4|signed-out|intro>`, un modo por proceso. El arrastre no envía eventos si cambia el foco fuera de la ventana de QA.
