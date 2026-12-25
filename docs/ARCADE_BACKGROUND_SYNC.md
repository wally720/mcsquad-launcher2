# Fondos remotos de Squad Arcade

**Estado: especificado; pendiente de implementar.** No modifica el orden de los bloques ni requiere publicar una versión para cambiar el catálogo una vez activada la función.

## Qué debe pasar al abrir

1. **Primero abre Arcade.** Sortea un fondo de la última galería válida en disco. Si todavía no hay ninguna, usa la galería incluida. No consulta Internet para mostrar la ventana, completar la intro ni habilitar los controles.
2. **Después de mostrar la primera vista interactiva normal** (bienvenida, acceso sin sesión o Inicio), programa una sola reconciliación en segundo plano, como tarea posterior al arranque. No espera Microsoft ni el botón Jugar. Si el arranque termina en la pantalla fatal, no inicia la sincronización y no altera ese fondo.
3. **La sesión abierta conserva su fondo.** Un catálogo nuevo se usa en la siguiente apertura, sin parpadeos ni cambios al navegar o aplicar temas. Una descarga lenta no bloquea la interfaz ni compite con una preparación de Minecraft: la sincronización debe ceder y reintentarse en una apertura posterior si no termina.

## Fuente remota y operación del catálogo

Preferencia inicial: alojar un catálogo estático por HTTPS, por ejemplo en un repositorio de contenido de GitHub separado del código. El launcher solo lee una URL configurada; no enumera carpetas ni necesita cuenta, API de proveedor o credenciales de edición. La ubicación queda sin decidir. Drive solo sería candidato si puede ofrecer el mismo contrato: enlaces directos, estables y de solo lectura, sin autenticación del usuario.

- Un manifiesto JSON pequeño define un **catálogo completo**, no cambios parciales. Incluye versión de esquema, estado explícito (`active` o `disabled`) y entradas con identificador único, ruta relativa inmutable, tamaño y SHA-256 del JPEG. Una publicación `active` vacía se rechaza; `disabled` con lista vacía es la forma deliberada de retirar todos los fondos gestionados.
- Para **agregar o reemplazar**, subir primero el JPEG con una ruta nueva si cambian sus bytes y actualizar el manifiesto al final. Para **retirar**, quitar la entrada del manifiesto; no hace falta borrar el objeto remoto en ese mismo paso. Se puede conservar un objeto antiguo temporalmente para revertir un cambio o completar descargas en curso.
- La galería incluida sirve para la primera apertura sin caché. Después de adoptar un catálogo, los fondos retirados no se reintroducen desde los 37 originales. Si se deshabilita expresamente el catálogo, Arcade usa un fondo de reserva incluido, separado del catálogo dinámico. Se conserva el estado deshabilitado para que funcione también sin red.

## Reconciliación local

- Reutilizar el cliente HTTP de Rust y el directorio de caché de la aplicación, en un espacio exclusivo para fondos. El renderer solo recibe imágenes ya validadas; no carga URLs del manifiesto ni requiere ampliar globalmente el CSP.
- Validar primero el manifiesto entero y los orígenes HTTPS permitidos, incluidos los destinos de redirección. Rechazar rutas que salgan de la raíz, esquemas desconocidos, identificadores duplicados y contenido que exceda límites documentados de archivos, bytes o dimensiones. Validar tamaño, SHA-256, formato y decodificación antes de aceptar un JPEG. Usar descargas temporales, concurrencia baja y tiempos de espera acotados.
- Descargar solo los objetos ausentes, modificados o dañados. Si todos los fondos del catálogo nuevo están disponibles y son válidos, activar el nuevo índice de forma atómica. Solo después se pueden borrar archivos **gestionados** que ya no estén referenciados y que ninguna ventana esté usando. Nunca tocar los recursos empacados, carpetas del usuario, ajustes, cuentas ni archivos del juego.
- Sin red, servidor inaccesible, respuesta incompleta, manifiesto inválido, disco lleno o cierre a mitad de descarga: conservar el último estado válido y no borrar nada por inferencia. Coordinar activación y limpieza si hay dos instancias; un fallo de limpieza puede reintentarse sin invalidar el catálogo activo.

## Criterios de aceptación

| Caso | Resultado esperado |
| --- | --- |
| Primer arranque sin Internet, sin cuenta | Arcade abre normalmente; sortea una imagen incluida. |
| Red lenta o bloqueada; intro omitida o visible | Primera vista interactiva y controles sin esperar la sincronización; exactamente una tarea por apertura normal, sin login. |
| Catálogo sin cambios / nuevo JPEG / reemplazo | Sin descarga de JPEG válidos ya presentes; solo se transfieren los nuevos o cambiados. El fondo actual no cambia y el próximo sorteo usa el catálogo actualizado. |
| Se retira un fondo usado por una ventana abierta | Ya no es elegible en nuevas aperturas; la ventana actual no pierde su fondo. La copia gestionada se limpia cuando deja de estar en uso. |
| Catálogo vacío accidental / deshabilitación explícita | El vacío inválido no borra nada. Solo la deshabilitación válida deja de usar la galería dinámica y activa el fondo de reserva en aperturas posteriores. |
| Fallo de descarga, hash incorrecto, imagen inválida, ruta externa, cierre o dos instancias | No se activa un catálogo parcial y se conserva la última copia válida. |

**Fuera de este trabajo:** implementación, elección del alojamiento o URL, publicación de recursos y cambios en el instalador. Antes de activar la función, fijar el destino y los límites; probar primero con un servidor de prueba y perfiles aislados de Windows.
