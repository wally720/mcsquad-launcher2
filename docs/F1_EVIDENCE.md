# Fase 1 · Pantalla de error de arranque

La prueba vertical implementa la pantalla de error fatal de v1.1.12 identificada en [F0](F0_EVIDENCE.md). Muestra ese estado al abrirse para que el arranque y los controles se puedan comprobar sin cuenta ni conexión a producción. La tipografía del sistema y el icono propio son provisionales mientras se verifica la licencia de los recursos originales. El núcleo de distribución queda para F2.

Vite+ 1.11.1, API JavaScript de Tauri 2.13.0, CLI 2.13.1, crate Tauri 2.13.1 y Rust 1.100.1. Cargo y npm tienen lockfiles. La ventana principal tiene permisos para minimizar, maximizar, restaurar y arrastrar. El botón «Cerrar» llama al comando Rust `close_launcher`. En un navegador, los controles de escritorio aparecen inactivos.

## Comparación visual incremental

Captura Playwright con Chromium, viewport de 980×552, escala 1, en la máquina Cloud de referencia. Se comprobó el encabezado visible, el botón «Cerrar» inactivo en navegador y la ausencia de errores JavaScript de página. Ambos fondos son RGB (23, 22, 20). Coordenadas de los límites de píxel con luminancia superior a 140, medidas en la región de cada elemento. El límite derecho y el inferior son exclusivos.

| Elemento | Original | Prototipo |
|---|---|---|
| Título del error | (373, 162)–(607, 231) | (372, 162)–(609, 231) |
| Párrafos | (342, 256)–(638, 381) | (341, 257)–(639, 383) |
| Botón «Cerrar» | (462, 398)–(518, 418) | (462, 399)–(518, 419) |

Captura del prototipo en `/workspace/scratch/mcsquad-f1/preview.png`, SHA-256 `93e8462063d7e497c75ef2e428a48b838440c5234252e04dadb730ac3e82c141`. La comparación tipográfica y la comprobación visual final en WebKitGTK siguen abiertas.
