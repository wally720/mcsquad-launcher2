# QA de Jugar en Linux y macOS

La prueba valida que **Jugar** abra Minecraft NeoForge 1.21.1 y que el cierre normal retire los argumentos de sesión. Necesita un escritorio gráfico, Java 21 y una cuenta de QA con Minecraft Java. No inicia sesión en CI ni se conecta a un servidor de juego.

## Preparar el perfil

Descarga el artefacto `native-play-linux-X64` o `native-play-macos-ARM64` de una corrida de **QA** de la rama de trabajo. Extrae el `.tar.gz` en un directorio nuevo. No es un instalador ni un release; en macOS es un binario de depuración sin firma de distribución. Si el equipo no permite abrirlo, compila desde el mismo commit sin cambiar la política del equipo.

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

1. Ejecuta `./mcsquad-launcher` desde el directorio extraído. Inicia sesión manualmente en el navegador y confirma que la cuenta aparece como activa.
2. Pulsa **Jugar**. Espera hasta que se abra la ventana de Minecraft NeoForge 1.21.1. La primera preparación descarga los archivos en el perfil nuevo.
3. Desde otra terminal, comprueba que existe un directorio de argumentos de sesión sin abrir su contenido. Define `profile` con la misma ruta de la primera terminal:

   ```sh
   find "$profile" -type d -name 'mcsquad-session-*' -prune -print
   ```

4. Cierra Minecraft desde su ventana. El launcher debe mostrar «Minecraft se cerró.». Repite el comando: no debe emitir ninguna ruta de sesión.

Registra en `PROGRESS.md` el commit, SO y arquitectura, versión de Java, si se abrió Minecraft y el número de directorios durante y después (`1 → 0`). Si falla, registra sólo el mensaje del launcher. No incluyas nombres de cuenta, argumentos, tokens, URLs de retorno ni registros de autenticación.
