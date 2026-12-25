# Windows: comparación directa del launcher original y el candidato

Se midió el cambio completo de cliente, no solo la optimización entre dos builds de Tauri del bloque 8.

## Resultados

| Métrica (medianas salvo tamaño) | Electron v1.1.12 | Candidato Tauri | Diferencia |
|---|---:|---:|---:|
| Primera apertura con perfil de navegador nuevo | 2274 ms | 2688 ms | +414 ms (+18 %) |
| Reapertura con ese perfil | 2795 ms | 2417 ms | −378 ms (−14 %) |
| Memoria privada en la primera apertura | 223,6 MiB | 207,2 MiB | −16,3 MiB (−7 %) |
| Memoria privada al reabrir | 224,3 MiB | 207,2 MiB | −17,1 MiB (−8 %) |
| Working set agregado al reabrir | 380,9 MiB | 364,9 MiB | −16,0 MiB (−4 %) |
| Tamaño del archivo de instalación Windows x64 | 139 467 076 B | 18 895 065 B | −86,5 % |

El tamaño compara el [instalador de release original medido en F0](F0_EVIDENCE.md#cuenta-y-lanzamiento-real-en-windows) y el [NSIS de QA sin firma de producción](WINDOWS_CANDIDATE_AUDIT.md#mediciones), no tamaño instalado ni dos releases finales equivalentes.

| Tiempo en ms por par (1 → 5) | Electron | Tauri |
|---|---|---|
| Perfil de navegador nuevo | 3100, 2285, 1949, 2274, 1945 | 4327, 2697, 2671, 2688, 2661 |
| Reapertura | 2882, 2819, 2446, 2795, 2446 | 2418, 2420, 2417, 2391, 2414 |

**Lectura:** Tauri fue más lento en las cinco primeras aperturas (+412 a +1227 ms por par) y más rápido en las cinco reaperturas (−29 a −464 ms). Se conservó incluido el primer par, más lento en ambos clientes. En este entorno la señal a favor está en tamaño, memoria y reapertura, no en la primera apertura. No se atribuye todavía el coste inicial a un tramo concreto de WebView2 o del launcher.

Esto no mide arranque con catálogo en línea, OAuth, tiempo hasta iniciar Minecraft o reparar un pack real. No modifica los requisitos de auditoría ni autoriza publicar.

## Método

- Misma máquina: Windows 11 Pro x64 (26300), Ryzen 7 5700X, 31,9 GiB. Original v1.1.12 desde la exportación exacta de `bb83228`, ejecutada con su Electron 45.5.0 y un envoltorio solo para sembrar un perfil aislado. Candidato `82cdc30`: frontend normal incrustado en build optimizado con lockfile, WebView2 159.0.4402.78. No se ejecutaron los instaladores para el contraste de arranque.
- Ambos con el mismo catálogo saneado en disco, sin cuenta, sin intro ni audio, movimiento reducido y proxy local que rechaza las solicitudes de distribución. Sin fijar el fondo de la sesión ni vaciar cachés del SO. Se dejó la geometría predeterminada de cada cliente: 982 × 554 CSS en Electron y 980 × 552 en Tauri, ambos al 125 %.
- Cinco pares por condición. Cada par crea perfiles de navegador nuevos, luego reabre cada cliente con el mismo perfil. El orden de clientes alterna por par. En Tauri el perfil de aplicación QA conserva ajustes y catálogo sembrados; se renovó **el perfil WebView2** en cada primera apertura. No equivale a cinco arranques tras reiniciar Windows ni a cinco instalaciones limpias.
- Desde lanzar el proceso hasta Microsoft visible y habilitado, con sondeo CDP de 60 ms. Dos segundos después se mide la memoria del proceso y sus descendientes (cuatro procesos Electron, siete Tauri). La memoria privada no incluye páginas compartidas; el working set agregado puede contarlas varias veces.

## Repetir

Exportar `bb83228` fuera del árbol de referencia de solo lectura, preparar sus dependencias fijadas y Electron 45.5.0 como en [la prueba original](UI05_ARCADE_A.md#reproducir). Compilar el candidato con el frontend normal, modo optimizado, `--locked` y una configuración QA cuyo `identifier` sea `com.mcsquad.arcade-visual-qa-b8-compara`. No usar binarios con identidad de producción ni con un perfil QA existente.

```powershell
node tests/windows-startup-comparison.mjs RUTA_REFERENCIA RUTA_EXE_TAURI RUTA_SALIDA -b8-compara
```

El puerto local 8451 y la ruta de perfil QA deben estar libres. `RUTA_SALIDA` debe existir. El script genera `samples.json` y trazas en una carpeta única. Evidencia local de esta corrida: `.atl/b8-comparison/startup-N3Qrgi/samples.json`. No se incluyen perfiles ni capturas en Git.
