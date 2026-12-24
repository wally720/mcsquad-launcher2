# Política QA
Incremental (predeterminada): pruebas unitarias/integración afectadas, una resolución de referencia 1920×1080, escala fija documentada, capturas únicamente de pantallas modificadas. Reutilizar evidencias válidas identificadas por commit. Excepciones justificadas para escalado, WebView o cambios transversales.

Integral: revisión de candidato; matriz de SO/arquitecturas, resoluciones, escalas, idiomas, instalación limpia, actualización entre versiones Rust, rollback, autenticación, descargas y lanzamiento real. Validar arte y animaciones, no solo tests técnicos. No introducir frameworks innecesarios.

Rendimiento: mismo equipo, SO, catálogo y condiciones; medir arranque, RAM de todos los procesos, tamaño instalador y reparación. Registrar metodología y repeticiones. Tokens solo si medibles. No prometer porcentajes sin baseline.

Para comparar con el original, separar primera apertura con perfil de navegador nuevo de reapertura, alternar el orden y conservar las muestras por par. Documentar si se usa caché o red real y si se compara un paquete QA con una release. [Arnés y resultados Windows](WINDOWS_STARTUP_COMPARISON.md).

Seguridad: fixtures saneados, no secretos, permisos mínimos IPC, rutas seguras, hashes, fallos de red y extracción. CI con cargo fmt/clippy/test y checks Vite+ verificados. No afirmar ejecución de pruebas no realizadas.

No probar migración Electron ni deltas: fuera de alcance. Validar rechazo de firmas inválidas y actualización completa entre versiones Rust.
