# Plan de migración

**Estado:** el [port original P0–P4](ARCADE_ROADMAP.md) según ADR-007 ya funciona como entrada normal de Windows (`e9a64ed`). Los bloques 6–7 dejaron evidencia instalada y de actualización firmada en QA. El bloque 8 dejó la [medición frente al original](WINDOWS_STARTUP_COMPARISON.md) y la [auditoría de Windows](WINDOWS_CANDIDATE_AUDIT.md); siguen abiertos los avisos nativos para distribuir y el diagnóstico de la primera apertura. El bloque 9 corresponde a Linux y macOS.

- [ ] F0 Caracterización: fijar SHAs y versiones reales; inventario de pantallas/funciones, distribución real saneada, comandos Java redactados, baseline visual/rendimiento, licencias. Cierre: matriz completa con referencias y fixtures.
- [ ] F1 Tauri/Vite+: prueba vertical con pantalla original, IPC real, build reproducible. Cierre: aplicación ejecutable sin Electron y comparación visual.
- [ ] F2 Núcleo: contratos de distribución, caché, rutas, configuración, instancias. Cierre: fixtures comparados con comportamiento original, incluidos errores.
- [ ] F3 Descargas/reparación/Java: hashes, assets, Maven, extracción segura, recuperación, detección y descarga Java. Cierre: instalación limpia y reparación verificadas.
- [ ] F4 Lanzamiento: argumentos, reglas SO, classpath, NeoForge, módulos opcionales, logs, salida/cancelación. Cierre: lanzamiento real y comparación semántica de comandos; validar catálogo vigente y objetivo 26.4.1/Java 25 si aplicable.
- [ ] F5 Auth y complementos: Microsoft/Xbox/Minecraft, cuentas, skins, mods, ajustes, estado servidores, Discord. Cierre: paridad con casos positivos y negativos; auth real con autorización.
- [ ] F6 Distribución: instaladores Windows/Linux/macOS x64/ARM, firma, actualización, primera instalación manual independiente de Electron y rollback entre versiones Rust. Cierre: paquetes candidatos verificados, sin publicación.
- [ ] F7 Certificación: QA integral, seguridad, licencias, rendimiento y matriz de paridad. Cierre: 100% funciones y pantallas inventariadas, cero regresiones críticas o visuales no aprobadas, cero pérdida de datos, sin Electron/Node/Helios en runtime. Aprobación explícita para release.

Calibrar esfuerzo con F2: horas reales, tokens disponibles, correcciones y pruebas; no extrapolar sin declarar supuestos. Actualizar PROGRESS.md y commits por bloque.

F6 incluye fuente única de versión, publicación por tag, manifiesto latest.json, firmas y pruebas de actualización completa entre versiones Rust. En Windows el rollback recupera código estable mediante una nueva versión firmada, no mediante una versión inferior ([ADR-009](DECISIONS.md#adr-009--recuperación-sin-bajar-de-versión-en-windows)). No implementar migración Electron ni deltas. Revisar avisos de terceros antes de publicar bajo MIT.

## Aceptación de Windows primero

La [matriz](PARITY_MATRIX.md) conserva todo el alcance. Los resultados históricos del prototipo, de un build QA o de otra plataforma solo cuentan para los casos que ya demuestran. Validar Linux y macOS después del candidato Windows; no quitar su soporte ni sus controles de CI.

| Orden | Trabajo abierto en Windows | Evidencia para cerrar |
|---|---|---|
| 1 · P4/F1 | Completar recorridos originales, pestañas y ajustes, idioma/recursos, temas y movimiento reducido. Mantener los bloques excluidos fuera del producto. | Comparación nativa de cada pantalla y sus errores, teclado/foco, reapertura y persistencia; diferencias sin resolver registradas. |
| 2 · F2–F4 | Comprobar Nebula vigente, caché y reparación, Java efectivo, progreso/cancelación, y modos unido/desacoplado. Validar la variante 26.4.1/Java 25 si entra en el catálogo objetivo. | Instalación limpia en perfil aislado y sin modificar el catálogo; reparación selectiva, restauración offline, lanzamiento NeoForge desde el renderer candidato, cierre y temporales limpios. |
| 3 · F5 | Completar cuentas, Java/Ajustes, mods locales y shaderpacks; validar skins, estado de servidor, Discord y enlaces. | Pruebas positivas y negativas en el launcher candidato; verificar OAuth con cuenta QA autorizada, cancelación/renovación, cierre de la última cuenta y persistencia por servidor sin exponer identidad ni secretos. |
| 4 · F6 | Arcade predeterminado e instalador/actualizador Windows comprobados en QA. Faltan la firma y los canales de producción. | Verificar el candidato de distribución y sus canales, conservando la instalación manual y la recuperación sin pérdida ya ensayadas en QA. Sin migración Electron ni publicación no autorizada. |
| 5 · F7 | Revisar el candidato Windows, licencias, identidad y rendimiento. | Evidencia vigente por fila de la matriz, auditoría de bundle y dependencias, mediciones reproducibles y cero regresiones críticas. Una aprobación de publicación es independiente de la QA. |
