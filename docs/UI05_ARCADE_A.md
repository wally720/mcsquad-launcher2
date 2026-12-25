# UI-05 · Entrega A: Inicio autenticado

**Composición reconstruida y comparada en ventana nativa; paridad gráfica abierta.** Electron v1.1.12 (`bb83228`, Electron 45.5.0) y Tauri (WebView2 159.0.4402.72) ejecutaron sus renderers y catálogos locales en Windows a 980 × 552 CSS, DPR 1,25, Overworld y español. Ambos usaron ArcadeQA, AxiosMC, Minecraft 1.21.1 y pack 5.1. Se fijó el fondo 0 en la referencia y se evitó OAuth real. Captura estable, no comparación de la intro.

| Zona | Resultado y diferencia abierta |
|---|---|
| Ventana y marquesina | Barra y controles conservados; franja crema de borde a borde con marca, Inicio activo y Tema. Sello provisional; original agrupa también Mods y Ajustes. No se añadieron destinos inertes. |
| Escena y cartucho | Recuperados banda, marco grueso, interior claro, imagen y bloque tipográfico. Descripción completa y selector en la banda; la fuente y el arte no coinciden con el original. «Estado sin consultar» no implica servidor en línea ni inventa jugadores. |
| P1 | Panel en (768, 99, 190, 310), retrato provisional y placa amarilla que abre gestión de cuenta; no es la skin del jugador. |
| Jugar | (22, 420, 936, 84) en ambos clientes. Verde con brillo diagonal, triángulo y leyenda sólo cuando está habilitado. El comando Rust de juego no cambió. |
| Pie y acceso | Pie azul en (0, 514, 980, 38), sin scroll ni acceso bajo la sesión. Enlaces con rótulos provisionales; apertura externa por verificar. Sin cuenta aparece la vista de acceso; con ID ausente se deshabilita Jugar. |
| Fondos y tipografía | Escena y arte SVG propios, Segoe UI en lugar de Avenir. En la captura original fuera de línea no cargaron la imagen del catálogo ni la skin. Estas diferencias no se aprueban como fidelidad final. |

## Reproducir

En Windows al 125 %, desde la raíz del repositorio. Exportar `bb83228` desde el checkout de referencia de solo lectura a una copia descartable bajo `src-tauri/target/`; ejecutar `npm ci` allí y, si no se instaló el binario fijado de Electron, ejecutar `node node_modules/electron/install.js` en esa copia. Requiere Node con WebSocket integrado.

```powershell
$out = Join-Path $PWD 'src-tauri/target/ui05-evidence'
$legacy = Join-Path $PWD 'src-tauri/target/ui05-reference/legacy'
$qa = 'com.mcsquad.arcade-a-qa-review'
& "$legacy/node_modules/electron/dist/electron.exe" "$PWD/tests/arcade-reference.cjs" $legacy $out
$config = '{"identifier":"' + $qa + '","mainBinaryName":"mcsquad-arcade-qa"}'
npm run tauri -- build --debug --no-bundle --config $config
pwsh -NoProfile -File tests/arcade-capture.ps1 -Output $out -Profile $qa
```

En repeticiones, usar un sufijo nuevo para el perfil Tauri; el script rechaza reutilizar uno existente. El build Tauri puede reescribir declaraciones equivalentes de features vacías en Cargo.toml: no forman parte del cambio. Los PNG y métricas quedan locales: `electron-*.png/json`, `ready-*.png/json`, `unavailable-*.png/json` y `signed-out-*.png/json`. No subir los PNG de referencia ni distribuir recursos heredados sin permiso.

**Inicio de B en `c005d10`:** WebView2 confirmó Tab desde el selector hacia P1 y Jugar, foco visible en Jugar, apertura/cierre del diálogo y retorno de foco. Cambió a un segundo servidor por IPC, actualizó la tarjeta y comprobó el ID escrito en `settings.toml`. La prueba Rust verifica que un ID ausente no escribe el archivo y que un cambio válido conserva los demás ajustes. Esto no acredita activación del diálogo con Enter o Escape.

**Siguiente:** completar B con OAuth autorizado, cancelación/recuperación nativa y lanzamiento real NeoForge en perfil aislado. C conserva las brechas de arte, tipografía, avatar, estado de servidor, destinos, persistencia y animaciones. No se publica ningún paquete.
