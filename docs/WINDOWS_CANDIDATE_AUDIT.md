# Bloque 8 · Optimización y auditoría del candidato Windows

Base `a571311`. Candidato: `f38c410` (arranque) y `506b3d6` (aviso de Tauri JS). Compilaciones desde exportaciones de Git: no incorporan los borradores locales P4. No se modificaron las dependencias, la composición de Arcade, los contratos IPC, la identidad de producción ni el flujo del actualizador.

## Mediciones

Para evaluar la migración (no solo este cambio), ver la [comparación directa Electron v1.1.12 → Tauri](WINDOWS_STARTUP_COMPARISON.md).

Windows 11 Pro x64, compilación 26300, Ryzen 7 5700X, 31,9 GiB y WebView2 159.0.4402.78. Build nativo optimizado con `--locked`, frontend normal, perfiles QA separados, catálogo saneado sembrado, proxy local que rechaza la conexión, sin cuenta, intro omitida y movimiento reducido. No se fija el sorteo del fondo. Seis aperturas por build (la primera con perfil nuevo; las otras cinco en el mismo perfil). No se vació la caché del sistema operativo.

| Métrica | Base | Candidato |
|---|---:|---:|
| Primera apertura con perfil nuevo (ms, una muestra) | 2709 | 4279 |
| Reaperturas hasta Microsoft visible y habilitado (ms) | 2400, 2453, 2445, 2464, 2399 | 2391, 2401, 2408, 2399, 2406 |
| Mediana de reaperturas (ms) | 2445 | 2401 |
| Retraso entre las solicitudes del módulo Arcade y del puente IPC (ms, seis muestras) | 11–14 | 0–1 |
| Mediana de memoria privada / working set agregado (MiB, cinco reaperturas) | 207,5 / 366,2 | 207,9 / 368,0 |

El arranque sigue esperando la misma política de catálogo. Se eliminó la espera en cascada entre los módulos, no se demuestra una mejora global de arranque ni de memoria. Una muestra de perfil nuevo no permite concluir una regresión reproducible. El working set suma páginas compartidas más de una vez; no equivale al PSS del baseline Linux de F0.

**Reproducir:** compilar con frontend normal y una configuración QA cuyo identificador sea `com.mcsquad.arcade-visual-qa-SUFIJO` y `mainBinaryName` sea `mcsquad-arcade-visual-qa`. El arnés busca el PE en `src-tauri/target/debug/` aunque el PE medido debe proceder del build optimizado. Ejecutar `node tests/arcade-p4-visual.mjs RUTA_EVIDENCIA -SUFIJO performance`. Usar sufijos nuevos y no correr builds en paralelo. La detección sondea CDP cada 60 ms; unos dos segundos después se mide el launcher y sus descendientes (siete procesos en estas muestras).

**Tamaño:** NSIS x64 local, por usuario y sin firma de producción: **18 895 065 bytes** (SHA-256 `0a9cf20a550a8c74576a3c9ae7d4c63bbd313dacd462ff2bc90e505cb903b705`). F0 registró 139 467 076 bytes para v1.1.12 Windows x64; no igualar esos tamaños a la huella instalada ni atribuir la diferencia al cambio de arranque. El `dist` candidato contiene 37 fondos JPG y ninguna sourcemap. El módulo del visor 3D sigue diferido.

Para copiar ese mismo paquete a otro equipo de pruebas, consultar la [entrega local de QA](WINDOWS_RELEASE.md#instalador-local-de-qa).

**Reparación local:** `9938bb1` mide el reemplazo de un archivo sintético truncado de 16 MiB, incluyendo lectura de comprobación, escritura temporal, verificación y publicación atómica. Se validaron los bytes resultantes en las seis pasadas: 100,0; 98,8; 88,1; 88,6; 84,2; 95,2 ms. Mediana de las últimas cinco: **88,6 ms**. No mide descarga ni reparación de un pack completo. Repetir con `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib downloads::tests::measures_local_artifact_repair -- --ignored --exact --nocapture`.

## Resultado de auditoría

| Área | Resultado y límite |
|---|---|
| UX y QA | Acceso/teclado, cuatro temas y reinicio, Cuenta/Ajustes/Mods y persistencia pasaron en WebView2 a 980 × 552 CSS, 125 %. Se instaló el NSIS en una ruta propia con `/S /NS`, se repitió acceso/teclado ejecutando el PE instalado y se desinstaló en `finally`. Sigue vigente la evidencia de juego, OAuth, reparación real y actualización/recuperación de QA de los [bloques 6–7](PROGRESS.md#bloques-6-y-7--candidato-windows-instalación-y-actualización); no sustituye una firma de producción. |
| Versiones y avisos de seguridad | `npm ci` y `npm audit --json` sobre el lockfile, sin hallazgos. `cargo-audit 0.23.0`, base RustSec `bc59f0e1a3b483937cc168f612e1fee83e0216ec`, sin vulnerabilidades reportadas en el barrido. [chrono 0.4.46](https://rustsec.org/advisories/RUSTSEC-2026-0543.html), arrastrado por `oauth2 5.0.0`, figura sin mantenimiento y sin versión corregida; revisar la dependencia en un corte separado. Las otras alertas de mantenimiento (`zbus_names`/`zvariant`/`zvariant_derive`) aparecen en el lock, no en el grafo Windows filtrado; revisar en bloque 9. El barrido no es una certificación de seguridad. |
| Identidad y permisos | Búsqueda textual de identificadores heredados en fuentes y `dist`: solo el [aviso legal del indicador de espera](../tests/arcade-port/public/ARCADE_ASSET_NOTICES.txt). El PE de QA identifica MCSquad. Se mantiene la [CSP](https://v2.tauri.app/security/csp/) y la [capacidad](https://v2.tauri.app/security/capabilities/) explícita `main` para metadatos y ventana; no se añadieron permisos genéricos de archivos ni de apertura de enlaces. El escaneo textual no sustituye inspección de binarios y avisos del candidato final. |
| Licencias | El JS Tauri 2.13.0 ya lleva su opción MIT intacta en `dist`, además de los avisos existentes. El grafo Windows filtrado tiene 341 paquetes, incluidos los de build. `option-ext 0.2.0` llega a Tauri en tiempo de ejecución y usa MPL-2.0; CSSParser, sus macros, dtoa-short y selectors también figuran con MPL-2.0 en la ruta de compilación. Antes de distribuir, inventariar qué llega al instalador, entregar los avisos completos de dependencias nativas y acceso a la fuente cubierta según la [MPL](https://www.mozilla.org/en-US/MPL/2.0/FAQ/#q8). No sustituir por la licencia MIT del proyecto. |

Evidencia local: `.atl/b8-a571/{baseline-controlled.log,npm-audit.json,rustsec.json,cargo-windows.json}` y `.atl/b8-optimized/{optimized-performance.log,repair-performance.log,test-*.log,optimized-native.log,installed-files.log,installed-access.log,uninstall.log,final-rust.log,candidate-clippy.log}`. Las trazas permanecen locales; no publicar perfiles QA.

**Puerta de salida:** no aprobar publicación con los avisos nativos pendientes. La revisión del canal/key y el paquete firmado de producción, Linux/macOS y la autorización explícita siguen siendo pasos separados. GitHub Actions permaneció deshabilitado.

## Seguimiento de v2.0.0

- `30c2e43` añadió los avisos del grafo nativo Windows x64 como fichero instalado, enlaces a los paquetes fuente exactos (incluido MPL-2.0), la licencia MIT del proyecto y copias accesibles de los avisos del frontend. Se generó desde el lockfile y el grafo de compilación con `cargo-about 0.9.3`; se usaron textos originales de los paquetes o del upstream fijado cuando el informe devolvía plantillas de licencia genéricas.
- NSIS local aislado de **2.0.0**: se verificaron por hash siete textos instalados, se confirmó la versión del ejecutable y pasaron el acceso y teclado en WebView2; se desinstaló en `finally`. Evidencia: `.atl/first-production/installation/`. Falta repetir la comprobación sobre el NSIS firmado final. Este corte no certifica otros sistemas.
- Para regenerar al cambiar el lockfile:

  ```powershell
  cargo about generate --locked --fail --target x86_64-pc-windows-msvc --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml --config scripts/windows-licenses.toml --format json --output-file .atl/windows-licenses.json
  node scripts/windows-notices.mjs .atl/windows-licenses.json
  node scripts/windows-notices.mjs --check
  ```

  Revisar los cambios del inventario y de las atribuciones. El JSON original contiene rutas locales y no se versiona. El flujo de firma rechaza avisos que no correspondan al lockfile.
