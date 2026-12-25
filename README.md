# MCSquad Launcher 2
Migración selectiva de MCSquad v1.1.12 a Rust + Tauri 2 + Vite+. La primera versión estable, [v2.0.0 para Windows x64](https://github.com/wally720/mcsquad-launcher2/releases/tag/v2.0.0), ya está disponible.

Referencias: [MCSquad](https://github.com/wally720/MCSquad/tree/v1.1.12), [Helios Core](https://github.com/dscalzi/helios-core) 2.3.0, [Nebula](https://github.com/wally720/Nebula), [Distribution Types](https://github.com/dscalzi/helios-distribution-types) 1.3.0. MCSquadDEV queda excluido.

Leer AGENTS.md y docs/ antes de implementar. Objetivo: paridad funcional y visual completa, sin Electron, Node.js ni Helios Core en ejecución. Nebula permanece independiente.

## Licencia y distribución
MIT para código propio. Primera instalación manual, sin migración Electron. Actualizaciones completas mediante Tauri Updater oficial.

- [Descargar instalador oficial Windows x64](https://github.com/wally720/mcsquad-launcher2/releases/download/v2.0.0/MCSquad-Launcher-Arcade_2.0.0_x64-setup.exe). Primera instalación manual, sin importar perfiles de Electron. Los paquetes de QA no sustituyen esta descarga.
- [Estado y próximos pasos](docs/PROGRESS.md) · [Plan de migración](docs/MIGRATION_PLAN.md) · [Matriz de paridad](docs/PARITY_MATRIX.md).
- [Auditoría del candidato Windows](docs/WINDOWS_CANDIDATE_AUDIT.md) · [Comparación de rendimiento con el launcher original](docs/WINDOWS_STARTUP_COMPARISON.md).

## Ejecutar la prueba de escritorio

Requiere Node 22.18+, 24.11+ o 26+ en una versión admitida por Vite+, la cadena Rust indicada en `rust-toolchain.toml` y las dependencias del sistema de [Tauri 2](https://v2.tauri.app/start/prerequisites/). En Debian y Ubuntu, la dependencia principal es `libwebkit2gtk-4.1-dev`.

```sh
npm ci
npm run tauri -- dev
```

Al arrancar, el launcher consulta el catálogo de producción y recurre a la última copia válida si falla la conexión. Squad Arcade es la interfaz predeterminada; el fondo se sortea al abrir y no cambia al navegar o aplicar temas. La vista de arranque muestra el resultado de esa consulta. El binario acepta `--preview-startup-error` para reproducir el error fatal de v1.1.12 durante QA.

Para verificar el frontend, ejecutar `npm run check` y `npm run build`. Para construir el binario de escritorio sin instalador, ejecutar `npm run tauri -- build --no-bundle -- --locked`.
