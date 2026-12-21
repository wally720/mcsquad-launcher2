# Plan de migración

**Prioridad F0/F1 → UI-05:** [port del frontend original P0–P4](ARCADE_ROADMAP.md) según ADR-007. La [auditoría estática](FRONTEND_AUDIT.md) ya existe. Siguiente: acreditar los bloques prioritarios y montar Inicio original en Tauri con datos sintéticos, no seguir retocando el prototipo. La conexión real y prueba de lanzamiento vienen después de la demostración.

- [ ] F0 Caracterización: fijar SHAs y versiones reales; inventario de pantallas/funciones, distribución real saneada, comandos Java redactados, baseline visual/rendimiento, licencias. Cierre: matriz completa con referencias y fixtures.
- [ ] F1 Tauri/Vite+: prueba vertical con pantalla original, IPC real, build reproducible. Cierre: aplicación ejecutable sin Electron y comparación visual.
- [ ] F2 Núcleo: contratos de distribución, caché, rutas, configuración, instancias. Cierre: fixtures comparados con comportamiento original, incluidos errores.
- [ ] F3 Descargas/reparación/Java: hashes, assets, Maven, extracción segura, recuperación, detección y descarga Java. Cierre: instalación limpia y reparación verificadas.
- [ ] F4 Lanzamiento: argumentos, reglas SO, classpath, NeoForge, módulos opcionales, logs, salida/cancelación. Cierre: lanzamiento real y comparación semántica de comandos; validar catálogo vigente y objetivo 26.4.1/Java 25 si aplicable.
- [ ] F5 Auth y complementos: Microsoft/Xbox/Minecraft, cuentas, skins, mods, ajustes, estado servidores, Discord. Cierre: paridad con casos positivos y negativos; auth real con autorización.
- [ ] F6 Distribución: instaladores Windows/Linux/macOS x64/ARM, firma, actualización, primera instalación manual independiente de Electron y rollback entre versiones Rust. Cierre: paquetes candidatos verificados, sin publicación.
- [ ] F7 Certificación: QA integral, seguridad, licencias, rendimiento y matriz de paridad. Cierre: 100% funciones y pantallas inventariadas, cero regresiones críticas o visuales no aprobadas, cero pérdida de datos, sin Electron/Node/Helios en runtime. Aprobación explícita para release.

Calibrar esfuerzo con F2: horas reales, tokens disponibles, correcciones y pruebas; no extrapolar sin declarar supuestos. Actualizar PROGRESS.md y commits por bloque.

F6 incluye fuente única de versión, publicación por tag, manifiesto latest.json, firmas y pruebas de actualización completa entre versiones Rust. No implementar migración Electron ni deltas. Revisar avisos de terceros antes de publicar bajo MIT.
