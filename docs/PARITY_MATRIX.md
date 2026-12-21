# Matriz de paridad inicial
Estado de todas las filas: pendiente de caracterización; no es inventario exhaustivo. Codex debe añadir IDs por función/pantalla, archivo original, caso de prueba, evidencia y resultado.

| ID | Funcionalidad | Criterio |
|---|---|---|
| UI-01 | Squad Arcade, bienvenida, landing, overlays, login, ajustes | Capturas reales, navegación, animaciones e idiomas equivalentes |
| AUTH-01 | Microsoft/Xbox/Minecraft, cuentas y renovación | Flujos válidos, expiración, errores, logout y almacenamiento seguro |
| DIST-01 | Firebase/Nebula, caché, módulos y servidores | Contratos reales, offline y errores equivalentes |
| DL-01 | Assets, librerías, mods, reparación | Hashes, rutas, reintentos y recuperación |
| JAVA-01 | Detección, descarga, selección y validación Java | Runtimes compatibles por plataforma |
| RUN-01 | Vanilla/NeoForge y variantes soportadas | Argumentos, classpath:false, módulos y lanzamiento real |
| MOD-01 | Mods locales y opcionales | Selección, persistencia y archivos correctos |
| CFG-01 | Ajustes y rutas | Persistencia propia, respaldo y rollback |
| SVC-01 | Estado servidores, Discord, skins | Comportamiento y errores equivalentes |
| UPD-01 | Actualizaciones e instaladores | Firma y actualización segura entre versiones Rust; primera instalación manual |
| OS-01 | Windows, macOS Intel/ARM, Linux | Build, instalación y ejecución reales |

No cerrar una fila sin evidencia reproducible. Ampliar inventario desde código y ejecución original en F0.

La migración de instalaciones Electron y los parches diferenciales quedan fuera de alcance. Verificar instalación manual inicial y actualización completa firmada entre versiones Rust.
