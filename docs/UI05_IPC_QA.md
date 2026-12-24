# UI-05 · P3: Inicio original conectado a Tauri

En el corte histórico P3, el build de integración sustituyó las entradas sintéticas de P2 sin alterar todavía la entrada normal. La [entrada normal ya usa Arcade](#arcade-como-entrada-normal-de-windows). Usa el mismo código de arranque y cuentas para `initialize_launcher`, `list_accounts`, gestión y cancelación de cuenta, `select_server` y `launch_game`. El selector de servidor reaprovecha la lista nativa del catálogo; una selección fallida no sustituye la anterior. Jugar no envía datos de cuenta, rutas ni parámetros Java y se bloquea mientras la operación está pendiente. El port no presenta progreso ni jugadores ficticios.

## Evidencia en Windows

- Desde el Inicio original, el selector pasó de un ID ausente a AxiosMC-1.21.1 y el backend persistió el cambio. El build final conservó la selección tras reiniciar, abrió por Enter, devolvió al cerrar con Escape el foco al control de origen y conservó la pantalla de error de distribución forzada.
- Jugar abrió una ventana real de Minecraft 1.21.1 con NeoForge 21.1.248, como proceso Java hijo del launcher. Perfil QA existente con sesión autorizada, juego unido al launcher y sin autoconexión. Se reutilizaron solo artefactos comunes de otras pruebas QA, no credenciales ni archivos de una instalación de usuario.
- El juego recibió una solicitud normal de cierre de ventana. El log nuevo contiene `Stopping!`, el launcher mostró «Minecraft se cerró.» —respuesta exitosa del comando no desacoplado— y desaparecieron el proceso Java hijo y el directorio temporal de sesión. El resultado saneado queda en `.atl/arcade-ipc-evidence/`; no contiene identificadores privados ni logs originales.
- Compilaron QA y la entrada normal. En WebView2 pasó la regresión de cuentas con IPC simulado: cancelación, fallo de selección, cierre local, servidor ausente, errores de arranque del juego y rechazo de un segundo evento Jugar durante la operación. El test simulado no sustituye el lanzamiento nativo. No se repitió OAuth interactivo ni se ingresó en un servidor.

## JAR local desde el Explorador

Windows, build IPC de QA con el cambio de `233e48a`, sin conexión automática ni lanzamiento desacoplado:

1. Desactivar Dynamic FPS en el catálogo. Arrastrar desde el Explorador a **Agregar Mods** una copia de confianza del JAR del pack como `qa-dynamic-fps-3.11.4.jar`. El original permaneció intacto; la copia `.jar.disabled` coincidió por SHA-256.
2. Activar el interruptor local y pulsar **Jugar**. La lista de lanzamiento retuvo 97 entradas y ninguna coordenada de Dynamic FPS. El registro nuevo de NeoForge identificó el JAR con prefijo `qa-` en la carpeta de mods, incluyó Dynamic FPS 3.11.4 en la lista cargada y confirmó la inicialización del cliente.
3. Cerrar Minecraft normalmente. Se observó `Stopping!`, el launcher confirmó el cierre y habilitó Jugar. No quedó sesión temporal. Se cerró el launcher, se retiró solo la copia de QA tras verificar su hash y se restauró la selección del catálogo.

El guion agotó la espera del texto transitorio PREPARANDO. La comprobación posterior identificó Java por el PID padre del launcher y verificó por separado el registro y el cierre. Esta ejecución no acredita el texto transitorio ni la conexión al servidor.

## Repetir

Usar únicamente el perfil QA aislado `com.mcsquad.launcher.qa-arcade-live`, con una cuenta de prueba activa y autorizada. Mantener `auto_connect = false` y `launch_detached = false`, seleccionar `AxiosMC-1.21.1` y dejar Dynamic FPS habilitado antes de ejecutar. El recorrido actualizado desactiva ese mod desde QA, verifica la lista de lanzamiento y restaura los ajustes tras cerrar. El script envía teclas solo si la ventana del launcher QA tiene el foco y cierra el juego mediante su ventana; no mata Java si la prueba falla.

```powershell
npm run tauri -- build --debug --no-bundle --config tests/arcade-port/ipc.conf.json
pwsh -NoProfile -File tests/arcade-ipc-live.ps1 -Output .atl/arcade-ipc-evidence
```

**Evidencia posterior de P4:** NeoForge abrió con Dynamic FPS omitido de la lista de lanzamiento y otros 97 mods presentes. Jugar permaneció bloqueado durante el proceso; el cierre registró `Stopping!`, sin Java hijo ni sesión temporal. Evidencia saneada local en `.atl/arcade-live-optional-evidence`. No se repitió OAuth ni se conectó al servidor.

**Fuera del corte P3:** paridad de marco, login, avatar, icono remoto, persistencia de tema, Mods y Ajustes. En ese corte el prototipo seguía siendo la entrada normal y no se publicó ningún paquete.

## Progreso de Jugar en Windows

`eb888af`: la consola de Arcade usa un [canal Tauri por lanzamiento](https://v2.tauri.app/develop/calling-frontend/#channels). La barra mide archivos verificados/reparados de la etapa, no bytes. La sesión, Java y otras etapas sin total son indeterminadas. En modo desacoplado el supervisor no da respuesta de éxito hasta que arranca Java.

- `node tests/arcade-p4-visual.mjs <salida> <sufijo> launch-progress` usa el build visual y su mismo sufijo. Comprueba en WebView2 la llegada de la etapa real de metadatos, el error de preparación con red bloqueada y la recuperación de Jugar, en modo unido y desacoplado.
- La prueba Rust `neoforge_dry_run_uses_the_selected_servers_java_settings` verificó con HotSpot 21 y Nebula 1.0.116 que base y pack reportan de 0 a 100 sin retrocesos; no se usa una sesión real. La cancelación se verificó en el corte siguiente; falta validar la consola durante un lanzamiento autenticado.

## Cancelar preparación en Windows

`b9235f6`: Cancelar solicita la interrupción del intento activo. La orden se comprueba entre fases, durante la lectura de artefactos y antes de publicar o lanzar Java. La publicación de un archivo ya verificado es atómica; no se borran archivos válidos de una preparación parcial. El supervisor desacoplado recibe la solicitud por su propio pipe. La orden no sirve para detener una partida que ya arrancó.

`launch-progress` ejercita fallo y cancelación en los modos unido y desacoplado. Para cancelar reproduciblemente, el proxy local detiene la solicitud de metadatos hasta que Arcade acusa «Cancelando preparación…»; al soltarla, Rust devuelve cancelación y rehabilita Jugar. No se inicia sesión ni se ejecuta el juego en esta prueba. Una operación síncrona ya iniciada aún depende de sus tiempos de espera o de su siguiente lectura.

## Instalador Windows de QA

En Windows x64 con WebView2 ya instalado, usar desde una copia limpia de la rama:

```powershell
npm run tauri -- build --debug --ci --config tests/arcade-port/visual.conf.json --config tests/arcade-port/windows-package.conf.json --bundles nsis -- --locked
& tests/arcade-windows-package.ps1 -Installer 'src-tauri/target/debug/bundle/nsis/MCSquad Launcher Arcade Windows QA_0.0.0_x64-setup.exe'
```

La configuración NSIS instala por usuario y no instala WebView2: es para la máquina de QA, no una entrega pública. [Documentación de Tauri sobre instaladores Windows](https://v2.tauri.app/distribute/windows-installer/). La prueba exige un perfil QA nuevo, abre primero Acceso sin sesión y luego usa metadatos sintéticos y red bloqueada para verificar error/cancelación en ambos modos. No renueva cuentas, no abre Minecraft ni modifica la instalación normal. Tanto este ensayo como el del actualizador suprimen los accesos directos (`/NS`) y desinstalan la aplicación de prueba al finalizar, incluso si falla la prueba. Se conservan los perfiles y las evidencias; para repetir, usar un entorno limpio de QA.

## Versiones preliminares en Windows

`c0947a5`: **Ajustes → Launcher → Permitir actualizaciones preliminares** se guarda con **Hecho**. El valor inicial es falso. Si el binario instalado ya es preliminar, se incluyen preliminares aunque la preferencia guardada sea falsa, como en `bb83228:index.js:86–96`. La elección guardada vuelve a regir al ejecutar una versión estable.

El actualizador consulta el manifiesto principal y, solo cuando se permiten preliminares, el manifiesto adicional opcional `plugins.mcsquadUpdates.prereleaseEndpoint` de la configuración de compilación. Sin este último solo filtra el principal. Se exige una versión superior según SemVer, sin contar los metadatos de compilación. Si falla la consulta adicional, se conserva una oferta válida del principal. Cambiar la política efectiva invalida la instalación pendiente. El renderer no aporta URLs ni claves; ambos canales usan la misma verificación de firma. La configuración normal no habilita canales públicos.

Para repetir con perfiles aislados, partir de `tests/arcade-port/visual.conf.json`, añadir un sufijo nuevo al identificador por compilación y usar `--debug --no-bundle` con `--locked`. Solo para estas pruebas locales configurar el actualizador como en `tests/arcade-windows-updater.ps1` con `http://127.0.0.1:8453/latest.json`, una clave pública desechable de QA y el manifiesto adicional `http://127.0.0.1:8453/prerelease.json`. No publicar esta configuración.

- Versión `0.0.0`: `node tests/arcade-p4-visual.mjs <salida> <sufijo> channels`. Verifica que una RC no se ofrece por defecto, la preferencia sobrevive al reinicio, `0.0.2` gana frente a `0.0.2-beta.1`, la beta gana frente a `0.0.1` y desactivar la opción impide instalar la oferta anterior.
- Versión `0.0.1-beta.1`: usar `channels-preview` para comprobar la inclusión automática de `0.0.2-beta.1`. Ninguno de estos escenarios descarga paquetes. El modo `updater` sin paquete firmado comprueba por separado el rechazo del instalador de prueba sin firma.

## Actualización firmada de QA en Windows

Desde una copia limpia de Windows con dependencias instaladas, ejecutar las pruebas por separado:

```powershell
powershell -NoProfile -File tests/arcade-windows-updater.ps1
powershell -NoProfile -File tests/arcade-windows-updater.ps1 -Preview
```

El script requiere `e9a64eda218db477c36c21fe44c9ed9abb23d67e` en el historial. Construye tres NSIS x64 con la entrada normal de Arcade: **0.0.0** de esa revisión, **0.0.1** de la copia actual y **0.0.2** de la misma revisión que 0.0.0, reconstruida como recuperación. Con `-Preview`, la versión intermedia es **0.0.1-1** y solo se ofrece desde el manifiesto preliminar; la recuperación vuelve al canal estable. Instala en un directorio aislado y sirve los paquetes desde loopback; firma las dos actualizaciones con una clave exclusiva de esa ejecución. Los puertos locales 8451 (WebView2) y 8453 (updater) deben estar libres.

1. **0.0.0 → 0.0.1:** comprueba los estados de versión, notas como texto, confirmación explícita de descarga y rechazo de un archivo no firmado. Toma el mismo bloqueo de archivo que el supervisor para comprobar que una partida impide actualizar, sin ejecutar Java.
2. **0.0.1 → 0.0.2:** comprueba que ni el instalador silencioso ni el actualizador aceptan volver a 0.0.0. Después recupera el código anterior con la nueva versión firmada, sin desinstalar el launcher.
3. En ambas instalaciones comprueba reapertura y compara byte por byte mediante hashes los ajustes del launcher, los metadatos de una cuenta sintética y `options.txt` de la instancia. No prueba migraciones de formatos, mundos reales, sesión OAuth ni juego real.

Se usa [Tauri Updater oficial](https://v2.tauri.app/plugin/updater/) 2.11.0 (MIT o Apache-2.0), con el instalador NSIS completo y sin deltas. El renderer no puede proporcionar enlaces ni claves. La configuración de prueba y sus claves quedan fuera de Git; no usar HTTP, esas claves o los artefactos debug para distribución. La firma del actualizador no es Authenticode. El canal de producción y la publicación no forman parte de esta prueba.

## Arcade como entrada normal de Windows

`e9a64ed` activa Arcade con `npm run build` y el `tauri.conf.json` normal. El build incluye los 37 fondos JPEG, las fuentes, los iconos y los avisos de terceros; la vista previa con «ArcadeQA» compila por separado. No cambia el identificador de producto ni se mueve el perfil.

Para una regresión aislada, desde la raíz, usar un sufijo nuevo por suite. El archivo temporal cambia únicamente la identidad del perfil y el nombre del binario, **no** el frontend ni el comando de build:

```powershell
$suite = 'themes'
$suffix = "-b5-$suite-$([DateTime]::UtcNow.ToString('yyyyMMddHHmmss'))"
$out = New-Item -ItemType Directory -Force ".atl/$suffix"
$config = Join-Path $out.FullName 'tauri.conf.json'
@{ identifier = "com.mcsquad.arcade-visual-qa$suffix"; mainBinaryName = 'mcsquad-arcade-visual-qa' } |
  ConvertTo-Json -Compress | Set-Content $config -Encoding utf8
npm run tauri -- build --debug --no-bundle --config $config -- --locked
node tests/arcade-p4-visual.mjs $out.FullName $suffix $suite
```

Pasaron también `access`, `workspace`, `server`, `settings-recovery` y `launch-progress` (para las comparaciones visuales, copiar los JSON de referencia Electron de P4). El binario de la identidad de producto compiló sin sobreescrituras de configuración. Evidencia local: `.atl/block5-evidence/`. Los perfiles fueron de prueba, no una autenticación interactiva ni una partida real.
