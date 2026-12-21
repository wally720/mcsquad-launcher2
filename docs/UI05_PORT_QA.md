# UI-05 · Demostración del Inicio original

**P2 demuestra el port aislado; no certifica paridad ni la ruta de producción.** El ejecutable Tauri de QA usa el marcado Arcade, la cascada y los recursos de `bb83228` con [procedencia documentada](PROGRESS.md#p0p1--autorización-del-titular-y-primer-arranque-nativo) y datos simulados. No usa IPC en la vista ni conecta cuenta, catálogo, servidor o Minecraft. `0/20` y «En línea» son valores del fixture, no consultas.

| Zona | Electron v1.1.12 → Tauri/WebView2 |
|---|---|
| Marco | Misma franja disponible de 22 px CSS; controles propios del marco de QA inactivos. El marco original heredado queda fuera. |
| Marquesina y escena | Mismo sello, fondo 0, paleta Overworld, navegación y pie con sus cinco SVG. Se señala `QA` en vez de la versión de Electron. La fuente alternativa cambia pesos y saltos; no se incluyeron los TTF de terceros. |
| Cartucho y P1 | Mismos datos de descripción, Minecraft 1.21.1, pack 5.1 y ArcadeQA. Sello de respaldo y `?` original en vez de imágenes remotas rotas; no se envía UUID ni se consume el icono de Nebula. |
| Jugar | Electron `(22,420,936,84)` CSS; port `(21,6; 420; 936,8; 84)` CSS, vía límites de accesibilidad en píxeles físicos. Desviación máxima 0,8 px; se desactiva sin servidor. |
| Pie y sesión | Pie en el borde inferior, sin barras de scroll visibles. Sin sesión se oculta Inicio completo, incluido el pie. El mensaje de QA no acredita el acceso que se porta en P4. |
| Movimiento y foco | Se capturaron arranques separados con movimiento normal y reducido; la entrada Anime.js se omite en reducido, y el CSS conserva su composición estática. La referencia de Electron cambió la preferencia después del arranque, por lo que no prueba la entrada reducida desde cero. Tab llegó a Tema, Enter lo abrió y enfocó Overworld, y Escape devolvió el foco; ambos modos. |

Prueba Windows a 980 × 552 CSS y 125 % (PNG 1225 × 690). Se validaron los tres estados en ambos modos mediante la ventana nativa y su árbol de accesibilidad; se revisaron las seis capturas y los dos PNG de referencia existentes, sin repetir Electron. No se observó un fallo de inicialización en los recorridos probados. No se inspeccionó la consola de WebView2 en esta pasada. No se cambió la preferencia de movimiento de Windows: solo se aplicó al proceso de QA.

## Repetir en Windows

Desde la raíz del repositorio, con la pantalla al 125 %:

```powershell
# Una ventana para ver el Inicio portado:
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/tauri.conf.json
& .\src-tauri\target\debug\mcsquad-arcade-port-qa.exe

# Comparación de tres estados y dos preferencias:
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/tauri.conf.json --config tests/arcade-port/states.conf.json
pwsh -NoProfile -File tests/arcade-port-window.ps1 -Output .atl/arcade-port-evidence
```

Cerrar la ventana individual antes de ejecutar la comparación. El script captura únicamente ventanas de su propio proceso; requiere poder enfocar una de QA para enviar Tab/Enter/Escape y se niega a enviarlos si otra ventana está delante. La compilación puede normalizar declaraciones vacías en `src-tauri/Cargo.toml`; no forman parte del port. La variante de tres ventanas puede dejar el proceso de QA vivo tras cerrarlas; el script termina solo ese proceso, no prueba el cierre del launcher de producción.

Evidencia local (no incluida en Git): `.atl/arcade-port-evidence/{electron,ready,unavailable,signed-out}-{no-preference,reduce}.png`. No se subieron capturas, credenciales ni perfiles. La siguiente prueba es la integración P3 y el arranque real de NeoForge desde el punto de entrada integrado; el backend y la compilación normal siguen intactos.
