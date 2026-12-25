# Arquitectura
Nebula existente → distribution.json/Firebase → núcleo Rust → IPC Tauri 2 → frontend Squad Arcade existente. Minecraft/NeoForge siguen ejecutándose en Java.

| Capa | Stack |
|---|---|
| Escritorio | Tauri 2, capacidades mínimas |
| Backend | Rust estable, edición 2024 |
| Frontend | HTML/CSS/JS existentes, EJS adaptado al build, Anime.js, Skinview3D |
| Toolchain | Vite+, Vitest, lint y formato integrados |
| Async/HTTP | Tokio, Reqwest |
| Datos | Serde, TOML |
| Archivos | zip, tar, flate2, xz2 según necesidad; SHA-1/SHA-256 según contrato |
| Auth | OAuth2/PKCE si registro Microsoft lo permite; cadena Xbox/Minecraft completa |
| Credenciales | Almacén seguro del SO |
| Logs | tracing, redacción de secretos |
| Actualizaciones | Tauri Updater, paquetes completos firmados; primera instalación manual, sin migración Electron |
| CI | GitHub Actions, Cargo test y QA frontend |

Versiones resueltas registradas en `src-tauri/Cargo.lock` y `package-lock.json`; la [auditoría de Windows](WINDOWS_CANDIDATE_AUDIT.md) distingue los resultados de seguridad de los avisos de distribución pendientes. Núcleo modular independiente de IPC, sin fragmentación prematura en crates. Módulos: auth, distribution, downloads, repair, java, launch, config, mods, server status, Discord, updates. IPC tipado y permisos mínimos. Extracción segura, descargas atómicas, validación de integridad, cancelación y recuperación. Windows x64, macOS Intel/ARM y Linux; comprobar WebView2/WKWebView/WebKitGTK. No exigir Node.js en ejecución.

Distribución: GitHub Actions por tag, matriz multiplataforma, GitHub Releases de este repositorio, manifiesto latest.json y firmas del actualizador. Una fuente de versión sincronizada. Sin actualizaciones diferenciales ni migración Electron.
