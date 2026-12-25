# QA de Jugar en Linux y macOS

La prueba valida que **Jugar** abra Minecraft NeoForge 1.21.1 y que el cierre normal retire los argumentos de sesión. Necesita un escritorio gráfico, Java 21 y una cuenta de QA con Minecraft Java. No inicia sesión en CI ni se conecta a un servidor de juego.

## Preparar el perfil

Descarga el artefacto de **QA** de la rama de trabajo y extrae el ZIP de GitHub Actions:

| Sistema | Artefacto | Preparación |
|---|---|---|
| Ubuntu x64 | `native-play-linux-deb-X64` | Instala el `.deb` local con `sudo apt install ./archivo.deb`. |
| macOS ARM64 | `native-play-macos-dmg-ARM64` | Abre el `.dmg` y copia **MCSquad Launcher Arcade QA.app** a Aplicaciones. |

Son paquetes de depuración, no releases. El paquete macOS lleva firma ad hoc, no firma de distribución ni notarización. Si el equipo no permite abrirlo, compila desde el mismo commit sin cambiar la política del equipo.

Instala Java 21. El launcher busca en `JAVA_HOME`, `PATH` y los directorios de instalación habituales del sistema. Si usas una instalación en otra ruta, define `JAVA_HOME` y comprueba que `"$JAVA_HOME/bin/java" -version` informe Java 21 antes de ejecutar el binario. En Linux también se necesita WebKitGTK 4.1.

Define el perfil en la terminal desde la que vas a abrir el launcher:

```sh
# Linux
export XDG_DATA_HOME=$(mktemp -d)
profile="$XDG_DATA_HOME/com.mcsquad.launcher.qa-native-play"
```

```sh
# macOS
profile="$HOME/Library/Application Support/com.mcsquad.launcher.qa-native-play"
```

Crea los ajustes antes del primer arranque; este comando no sobrescribe un archivo existente:

```sh
mkdir -p "$profile"
(set -C; printf '[game]\nauto_connect = false\nlaunch_detached = false\n' > "$profile/settings.toml")
```

Si los ajustes ya existen, comprueba manualmente que ambos valores sean `false` antes de seguir. El identificador separa los archivos del launcher habitual, pero no separa las credenciales del mismo Client ID y usuario en el almacén del sistema. Usa sólo la cuenta de QA.

## Ejecutar y verificar

1. Desde la misma terminal donde configuraste el perfil, ejecuta `mcsquad-launcher-qa` en Linux o `"/Applications/MCSquad Launcher Arcade QA.app/Contents/MacOS/mcsquad-launcher-qa"` en macOS. Inicia sesión manualmente en el navegador y confirma que la cuenta aparece como activa.
2. Pulsa **Jugar**. Espera hasta que se abra la ventana de Minecraft NeoForge 1.21.1. La primera preparación descarga los archivos en el perfil nuevo.
3. Desde otra terminal, comprueba que existe un directorio de argumentos de sesión sin abrir su contenido. Define `profile` con la misma ruta de la primera terminal:

   ```sh
   find "$profile" -type d -name 'mcsquad-session-*' -prune -print
   ```

4. Cierra Minecraft desde su ventana. El launcher debe mostrar «Minecraft se cerró.». Repite el comando: no debe emitir ninguna ruta de sesión.

Registra en `PROGRESS.md` el commit, SO y arquitectura, versión de Java, si se abrió Minecraft y el número de directorios durante y después (`1 → 0`). Si falla, registra sólo el mensaje del launcher. No incluyas nombres de cuenta, argumentos, tokens, URLs de retorno ni registros de autenticación.
