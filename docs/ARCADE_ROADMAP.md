# Squad Arcade · Orden de ejecución vigente

**Rama de implementación: `codex/port-frontend-original`. Respaldo inmutable por acuerdo: `backup/pre-port-830963f` → `830963f`.** No trabajar sobre el respaldo ni continuar A–D en la rama anterior. La [ruta previa](https://github.com/wally720/mcsquad-launcher2/blob/830963f/docs/ARCADE_ROADMAP.md) queda como antecedente, no como instrucciones. Esta decisión sustituye la reconstrucción, no el backend ni sus pruebas.

**Estado de port Windows:** Arcade es la [entrada predeterminada](UI05_IPC_QA.md#arcade-como-entrada-normal-de-windows) desde `e9a64ed`. Consultar la [matriz vigente](PARITY_MATRIX.md) y la [auditoría del candidato](WINDOWS_CANDIDATE_AUDIT.md) para brechas y evidencias; los cortes P0–P4 siguientes describen el orden original, no una tarea de reconstrucción pendiente.

## Encargo original

Partir de esta rama, informar HEAD/estado y preservar trabajo ajeno. Leer AGENTS.md, ADR-007, [auditoría por archivo](FRONTEND_AUDIT.md), [inventario de permisos](UI05_ASSET_INVENTORY.md) y [comparación existente](UI05_ARCADE_A.md). **Primera entrega: mostrar el Inicio original autorizado dentro de Tauri con datos de prueba, sin cambiar el backend.** No volver a auditar el árbol entero, dibujar otra aproximación ni dedicar el primer bloque a OAuth o NeoForge. Sin Computer Use. No tocar el repositorio de referencia.

| Orden | Trabajo y condición de salida |
|---|---|
| P0 · Procedencia | Usar el inventario ya hecho. Resolver primero el bloque de landing.ejs, reglas base imprescindibles, squad-arcade.css y lógica visual de squad-arcade.js. Registrar evidencia por bloque antes de incorporar contenido. Si falta permiso, identificar exactamente qué falta y pedirlo; avanzar en contratos y pruebas independientes. No convertir un bloqueo legal en permiso para redibujar. |
| P1 · Port aislado | En el build existente, montar la plantilla y estilos autorizados en su orden, sin cargar gestores de escritorio. Resolver idioma y visibilidad, inicializar una sola vez; usar datos sintéticos solo en QA. Mantener intacta la ruta funcional de producción hasta validar el reemplazo. No crear un segundo launcher permanente. |
| P2 · Demostración | Mostrar en WebView2 el Inicio portado. Adjuntar referencia, resultado y trazabilidad de origen; revisar la ventana completa y estados indicados abajo. No conectar backend nuevo a una imitación. Si falla, aislar la dependencia exacta y corregir solo esa frontera. |
| P3 · Integración | Tras demostrar el port, sustituir datos sintéticos por los comandos existentes según auditoría. Conservar arranque, caché, acceso, selección, cancelación, foco y bloqueo de doble lanzamiento. Adaptar pruebas que dependan de IDs antiguos sin debilitar aserciones. Verificar NeoForge una vez desde el punto de entrada integrado, con perfil QA y cierre limpio. Retirar el prototipo solo tras validar su sustituto; sin borrar trabajo ajeno. |
| P4 · Resto del recorrido | Portar marco, arranque/intro, acceso, overlays, cuenta, Mods y Ajustes con el mismo criterio. Confirmar destinos, idiomas, cuatro temas y persistencia, servicios, recursos finales y reducción de movimiento. Actualizar matriz por pantalla; conservar F2–F7 y los controles de publicación. |

### Prueba exigida en P2

- Reutilizar evidencia válida de Electron v1.1.12, no el prototipo como objetivo. Windows 980 × 552 CSS, 125 %, PNG 1225 × 690, español, Overworld, mismo fondo y descripción cuando estén disponibles, ArcadeQA, AxiosMC, Minecraft 1.21.1, pack 5.1. Documentar si la referencia carece de skin o icono por estar sin red.
- Comparar estable normal y con movimiento reducido, servidor ausente y sin sesión. Revisar marco, marca, navegación, escena, cartucho, P1, Jugar y pie, tipografía, foco y teclado. Sin scroll accidental, login bajo el pie ni estados inventados. Jugar listo en (22,420,936,84) ±1 px CSS es control de regresión, no prueba de identidad.
- **Port demostrado** exige plantilla y estilos de origen trazables, vista visible con datos aislados, sin errores de dependencias de escritorio y sin regresiones de composición. Recursos no autorizados quedan ausentes y señalados; no sustituirlos con arte nuevo. Si impiden evaluar la estructura, P2 queda bloqueado. **Paridad final** requiere además recursos y comportamiento verificados, sin diferencias no aprobadas. No cerrar F1/UI-05 por la prueba aislada.
- Guardar evidencia saneada en ubicación duradera autorizada; no publicar capturas de derechos inciertos. Registrar en PROGRESS.md: SHA, origen de bloques, prueba, referencia y resultado accesibles, diferencias por zona, bloqueo y siguiente acción. Si no hay captura comparable, registrar pendiente, no éxito.

### Límite de decisión

Adaptar solo lo indispensable para ejecución sin Electron/Node. Si un bloque no se puede portar, documentar archivo, obstáculo demostrado, alternativas y alcance mínimo; solicitar decisión antes de sustituir presentación o flexibilizar licencias. Prohibido retirar avisos obligatorios, ampliar permisos globales, forzar Git, fusionar a main o publicar releases. Commits pequeños y push a la rama de implementación tras verificar cada bloque. El orquestador deja auditoría y plan; el agente ejecutor es responsable de código y QA.
