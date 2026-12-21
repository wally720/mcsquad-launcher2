# MCSquad Launcher 2
Migración selectiva de MCSquad v1.1.12 a Rust + Tauri 2 + Vite+. Proyecto experimental destinado a ser público; no es una versión funcional ni reemplaza producción.

Referencias: [MCSquad](https://github.com/wally720/MCSquad/tree/v1.1.12), [Helios Core](https://github.com/dscalzi/helios-core) 2.3.0, [Nebula](https://github.com/wally720/Nebula), [Distribution Types](https://github.com/dscalzi/helios-distribution-types) 1.3.0. MCSquadDEV queda excluido.

Leer AGENTS.md y docs/ antes de implementar. Objetivo: paridad funcional y visual completa, sin Electron, Node.js ni Helios Core en ejecución. Nebula permanece independiente.

## Licencia y distribución
MIT para código propio. Repositorio destinado a ser público; releases en este mismo repositorio. Primera instalación manual, sin migración Electron. Actualizaciones completas mediante Tauri Updater oficial.

## Ejecutar la prueba de escritorio

Requiere Node 22.18+, 24.11+ o 26+ en una versión admitida por Vite+, la cadena Rust indicada en `rust-toolchain.toml` y las dependencias del sistema de [Tauri 2](https://v2.tauri.app/start/prerequisites/). En Debian y Ubuntu, la dependencia principal es `libwebkit2gtk-4.1-dev`.

```sh
npm ci
npm run tauri -- dev
```

Esta prueba vertical reproduce deliberadamente el estado fatal de distribución de v1.1.12. Los controles actúan sobre la ventana nativa. La pantalla usa tipografía del sistema hasta verificar los permisos de las fuentes originales.

Para verificar el frontend, ejecutar `npm run check` y `npm run build`. Para construir el binario de escritorio sin instalador, ejecutar `npm run tauri -- build --no-bundle -- --locked`.
