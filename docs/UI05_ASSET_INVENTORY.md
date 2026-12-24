# UI-05 · Recursos de la pantalla principal de Squad Arcade

**Actualización del bloque 4:** el titular autorizó expresamente el uso y la redistribución de los recursos de su launcher original, incluidas las fuentes, y confirmó que los recursos de terceros cuentan con autorización. Se conserva la separación de código heredado; la tabla siguiente es histórica.

**Se puede recuperar la composición y el comportamiento con código propio. No se verificó permiso de redistribución para los seis archivos gráficos que referencia directamente la pantalla ni para las fuentes y fondos heredados.** No copiar estos archivos al repositorio, al bundle ni a artefactos de QA hasta resolver cada permiso. Una versión de trabajo sin esos recursos no acredita paridad visual.

Referencia de solo lectura: [MCSquad v1.1.12, `bb83228`](https://github.com/wally720/MCSquad/tree/bb83228f65b2aaee4faa44af55bb48462ebf60a7). El inventario parte de `app/landing.ejs` y sigue las dependencias de la pantalla autenticada en `app.ejs`, las hojas de estilo y los scripts de interfaz. Los [avisos del original](https://github.com/wally720/MCSquad/blob/bb83228f65b2aaee4faa44af55bb48462ebf60a7/THIRD_PARTY_NOTICES.md) describen el instalador 1.1.11: sirven para identificar riesgos, no como autorización para v1.1.12.

| Recurso | Evidencia de uso | Tratamiento |
|---|---|---|
| Sello `assets/images/SealCircle.png` | `landing.ejs`: marca y marcador de servidor; `squad-arcade.js`: respaldo si el catálogo no trae icono. | Retenido. Falta evidencia del titular y del permiso para distribuir el archivo exacto y usar la marca. |
| `assets/images/icons/{github,discord,instagram,x,youtube}.svg` | Cinco enlaces en el pie de `landing.ejs`. `link.svg` existe pero no se referencia ahí. | Retenidos. No se verificó origen ni permiso de esos SVG; si se sustituyen con recursos oficiales, comprobar también las condiciones de marca. |
| Avenir Book y Medium; Ringbearer | `squad-arcade.css` usa Book y Medium. `launcher.css` declara ambas y Ringbearer; eso no demuestra que Ringbearer se use directamente en Arcade. El árbol contiene 12 variantes Avenir y un TTF Ringbearer. | Retenidas. Los avisos no acreditan permiso de redistribución de los binarios. Las fuentes del sistema permiten desarrollar sin copiarlos, pero no cerrar fidelidad tipográfica. |
| `assets/images/backgrounds/0.jpg` a `36.jpg`; JPEG en línea | `launcher.css` referencia `0.jpg`; `uibinder.js` cambia el fondo por `bkid`. `app.ejs` incluye además un JPEG embebido. | Retenidos: sin permiso verificado para las imágenes exactas. Diferenciar estos binarios del fondo Arcade generado con gradientes, cuadrícula y variables CSS, que puede reconstruirse sin ellos. Verificar la relevancia de cada fondo en la comparación visual. |
| Composición, temas, textos, transiciones y foco | Véase la [clasificación por archivo](FRONTEND_AUDIT.md). | Portar únicamente bloques originales autorizados de MCSquad; separar Electron y código excluido. No extender permisos de código al arte, fuentes o audio. |
| Animación y visor 3D | El lockfile original declara MIT para `animejs@4.5.0` y `skinview3d@3.4.2`; figura lo mismo en sus avisos de dependencias. | Candidatos de terceros, no incluidos en este bloque. Antes de incorporarlos, verificar los avisos de los paquetes exactos y dependencias distribuidas, conservarlos y fijar versiones en el lockfile. |
| Icono de servidor y avatar | `squad-arcade.js` usa un icono procedente del catálogo y solicita imagen 3D o respaldo estático a `mc-heads.net`. | Son recursos remotos, no permisos para empaquetarlos. Revisar las condiciones del servicio y el envío del identificador de cuenta antes de conectar el avatar. |
| `assets/audio/intro-tormenta-arcade.wav` | El archivo está en el árbol; `landing.ejs` no lo referencia. | Tratar en UI-03 (intro), no en UI-05. Sin permiso acreditado en los avisos originales. |

## Verificación y siguiente corte

- `git show <SHA>:app/landing.ejs` y `git cat-file -e <SHA>:app/<ruta>` en la referencia verificaron **6 referencias gráficas locales únicas**: un sello y cinco SVG. `git ls-tree` verificó **37 fondos JPG**; el alcance visual es mayor que la lista de referencias estáticas de la plantilla.
- No se importaron archivos, paquetes ni artefactos. No se abrió una cuenta ni se ejecutó Minecraft para este inventario.
- Siguiente: acreditar procedencia por bloque según [P0](ARCADE_ROADMAP.md). No reconstruir la interfaz ni publicar recursos sin permiso.

## Tipografías · Verificación del bloque 4

- En los metadatos de `bb83228`, Avenir Book y Medium figuran como Linotype GmbH (2007), versión `8.0d5e4`. No se encontró un permiso del proyecto para distribuir esos archivos dentro del launcher. [Monotype distingue el uso de escritorio de la incorporación de fuentes a software distribuido](https://support.monotype.com/en/articles/7872341-licensing).
- `ringbearer.ttf` se identifica como Ringbearer 1.00 de Pete Klassen (2002). [El autor](https://www.thehutt.de/tolkien/fonts/ringbearer/readme.html) condiciona la redistribución gratuita al archivo original completo y no permite uso comercial ni modificación. El TTF suelto de la referencia no acredita permiso para este paquete.
- Con la autorización expresa del titular, el corte de cierre incorpora solamente Avenir Book, Avenir Medium y Ringbearer en sus binarios originales, además del fondo `33.jpg` de la referencia fatal y el gráfico de espera de Microsoft. Los archivos se extrajeron de `bb83228` en modo de consulta y se conservaron sus avisos. No se copiaron los controladores viejos ni el resto de la galería.
