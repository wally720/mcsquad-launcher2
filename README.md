# MCSquad Launcher 2
Migración selectiva de MCSquad v1.1.12 a Rust + Tauri 2 + Vite+. El candidato Windows x64 ya ejecuta Squad Arcade, autenticación y Minecraft en QA. Todavía no es una release de producción.

Referencias: [MCSquad](https://github.com/wally720/MCSquad/tree/v1.1.12), [Helios Core](https://github.com/dscalzi/helios-core) 2.3.0, [Nebula](https://github.com/wally720/Nebula), [Distribution Types](https://github.com/dscalzi/helios-distribution-types) 1.3.0. MCSquadDEV queda excluido.

Leer AGENTS.md y docs/ antes de implementar. Objetivo: paridad funcional y visual completa, sin Electron, Node.js ni Helios Core en ejecución. Nebula permanece independiente.

## Licencia y distribución
MIT para código propio. Primera instalación manual, sin migración Electron. Actualizaciones completas mediante Tauri Updater oficial.

- [Instalador local para otro equipo de QA](docs/WINDOWS_RELEASE.md#instalador-local-de-qa): el archivo se puede copiar, pero la aplicación requiere instalación; no es una release.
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
