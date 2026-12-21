# Fase 0 · Evidencias de MCSquad v1.1.12

Referencias de consulta fijadas el 21 de diciembre de 2026 (UTC). Las copias locales están en `/workspace/references` con el push deshabilitado.

| Referencia | Versión | SHA |
|---|---|---|
| [MCSquad](https://github.com/wally720/MCSquad/tree/bb83228f65b2aaee4faa44af55bb48462ebf60a7) | v1.1.12 · Electron 45.5.0 fijado en fuente | `bb83228f65b2aaee4faa44af55bb48462ebf60a7` |
| [Nebula](https://github.com/wally720/Nebula/tree/d5ff3fe511fc07491a381de1b1149081e46035e1) | 0.1.0 según package.json | `d5ff3fe511fc07491a381de1b1149081e46035e1` |
| [Helios Core](https://github.com/dscalzi/helios-core/tree/b79c8fb3b0aefaf729d569f90a0c8eeac2e1e1ed) | v2.3.0 | `b79c8fb3b0aefaf729d569f90a0c8eeac2e1e1ed` |
| [Distribution Types](https://github.com/dscalzi/helios-distribution-types/tree/7b590e6ea304e4dfcc18fa41c2d398c5b6215525) | v1.3.0 | `7b590e6ea304e4dfcc18fa41c2d398c5b6215525` |

El árbol `app/` contiene 6 CSS (138 171 bytes), 8 EJS (56 875 bytes), 10 JS en `assets/js/scripts` (206 602 bytes) y 13 JS directamente en `assets/js` (103 685 bytes), para un total de 37 archivos y 505 333 bytes con este alcance. Las traducciones cargan `en_US.toml` primero y aplican `_custom.toml` encima. El texto visible en las pantallas capturadas es español.

## Distribución

HTTP 200 desde la URL de producción de `app/assets/js/distromanager.js`. La respuesta tenía 80 469 bytes y SHA-256 `7436af3e8ed3f0add63167091bef5dca1a53bfd74ac0e45dd1de94fa48f8842f`.

El catálogo 1.0.116 incluye un servidor versión 5.1, Minecraft 1.21.1 y Java 21 (`>=21 <22`). Hay 118 módulos de primer nivel y 170 en total. El cargador del catálogo está representado por `ForgeHosted`; hay 5 entradas con `classpath: false`, 4 mods explícitamente opcionales, 19 artefactos con rutas explícitas y un módulo `File` sin MD5. No se observó 26.4.1 en esta consulta.

La [distribución saneada](fixtures/distribution-v1.0.116.sanitized.json) sustituye las direcciones por dominios reservados, reemplaza IDs y nombres operativos, rutas particulares, datos de Discord y valores MD5. Conserva el puerto explícito, tipos, presencia de campos, tamaños, anidamiento, versión y sintaxis de las coordenadas. Sirve para pruebas de carga y resolución de contratos. La prueba de descargas requerirá artefactos de prueba con hashes calculados para esos archivos.

El lector del original 2.3.0 aceptó ambos JSON. Una comparación recursiva verificó 170 módulos por catálogo, los mismos tipos y profundidad, indicadores de classpath y opcionalidad, sintaxis de coordenadas, presencia de rutas y MD5, tamaños, puerto explícito y Java efectivo. El script y el original están en `/workspace/references/evidence/`.

## Prueba repetible del lector original

Ejecutar con Node y las dependencias instaladas con el lockfile original en una copia desechable. Los siete casos pasan con el catálogo saneado y el lector 2.3.0 sobre HTTP local. Cubren escritura de caché tras respuesta válida; raíces, Java y módulos; respaldo por HTTP 404 y por JSON remoto malformado; respaldo en memoria al refrescar con caché corrupta; error de inicio con ambas fuentes corruptas; y catálogo local separado en modo de desarrollo. Este script es una referencia de QA para reproducir los casos de F2.

```sh
MCSQUAD_REFERENCE=/workspace/references/evidence/source-qa \
MCSQUAD_QA_SCRATCH=/workspace/references/evidence \
node --test docs/fixtures/verify-original-distribution.cjs
```

## Metadatos de lanzamiento

| Manifiesto | Resultado observado | SHA-256 |
|---|---|---|
| Minecraft 1.21.1 | Java 21, 97 bibliotecas; SHA-1 contrastado con el índice de Mojang | `1f5f480e653e64eef1a7b68641b7c28dbf3b2a7f2884847a9058c21a7919d991` |
| NeoForge 21.1.248 | Hereda 1.21.1, clase principal `cpw.mods.bootstraplauncher.BootstrapLauncher`, 47 bibliotecas declaradas; tamaño y MD5 contrastados con el catálogo | `2efcab9382329f83752e8b8b42a4c6b17cec28a5684c6462bef8466e4b259bd9` |
| Minecraft 26.4.1 | Existe en el índice de Mojang, Java 25 y 115 bibliotecas; SHA-1 contrastado con el índice. Sin entrada correspondiente en el catálogo de producción observado. | `357e97fcea9159ae972397c8dcc6936b54725a203f9058f92cff145f87b4fcf2` |

Se ejecutó el constructor de argumentos original con los manifiestos 1.21.1 y 21.1.248, el catálogo real, preferencias controladas, JAR nativos vacíos y una cuenta sintética. Produjo 66 argumentos, 83 rutas en classpath y 8 en module path. La prueba verificó la clase principal, la ausencia del JAR vanilla y de los cinco módulos marcados `classpath: false` en classpath, y los argumentos FML para una lista de prueba con los 98 mods declarados. La lista ejercita el generador de archivos; la selección real de mods habilitados sigue pendiente.

La captura redactada y el script de caracterización se conservan en `/workspace/references/evidence/`. SHA-256 de `launch-arguments.redacted.json`: `7ad6607d577749d6ffabcdd8bf0e4b8df9843ffe180c9935e4d6b2d420c89fe7`. La ejecución real de Java se observó después en Windows; no se inspeccionaron los nativos extraídos.

## Instaladores y arranque original

Tamaños de los activos en la [release v1.1.12](https://github.com/wally720/MCSquad/releases/tag/v1.1.12).

| Plataforma | Bytes | Evidencia |
|---|---:|---|
| Linux x64 AppImage | 119 543 515 | Descarga, tamaño y SHA-512 contrastados con `latest-linux.yml`; ejecución del AppRun extraído |
| Windows x64 EXE | 139 467 076 | Tamaño de metadatos de GitHub Release |
| macOS x64 DMG | 137 755 036 | Tamaño de metadatos de GitHub Release |
| macOS ARM64 DMG | 134 647 364 | Tamaño de metadatos de GitHub Release |

Debian 13 x86_64 en Cloud, Xorg con pantalla virtual de 1920×1080, escala forzada 1 y ventana de 980×552. Perfil XDG desechable. La ejecución con perfil vacío mostró el error fatal de distribución. El mismo binario con el JSON real en `$XDG_CONFIG_HOME/MCSquad Launcher/distribution.json` mostró la intro hasta «Launcher listo». Pulsar «Continuar» llevó a las opciones de inicio de sesión. El origen del fallo al recuperar el catálogo desde el binario queda por aislar. No había un dispositivo de audio funcional en Xorg.

| Captura local bajo `/workspace/references/evidence/` | SHA-256 |
|---|---|
| `baseline-error-distribucion.png` | `67d3ce7aabec5046503adc65156f55b82d0d9acac23c4ac77b9274af29e88904` |
| `baseline-intro.png` | `a070ba7910f8ca32bb7afde6fc1eef1aea5ab75b93a643d2a21899830e185579` |
| `baseline-login.png` | `14218528032fcca22554f1408f4a12f1bd55285509dd11e144bd719f30346b82` |

Tres ejecuciones con perfiles XDG nuevos y caché de distribución sembrada. El tiempo se midió desde la invocación de AppRun hasta que apareció el borde naranja del botón «Continuar» en la intro («Launcher listo»), con sondeo de 200 ms más el tiempo de captura. Dos segundos después de detectar el botón se sumó el PSS de todos los procesos descendientes y el principal leyendo `/proc/PID/smaps_rollup`. El script de medición está en `/workspace/references/evidence/baseline-perf.py`.

| Ejecución | Tiempo a intro lista | PSS total | Procesos |
|---|---:|---:|---:|
| 1 | 8,37 s | 399 375 KiB | 8 |
| 2 | 6,55 s | 400 808 KiB | 8 |
| 3 | 6,45 s | 394 924 KiB | 8 |
| Mediana | 6,55 s | 399 375 KiB | 8 |

La prueba conserva la caché de distribución local de un arranque normal. La latencia observada incluye el intento de actualización del catálogo. Una muestra separada en la pantalla de inicio de sesión fue de 360 665 KiB PSS en 8 procesos. Falta medir reparación bajo las mismas condiciones. Las capturas permanecen en Cloud mientras se verifica la redistribución de recursos.

## Licencias y acceso a flujos

La licencia del proyecto nuevo cubre su código propio. El aviso del original corresponde al instalador Windows v1.1.11 y advierte que las fuentes Avenir y Ringbearer, el arte y el audio aún requieren confirmar su procedencia y autorización de redistribución. Aplicar esta revisión por recurso a v1.1.12 antes de incorporar recursos. La inspección local confirmó doce TTF Avenir con copyright Linotype GmbH (2007) y Ringbearer 1.00 con copyright Pete Klassen (2002). Los TTF inspeccionados carecen de campos OpenType de descripción y URL de licencia. El WAV dura 3,75 s y no trae etiquetas de procedencia según ffprobe. La licencia MIT del original exige preservar sus avisos cuando correspondan.

Nebula declara MIT. Helios Core 2.3.0 declara LGPL-3.0-only y Distribution Types 1.3.0 declara UNLICENSED. Ambos sirven como referencias de comportamiento. El auditor del producto nuevo deberá comprobar exclusión de estos componentes y de PackXZExtract, cuyo permiso de redistribución tampoco figura verificado en el aviso original. [Aviso del proyecto original](https://github.com/wally720/MCSquad/blob/bb83228f65b2aaee4faa44af55bb48462ebf60a7/THIRD_PARTY_NOTICES.md)

El usuario completó el ingreso interactivo de Microsoft en un perfil aislado de Windows; el resultado positivo se detalla abajo. La captura del proceso Java debe excluir tokens, UUID, nombres de cuenta y rutas personales. En el análisis estático, `processbuilder.js` distingue ramas hasta 1.12 y desde 1.13, resuelve argumentos del cargador, reglas del SO, nativos y classpath. Queda por comprobar el comando efectivo y su relación con los artefactos del catálogo.

## Cuenta y lanzamiento real en Windows

Release Windows x64 v1.1.12 (139 467 076 bytes), contrastada con el SHA-512 de `latest.yml` y extraída sin ejecutar el instalador. Se ejecutó el código original de la release con un arranque de QA que redirigió las rutas de Electron, sesión y datos del juego a un perfil aislado.

El usuario completó el ingreso de Microsoft de forma manual. El perfil quedó con una cuenta seleccionada y mostró el inicio de Squad Arcade con «Jugar». El juego real abrió una ventana «Minecraft NeoForge* 1.21.1». Se observó `cpw.mods.bootstraplauncher.BootstrapLauncher`, 73 argumentos de Java, 82 entradas en classpath, 8 en module path, un directorio de juego aislado y ausencia de argumentos de autoconexión. Sólo se registraron esos datos; no se guardó el comando sin redactar, credenciales, nombres o identificadores de cuenta.

Quedan pendientes cancelación, renovación, cambio de cuenta y cierre de sesión, además de las pantallas autenticadas que no se recorrieron. La ejecución real no sustituye la prueba sintética de exclusiones de classpath. La reparación del original quedó sin ejecutar; se repuso el archivo de prueba que se había apartado. La revisión de licencias de recursos permanece abierta.
