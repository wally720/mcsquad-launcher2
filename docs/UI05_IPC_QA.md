# UI-05 · P3: Inicio original conectado a Tauri

El build de integración sustituye las entradas sintéticas de P2 sin alterar la entrada normal. Usa el mismo código de arranque y cuentas para `initialize_launcher`, `list_accounts`, gestión y cancelación de cuenta, `select_server` y `launch_game`. El selector de servidor reaprovecha la lista nativa del catálogo; una selección fallida no sustituye la anterior. Jugar no envía datos de cuenta, rutas ni parámetros Java y se bloquea mientras la operación está pendiente. El port no presenta progreso ni jugadores ficticios.

## Evidencia en Windows

- Desde el Inicio original, el selector pasó de un ID ausente a AxiosMC-1.21.1 y el backend persistió el cambio. El build final conservó la selección tras reiniciar, abrió por Enter, devolvió al cerrar con Escape el foco al control de origen y conservó la pantalla de error de distribución forzada.
- Jugar abrió una ventana real de Minecraft 1.21.1 con NeoForge 21.1.248, como proceso Java hijo del launcher. Perfil QA existente con sesión autorizada, juego unido al launcher y sin autoconexión. Se reutilizaron solo artefactos comunes de otras pruebas QA, no credenciales ni archivos de una instalación de usuario.
- El juego recibió una solicitud normal de cierre de ventana. El log nuevo contiene `Stopping!`, el launcher mostró «Minecraft se cerró.» —respuesta exitosa del comando no desacoplado— y desaparecieron el proceso Java hijo y el directorio temporal de sesión. El resultado saneado queda en `.atl/arcade-ipc-evidence/`; no contiene identificadores privados ni logs originales.
- Compilaron QA y la entrada normal. En WebView2 pasó la regresión de cuentas con IPC simulado: cancelación, fallo de selección, cierre local, servidor ausente, errores de arranque del juego y rechazo de un segundo evento Jugar durante la operación. El test simulado no sustituye el lanzamiento nativo. No se repitió OAuth interactivo ni se ingresó en un servidor.

## Repetir

Usar únicamente el perfil QA aislado `com.mcsquad.launcher.qa-arcade-live`, con una cuenta de prueba activa y autorizada. Mantener `auto_connect = false` y `launch_detached = false`, seleccionar `AxiosMC-1.21.1` y dejar Dynamic FPS habilitado antes de ejecutar. El recorrido actualizado desactiva ese mod desde QA, verifica la lista de lanzamiento y restaura los ajustes tras cerrar. El script envía teclas solo si la ventana del launcher QA tiene el foco y cierra el juego mediante su ventana; no mata Java si la prueba falla.

```powershell
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/ipc.conf.json
pwsh -NoProfile -File tests/arcade-ipc-live.ps1 -Output .atl/arcade-ipc-evidence
```

**Evidencia posterior de P4:** NeoForge abrió con Dynamic FPS omitido de la lista de lanzamiento y otros 97 mods presentes. Jugar permaneció bloqueado durante el proceso; el cierre registró `Stopping!`, sin Java hijo ni sesión temporal. Evidencia saneada local en `.atl/arcade-live-optional-evidence`. No se repitió OAuth ni se conectó al servidor.

**Fuera del corte P3:** paridad de marco, login, avatar, icono remoto, persistencia de tema, Mods y Ajustes. El prototipo sigue siendo la entrada normal y no se publicó ningún paquete.
