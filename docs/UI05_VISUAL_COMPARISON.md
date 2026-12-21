# UI-05 · Comparación visual en Windows

**La pantalla autenticada aún no tiene paridad visual con v1.1.12.** La primera corrección debe ser la composición: devolver a Arcade el ancho útil completo, recuperar la proporción entre partida y cuenta, y situar **Jugar** en una franja inferior independiente. No hace falta incorporar recursos con licencia pendiente para corregir esa geometría.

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

Orden recomendado: (1) restituir la distribución y la jerarquía tipográfica sin tocar `launch_game`; (2) reproducir la entrada respetando movimiento reducido; (3) repetir las capturas y revisar los recursos del [inventario UI-05](UI05_ASSET_INVENTORY.md) antes del cierre visual.
