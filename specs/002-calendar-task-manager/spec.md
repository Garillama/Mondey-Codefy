# Feature Specification: Calendario Interactivo de Tareas Vinculadas a Proyectos

**Feature Branch**: `002-calendar-task-manager`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "Gestionar todas las tareas mediante un calendario interactivo (Mes, Semana, Día, Agenda y bandeja sin programar) donde cada tarea pertenece a un proyecto vinculado a una carpeta local."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Visualizar y registrar tareas por proyecto en el Calendario (Priority: P1)

Como usuario que organiza sus entregas diarias y semanales, quiero que la aplicación abra directamente en un calendario interactivo con vistas de Mes, Semana, Día y Agenda donde pueda crear tareas asociadas a cualquiera de mis proyectos activos, para visualizar en el tiempo qué debo entregar y a qué proyecto/carpeta corresponde cada trabajo.

**Why this priority**: Convierte al calendario en la superficie central del producto (Principio I) y conecta por primera vez las tareas con los proyectos y carpetas creados en la Fase 1.

**Independent Test**: Con al menos un proyecto activo creado, abrir la aplicación, verificar que inicia en la vista de Calendario, alternar entre Mes, Semana, Día y Agenda, crear una tarea haciendo clic en una fecha (o mediante el botón "Nueva tarea"), asignarle proyecto, título, prioridad y estado, reiniciar la aplicación y comprobar que la tarea aparece pintada con el color de su proyecto en la fecha elegida.

**Acceptance Scenarios**:

1. **Given** que existen proyectos activos registrados, **When** el usuario abre la aplicación, **Then** la vista predeterminada es el Calendario centrado en la fecha actual ("Hoy"), con controles para navegar (Anterior, Hoy, Siguiente) y cambiar entre las vistas **Mes**, **Semana**, **Día** y **Agenda**.
2. **Given** que el usuario hace clic en un día del calendario (o pulsa "Nueva tarea"), **When** ingresa el título "Configuración y validación de GA4, GTM y GSC", elige el proyecto "Ah Kim Pech", selecciona prioridad "Alta", estado "En proceso" y guarda, **Then** la tarea aparece inmediatamente en esa fecha identificada con el color del proyecto "Ah Kim Pech".
3. **Given** tareas programadas con día completo y tareas con bloque horario específico (hora de inicio y fin), **When** el usuario cambia a las vistas **Semana** o **Día**, **Then** las tareas de día completo aparecen en la franja superior del día y las tareas con horario se ubican en su bloque de horas correspondiente.

---

### User Story 2 - Bandeja "Sin programar" y reprogramación por arrastrar y soltar (Priority: P2)

Como usuario cuyas tareas a veces llegan sin fecha definida o cambian de día conforme avanza la semana, quiero contar con una bandeja lateral de tareas "Sin programar" y poder arrastrar tareas hacia el calendario o entre distintas fechas/horas, para planificar y ajustar mi carga de trabajo en segundos sin abrir formularios de edición.

**Why this priority**: Evita que existan tareas ocultas fuera del calendario y cumple la regla de que toda tarea sin fecha sea visible y arrastrable directamente hacia un día concreto.

**Independent Test**: Crear una tarea dejando vacía su fecha de entrega para que aparezca en la bandeja lateral "Sin programar", arrastrarla hacia un día del calendario comprobando que desaparece de la bandeja y queda agendada en ese día, moverla después a otro día mediante arrastrar y soltar, y finalmente quitarle la fecha para verificar que regresa a "Sin programar".

**Acceptance Scenarios**:

1. **Given** que el usuario crea una tarea sin especificar fecha de entrega, **When** guarda la tarea, **Then** esta se muestra en la bandeja lateral "Sin programar" con el color de su proyecto y su etiqueta de prioridad.
2. **Given** una tarea ubicada en la bandeja "Sin programar", **When** el usuario la arrastra y la suelta sobre el día 23 de diciembre en el calendario, **Then** la tarea adquiere como fecha de entrega el 23 de diciembre, se muestra en esa casilla del calendario y sale del conteo de "Sin programar".
3. **Given** una tarea ya programada en el calendario, **When** el usuario la arrastra a otra fecha (en vista Mes) o a otro bloque horario/día (en vistas Semana o Día), **Then** el sistema actualiza y persiste de inmediato la nueva fecha/hora sin perder ninguno de sus demás datos.

---

### User Story 3 - Panel de detalle de tarea, estados operativos y acceso a su carpeta (Priority: P3)

Como usuario que ejecuta el trabajo técnico de cada tarea, quiero abrir el detalle de cualquier tarea desde el calendario para consultar o editar sus notas/entregables, actualizar rápidamente su estado o prioridad y abrir con un clic la carpeta local del proyecto al que pertenece, para pasar de la planeación en el calendario a los archivos de trabajo sin fricción.

**Why this priority**: Conecta cada tarjeta del calendario con el flujo operativo real de trabajo (estados de avance, notas de entregables y carpeta en disco) y deja preparado el panel donde se integrará el arranque en Orca.

**Independent Test**: Hacer clic sobre una tarea del calendario para abrir su panel lateral/modal de detalle, cambiar su estado de "Sin iniciar" a "Hecho", editar sus notas y código de ticket, pulsar "Abrir carpeta del proyecto" confirmando que abre el directorio vinculado, y probar también la eliminación con confirmación.

**Acceptance Scenarios**:

1. **Given** una tarea visible en el calendario o en la bandeja "Sin programar", **When** el usuario hace clic en ella, **Then** se abre su panel de detalle mostrando título, clave de ticket opcional, proyecto asociado, ruta y salud de la carpeta heredada del proyecto, estado, prioridad, fecha/horario y notas completas.
2. **Given** el panel de detalle de una tarea, **When** el usuario cambia su estado (entre `Sin iniciar`, `En proceso`, `En revisión`, `Hecho`, `Bloqueada`, `Falta material` o `Cancelada`) o su prioridad (`Crítica`, `Alta`, `Media`, `Baja`), **Then** el cambio se refleja visualmente en la tarjeta del calendario de forma inmediata (incluyendo estilo distintivo de tarea completada para `Hecho`).
3. **Given** una tarea cuyo proyecto tiene estado de carpeta `Disponible`, **When** el usuario pulsa "Abrir carpeta" dentro del detalle de la tarea, **Then** el sistema abre el directorio local de ese proyecto en el explorador de archivos del sistema operativo.

---

### User Story 4 - Filtros por proyecto, estado, prioridad e identificación de tareas vencidas (Priority: P4)

Como usuario que maneja decenas de tareas repartidas entre varios proyectos, quiero filtrar el calendario y la bandeja lateral por proyecto, estado, prioridad o texto, y distinguir visualmente las tareas vencidas, para enfocarme solo en lo urgente o en un frente específico cuando lo necesite.

**Why this priority**: Al crecer el volumen de tareas (especialmente cuando se sincronicen tableros completos en la Fase 3), los filtros y alertas de vencimiento mantienen legible el calendario.

**Independent Test**: Registrar tareas en dos proyectos distintos con diferentes estados y una tarea con fecha pasada no completada; comprobar que la tarea pasada muestra indicador de "Vencida", filtrar por un solo proyecto verificando que el otro se oculta, activar "Ocultar completadas/canceladas" y buscar por palabra clave.

**Acceptance Scenarios**:

1. **Given** tareas pertenecientes a múltiples proyectos, **When** el usuario filtra por uno o más proyectos o escribe un término en el buscador del calendario, **Then** tanto la cuadrícula del calendario como la bandeja "Sin programar" muestran únicamente las tareas que cumplen los filtros activos.
2. **Given** una tarea con fecha de entrega anterior al día actual cuyo estado no es `Hecho` ni `Cancelada`, **When** se visualiza en el calendario o en la vista Agenda, **Then** la tarea presenta un indicador visual claro de **Vencida**.

---

### Edge Cases

- **Intento de crear tarea sin proyectos activos registrados:** Si el usuario aún no tiene ningún proyecto activo y pulsa "Nueva tarea" o hace clic en un día del calendario, el sistema muestra un aviso guiado con acción directa para ir a crear su primer proyecto vinculado a carpeta.
- **Días con alta concentración de tareas en vista Mes:** Cuando una celda diaria supera el espacio visible (por ejemplo, más de 3 tareas en el mismo día), muestra las primeras ordenadas por horario/prioridad y un botón `"+N más"` que despliega la lista completa del día.
- **Proyecto archivado con tareas existentes:** Al archivar un proyecto, sus tareas históricas no se pierden, pero se ocultan por defecto del calendario activo salvo que el usuario elija mostrar tareas de proyectos archivados; además, no se permite asignar tareas nuevas a proyectos archivados.
- **Eliminación de un proyecto que ya contiene tareas:** Si el usuario solicita eliminar definitivamente un proyecto que tiene tareas registradas, el diálogo de confirmación informa explícitamente el número de tareas asociadas que también se eliminarán del registro local (sin tocar jamás archivos en disco).
- **Validación de rango horario:** Si el usuario define hora de inicio y hora de fin para una tarea, el sistema valida que la hora de fin sea posterior a la de inicio antes de guardar.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El sistema DEBE establecer la superficie de **Calendario** como vista principal al iniciar la aplicación, conservando en la navegación lateral el acceso inmediato al módulo de **Proyectos** de la Fase 1.
- **FR-002**: El sistema DEBE ofrecer cuatro modos de visualización del calendario: **Mes**, **Semana**, **Día** y **Agenda** (lista cronológica agrupada por fecha), junto con navegación `Anterior`, `Hoy` y `Siguiente`.
- **FR-003**: El sistema DEBE permitir crear tareas vinculadas obligatoriamente a un proyecto activo, capturando: título obligatorio (1 a 160 caracteres), clave de ticket opcional (hasta 40 caracteres), estado, prioridad, modalidad de fecha (`Sin fecha`, `Día completo` o `Bloque con hora de inicio y fin`) y notas/entregables opcionales (hasta 4,000 caracteres).
- **FR-004**: El sistema DEBE soportar los siguientes estados operativos de tarea para mantener coherencia con los tableros de seguimiento del equipo: `Sin iniciar` (predeterminado), `En proceso`, `En revisión`, `Hecho`, `Bloqueada`, `Falta material` y `Cancelada`.
- **FR-005**: El sistema DEBE soportar cuatro niveles de prioridad por tarea: `Crítica`, `Alta`, `Media` (predeterminada) y `Baja`.
- **FR-006**: Cada tarjeta de tarea en el calendario y en la bandeja lateral DEBE mostrar visualmente el color identificador de su proyecto, su título, un indicador de su estado/prioridad y distinción visual cuando esté `Vencida` o en estado `Hecho`/`Cancelada`.
- **FR-007**: El sistema DEBE mostrar una bandeja lateral colapsable denominada **"Sin programar"** que liste todas las tareas activas sin fecha asignada, mostrando su conteo total.
- **FR-008**: El sistema DEBE permitir programar y reprogramar tareas mediante **arrastrar y soltar** (*drag & drop*): desde la bandeja "Sin programar" hacia cualquier día/hora del calendario, entre días u horarios dentro del calendario, y permitir desprogramar una tarea para devolverla a "Sin programar".
- **FR-009**: Al seleccionar cualquier tarea, el sistema DEBE abrir un panel de detalle que permita consultar y editar todos sus campos, cambiar rápidamente su estado o prioridad, eliminar la tarea previa confirmación, y visualizar/abrir la carpeta local heredada de su proyecto (o mostrar aviso si la carpeta del proyecto requiere relocalización).
- **FR-010**: El sistema DEBE permitir filtrar en tiempo real las tareas visibles en el calendario y en la bandeja "Sin programar" por: proyecto(s), estado(s), prioridad, opción rápida para ocultar tareas finalizadas (`Hecho`/`Cancelada`) y búsqueda textual sobre título, ticket o notas.
- **FR-011**: Todas las tareas y sus cambios de programación DEBEN persistir localmente en el dispositivo de forma inmediata y funcionar al 100% sin conexión a internet.
- **FR-012**: Al intentar eliminar un proyecto desde la vista de Proyectos cuando este tenga tareas asociadas, el sistema DEBE informar la cantidad exacta de tareas vinculadas que se eliminarán junto con el registro del proyecto tras la confirmación del usuario.

### Key Entities

- **Tarea (`Task`)**: Unidad de trabajo o entregable gestionada en el calendario. Atributos conceptuales: identificador único, referencia obligatoria a un `Proyecto`, título, clave de ticket opcional, notas/entregable, estado operativo, nivel de prioridad, fecha programada opcional (`YYYY-MM-DD`), hora de inicio y fin opcionales (cuando no es de día completo), metadatos reservados de origen externo (para futura sincronización MCP en Fase 3) y marcas de tiempo de creación/actualización/completado.
- **Proyecto (`Project` — definido en Fase 1)**: Agrupador que aporta a cada `Tarea` su identidad cromática en el calendario y su vínculo con una carpeta real del sistema de archivos.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un usuario puede crear una tarea nueva directamente sobre un día del calendario en menos de 15 segundos.
- **SC-002**: Reprogramar una tarea mediante arrastrar y soltar (ya sea desde la bandeja "Sin programar" hacia un día o entre dos días del calendario) refleja y persiste el cambio en menos de 200 milisegundos percibidos, conservando la nueva fecha tras reiniciar la aplicación.
- **SC-003**: Con hasta 500 tareas locales distribuidas entre 20 proyectos, la apertura del calendario, el cambio entre vistas (Mes, Semana, Día, Agenda) y la aplicación de filtros se completan en menos de 500 milisegundos sin requerir conexión a internet.
- **SC-004**: En el 100% de las tareas vinculadas a un proyecto con carpeta disponible, el usuario puede identificar a qué proyecto/carpeta pertenece la tarea y abrir dicho directorio local en máximo 2 clics desde el calendario.

## Assumptions

- Todas las fechas de día completo se interpretan en la zona horaria local del equipo del usuario sin desfases de día al guardar o leer (`YYYY-MM-DD` local).
- Los catálogos de estado (`Sin iniciar`, `En proceso`, `En revisión`, `Hecho`, `Bloqueada`, `Falta material`, `Cancelada`) y prioridad (`Crítica`, `Alta`, `Media`, `Baja`) son fijos en esta fase y coinciden con la taxonomía utilizada en los tableros de seguimiento de Codefy para asegurar compatibilidad directa cuando se conecte la sincronización MCP en la Fase 3 (`003-mcp-sync-engine`).
- Las tareas creadas en esta Fase 2 tienen origen local; en la Fase 3 la misma entidad `Tarea` podrá sincronizarse bidireccionalmente con registros remotos vía MCP, y en la Fase 4 el panel de detalle de la tarea incorporará las acciones directas de worktrees y agentes en Orca.
