# Preparar una versión de Windows

El flujo `Prepare Windows release` crea **solo un borrador** con el instalador completo NSIS x64 por usuario, su `.sig` y `latest.json`. No publica, no habilita Actions y no sustituye versiones existentes. La primera instalación es manual, sin importar datos de Electron.

## Primera release estable: v2.0.0

- **Publicada:** [v2.0.0 Windows x64](https://github.com/wally720/mcsquad-launcher2/releases/tag/v2.0.0), etiqueta protegida sobre `7a7bd9d` en `main` ([PR #1](https://github.com/wally720/mcsquad-launcher2/pull/1)). Sin instaladores Linux/macOS ni publicación preliminar.
- [Instalador oficial](https://github.com/wally720/mcsquad-launcher2/releases/download/v2.0.0/MCSquad-Launcher-Arcade_2.0.0_x64-setup.exe): 18 911 132 bytes, SHA-256 `cfbbe3a71aca7191a5f5a1557b6751715ec88fb80d9f85bf2d577274e0cbc137`. Tiene firma de actualizador, no Authenticode.
- [Firma y borrador en GitHub Actions](https://github.com/wally720/mcsquad-launcher2/actions/runs/51716256256): aprobados. Se verificaron la firma y versión, la clave pública en el ejecutable instalado y los siete avisos; se retiró la copia de prueba. El instalador, su firma y el [manifiesto estable](https://github.com/wally720/mcsquad-launcher2/releases/latest/download/latest.json) descargados por HTTPS coinciden con el borrador verificado.
- `production-release` acepta únicamente etiquetas `v*`. Su revisor y custodio de las claves es el propietario `wally720`; el flujo espera esa aprobación y no permite bypass de administrador. Las etiquetas de versión no se mueven ni se borran. Actions se habilitó con una lista limitada a las acciones usadas por QA y preparación.
- La aprobación del trabajo de firma **no publica**. Antes de pasar el borrador a público, comprobar el instalador, la firma con la clave pública custodiada, el URL y la versión de `latest.json`, y que los avisos estén en el paquete. Revisar después la descarga y el manifiesto estable vía HTTPS.

## Instalador local de QA

- **Archivo para copiar a otro equipo de pruebas:** `.atl/entrega-windows/MCSquad Arcade Block 8 QA_0.0.0_x64-setup.exe`, **18 895 065 bytes**. Es una copia idéntica al NSIS de [bloque 8](WINDOWS_CANDIDATE_AUDIT.md#mediciones); `.atl/` es local y no llega a Git. El paquete contiene el cambio de arranque y el aviso web de `506b3d6`; los cambios posteriores de benchmark y documentación no alteran ese binario.
- **SHA-256:** `0a9cf20a550a8c74576a3c9ae7d4c63bbd313dacd462ff2bc90e505cb903b705`. La carpeta incluye `SHA256.txt`; en Windows se puede verificar con `Get-FileHash -Algorithm SHA256 -LiteralPath "<ruta-al-instalador>"`.
- NSIS para **Windows x64**, instalación por usuario e identidad separada de QA. No lleva firma de producción ni copia perfiles, partidas o cuentas del equipo de origen. Se verificó la instalación en el equipo de QA; no se ensayó esta copia en otro equipo. **No distribuir públicamente ni usar para sustituir producción.**

## Antes de firmar

1. Revisar la [auditoría de Windows, licencias e identidad](WINDOWS_CANDIDATE_AUDIT.md) para la revisión exacta del instalador. La prueba de [actualización y recuperación de QA](UI05_IPC_QA.md#actualización-firmada-de-qa-en-windows) comprueba el protocolo; no distribuir esos paquetes ni reutilizar sus claves.
2. Configurar el entorno `production-release` con revisores obligatorios y acceso solo desde etiquetas de versión protegidas. Guardar **en ese entorno** `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` y `PRODUCTION_UPDATER_PUBLIC_KEY`. Verificar el par de producción y custodiar una copia independiente. Perder la clave privada impide actualizar las instalaciones existentes. La firma del actualizador no sustituye Authenticode.
3. Definir la versión en `src-tauri/Cargo.toml`, sincronizar `Cargo.lock` y comprobar `node tests/windows-release.test.mjs`. La etiqueta protegida debe ser `v` seguida de esa versión, sin metadatos de compilación. El flujo rechaza `0.0.0`, etiquetas distintas y secretos vacíos.

## Borrador y canales

Una vez autorizado y disponible el flujo en la rama predeterminada, ejecutarlo manualmente sobre la etiqueta protegida. Aprobar el entorno solo después de revisar la revisión exacta. Si falla una carga, inspeccionar el borrador incompleto antes de reintentar.

| Canal | Manifiesto y condición |
|---|---|
| Estable | `https://github.com/wally720/mcsquad-launcher2/releases/latest/download/latest.json` — solo una versión estable aprobada debe marcarse como última. |
| Preliminar | `https://github.com/wally720/mcsquad-launcher2/releases/download/preview/latest.json` — requiere una versión pública de referencia `preview` que no sea la última estable. El manifiesto debe apuntar al instalador de la versión preliminar publicada y llevar su firma exacta. |

Antes de distribuir, comprobar el paquete contra la clave pública de producción y ambos canales. El flujo no modifica `preview`: reemplazar ese manifiesto requiere autorización independiente, una copia del anterior y un plan de recuperación. Sin el canal estable disponible la consulta inicial falla.

**Recuperación:** según ADR-009, reconstruir el código seguro con una versión superior, verificar compatibilidad de datos y firmar de nuevo. No degradar el instalador ni cambiar la identidad. Publicar requiere aprobación explícita independiente.
