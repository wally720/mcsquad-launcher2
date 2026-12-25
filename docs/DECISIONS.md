# Decisiones técnicas

## ADR-009 — Recuperación sin bajar de versión en Windows

Para recuperar un comportamiento anterior, reconstruir una revisión estable con las correcciones de seguridad aplicables y asignarle una versión mayor que la afectada. Mantener la identidad de la aplicación y someter el NSIS completo al mismo canal, firma y confirmación del actualizador. **No** renombrar o volver a anunciar un binario antiguo, ni desactivar la comparación de versiones. Los paquetes Windows además usan [`allowDowngrades: false`](https://v2.tauri.app/reference/config/#allowdowngrades) para impedir que un instalador viejo silencioso sobrescriba uno nuevo.

Antes de aprobar una recuperación, probar que el código a recuperar lee los datos escritos por la versión afectada. Si no los entiende, primero corregir la compatibilidad o definir una restauración comprobada y autorizada; no desinstalar, borrar el perfil ni degradar su formato como atajo. El [ensayo Windows](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows) no autoriza publicar ni sustituye la revisión del candidato.

## ADR-008 — Selección de Java mediante diálogo nativo (aceptada para Windows)

Se usa [Tauri Dialog](https://v2.tauri.app/plugin/dialog/) fijado a `2.9.0`, sin bindings JavaScript ni permisos de diálogo/archivos agregados al renderer. El comando propio acepta solo acción e ID de servidor y delega la elección de archivo al diálogo en Rust. Se descarta recibir una ruta libre por IPC y se evita mantener código de diálogo Win32/COM en el launcher. La ruta canónica queda en el perfil local; se vuelve a validar contra el catálogo, plataforma y arquitectura cuando se lanza el juego. No se ejecuta el archivo para validarlo; el usuario debe elegir una instalación de confianza. Un ejecutable manual que deja de ser válido no se reemplaza por otro en silencio.

El plugin y `tauri-plugin-fs` `2.8.0` son MIT OR Apache-2.0; `rfd` `0.18.0` es MIT. El plugin es dependencia de Windows y usa el selector del sistema, sin cambiar el stack ni agregar capacidades de sistema de archivos.

## ADR-007 — Portar primero la presentación original (aceptada)

Se ratifica ADR-001 sin excepciones a ADR-005/006. La prueba del fatal y la reconstrucción de Inicio no validaron que el frontend original pudiera ejecutarse en Tauri. El [análisis del original](FRONTEND_AUDIT.md) separa presentación y dependencias del escritorio. Primero demostrar en WebView2 una vista original autorizada con datos sintéticos, después integrar el IPC existente. La prueba aislada no cierra F1. No sustituir presentación por aproximaciones sin obstáculo concreto y decisión explícita. Se conserva el núcleo y se reemplaza el orden A–D por [P0–P4](ARCADE_ROADMAP.md).
## ADR-001 — Migración selectiva (aceptada)
Conservar frontend y recursos; sustituir Electron/Helios por Tauri/Rust. No reescritura visual ni adopción de otro launcher. Auditoría previa: 38 archivos principales, 510388 bytes; CSS 138171, EJS 56875, JS interfaz 201106, otros JS 114236. 77.6% es superficie frontend, no porcentaje probado de reutilización. Helios Core 2.3.0: 34 archivos ~148 KB; Nebula: 57 ~195 KB; Distribution Types 1.3.0: 9 ~12 KB. Datos de auditoría previa, reproducir en fase 0.
## ADR-002 — Nebula (aceptada)
Conservar fork wally720/Nebula; compatibilidad de distribución y semántica NeoForge/classpath:false obligatoria. JSON real de Firebase no recuperado durante auditoría; pruebas antiguas 1.21.1 no certifican 26.4.1.
## ADR-003 — Herramientas (aceptada)
Tauri 2 + Vite+; comprobar integración inicial. Craft Anything descartado por duplicación y madurez; Rust Anything no requerido; MC Launcher Core no será núcleo obligatorio; Theseus solo referencia técnica, respetando GPL. No React/Svelte/Tailwind ni DB nueva sin necesidad probada.
## ADR-004 — Evidencia
Pesos: paridad 25%, fidelidad 20%, esfuerzo 15%, mantenibilidad 15%, riesgo 10%, tokens 10%, rendimiento 5%. Selección arquitectónica cualitativa, no puntuación experimental. No hay mediciones comparativas de tokens, RAM ni esfuerzo. Instaladores de referencia reportados: Windows 139.5 MB, macOS x64 137.8, ARM 134.6, Linux 119.5; verificar baseline. Licencias: revisar LGPL de Helios, ausencia de licencia explícita de Distribution Types y recursos heredados antes de reutilizar/publicar. Registrar nuevos ADR solo con evidencia y justificación.

## ADR-005 — Publicación y licencia (aceptada)
Repositorio público, MIT para código propio, avisos de terceros separados. Implementación nueva desde referencias funcionales; reutilización directa solo con licencia compatible. Primera instalación manual, sin migración desde Electron. Tauri Updater oficial descarga paquetes completos; deltas descartados. GitHub Actions y Releases en este repositorio. Esta decisión sustituye cualquier requisito previo de transición Electron.

## ADR-006 — Identidad independiente (aceptada)
El producto nuevo no trasladará código de Helios Core ni Helios Launcher, ni referencias a Helios o su creador en código, interfaz, metadatos o artefactos. Implementación propia en Rust desde referencias funcionales, compatible con Nebula. Referencias de investigación permitidas en documentación técnica; respetar avisos legales obligatorios o sustituir los recursos afectados. Verificación previa a publicación obligatoria.
