# Instrucciones permanentes para Codex
- Dirección vigente de interfaz (ADR-007): leer docs/ARCADE_ROADMAP.md y docs/FRONTEND_AUDIT.md antes de implementar. Trabajar en codex/port-frontend-original. Portar presentación original autorizada antes de conectar IPC; no continuar la reconstrucción A–D ni copiar código excluido.
- Trabajar exclusivamente en este repositorio. Clonar referencias originales en modo de consulta; nunca escribir en ellas. Excluir MCSquadDEV.
- Informar directorio absoluto, rama, HEAD y estado git al iniciar. No sobrescribir cambios ajenos.
- Leer docs/ARCHITECTURE.md, DECISIONS.md, MIGRATION_PLAN.md, PARITY_MATRIX.md, QA_POLICY.md y PROGRESS.md. Mantener decisiones trazables; no cambiar stack por preferencia personal.
- Ejecutar fases en orden, actualizar tareas y evidencias, continuar autónomamente cuando no exista bloqueo real. Ante credenciales, licencias dudosas, operaciones destructivas o publicación, solicitar autorización.
- Preservar Squad Arcade, composición, recursos, animaciones, idiomas y comportamiento. No rediseñar ni crear interfaces genéricas. No convertir todo JS a TS por obligación.
- Implementar Rust propio compatible con Nebula; no copiar código de terceros sin verificar licencia. Mantener contratos y semántica classpath:false, módulos NeoForge, Java y rutas.
- Validar versiones y licencias; bloquear dependencias con lockfiles. No introducir frameworks adicionales sin ADR justificado. No Craft Anything ni Rust Anything como requisitos.
- Guardar progreso y realizar commits pequeños por funcionalidad y al terminar cada bloque (o antes de agotar contexto); push a rama de trabajo tras verificar. No force-push. Registrar SHA, pruebas, pendientes y siguiente paso en PROGRESS.md. No declarar éxito sin evidencia.
- QA incremental por defecto; integral solo para revisión de candidato o cambio transversal justificado. No repetir evidencias válidas. No exponer tokens OAuth, datos personales ni secretos en logs, fixtures o commits.
- No publicar releases ni fusionar cambios de implementación a main sin aprobación. Abrir PR con evidencias cuando corresponda.

## Arranque
Comenzar fase 0: inventario completo del launcher v1.1.12, fijar commits de referencias, conseguir distribución real saneada, capturar comportamiento y baseline. Después ejecutar fases según criterios de cierre. Medir esfuerzo y tokens si el entorno ofrece datos; marcar desconocidos. No inventar métricas.

## Reglas definitivas de publicación
Licencia MIT para código propio; respetar licencias y avisos de terceros. No copiar código incompatible; implementar desde referencias funcionales. Primera instalación manual: no implementar importación ni transición automática desde Electron. Usar Tauri Updater oficial con paquetes completos firmados; no implementar deltas. GitHub Actions publica en Releases de este repositorio público, con una fuente de versión y secretos protegidos. No publicar sin aprobación.

## Identidad independiente y código original (obligatorio)
Implementar el backend en Rust desde cero, utilizando Helios Core y Helios Launcher únicamente como referencias funcionales, sin copiar su código. No trasladar referencias a Helios ni a su creador al código, identificadores, paquetes, comentarios, diagnósticos, interfaces, metadatos o artefactos del producto. Mantener la identidad MCSquad y la compatibilidad con los manifiestos de Nebula; no modificar Nebula. Las referencias de investigación pueden permanecer en documentación técnica. No eliminar avisos legales obligatorios: sustituir cualquier recurso cuya atribución resulte incompatible con este requisito. Antes de publicar, auditar código y artefactos para comprobar estas condiciones y documentar excepciones estrictamente legales. Licencia MIT para código propio.
