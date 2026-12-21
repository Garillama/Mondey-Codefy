# Feature Specification: Gestión de Proyectos y Vínculo con Carpetas Locales

**Feature Branch**: `001-projects-and-folders`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "Base de la aplicación de escritorio y gestión de proyectos donde cada proyecto se vincula a una carpeta local de trabajo para organizar y ejecutar las tareas asignadas."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Registrar un proyecto vinculado a una carpeta local (Priority: P1)

Como usuario que trabaja en múltiples proyectos y clientes, quiero crear un proyecto asignándole un nombre, un color identificador y seleccionando su carpeta de trabajo en mi computadora, para que todas las tareas futuras de ese proyecto tengan un directorio real asociado donde ejecutarse.

**Why this priority**: Es el cimiento obligatorio del producto; sin proyectos vinculados a carpetas locales verificadas no es posible asociar tareas del calendario con espacios de trabajo reales en las fases siguientes.

**Independent Test**: Se puede probar de forma independiente abriendo la aplicación, creando un proyecto nuevo con una carpeta existente del disco (tanto un repositorio Git como una carpeta común), cerrando y volviendo a abrir la aplicación, y comprobando que el proyecto persiste con su tipo de carpeta correctamente detectado.

**Acceptance Scenarios**:

1. **Given** que el usuario abre la vista de Proyectos, **When** completa el formulario con el nombre "Ah Kim Pech", elige un color y selecciona un directorio local que contiene un repositorio Git con commits, **Then** el sistema guarda el proyecto y lo muestra en el listado identificándolo como "Repositorio Git" junto con el nombre de su rama activa.
2. **Given** que el usuario crea un proyecto nuevo, **When** selecciona un directorio local válido que no utiliza control de versiones Git, **Then** el sistema guarda el proyecto y lo muestra clasificado como "Carpeta estándar" con estado "Disponible".
3. **Given** que ya existe un proyecto activo vinculado a `/ruta/proyecto-a`, **When** el usuario intenta crear otro proyecto activo apuntando exactamente a la misma carpeta `/ruta/proyecto-a`, **Then** el sistema impide el guardado duplicado y muestra un mensaje en español indicando qué proyecto ya utiliza esa carpeta.

---

### User Story 2 - Consultar, buscar, editar y archivar proyectos (Priority: P2)

Como usuario con varios proyectos en curso e históricos, quiero visualizar mi catálogo de proyectos, buscarlos por nombre o ruta, actualizar sus datos (incluyendo cambiar su carpeta vinculada) y archivar o eliminar proyectos concluidos, para mantener organizado mi entorno diario sin perder información.

**Why this priority**: Una vez creados los proyectos, el usuario necesita mantenerlos al día conforme cambian ubicaciones de carpetas o terminan entregas, diferenciando proyectos activos de históricos.

**Independent Test**: Se puede probar creando tres proyectos distintos, filtrándolos por texto, editando el nombre/color/carpeta de uno, archivando un segundo proyecto para confirmar que sale de la vista activa por defecto, y eliminando el tercero tras confirmar el diálogo de borrado.

**Acceptance Scenarios**:

1. **Given** varios proyectos registrados, **When** el usuario escribe parte del nombre o de la ruta en el buscador, **Then** el listado muestra únicamente los proyectos que coinciden con el criterio.
2. **Given** un proyecto existente, **When** el usuario edita su carpeta vinculada seleccionando otro directorio válido, **Then** el sistema revalida automáticamente el tipo y la disponibilidad del nuevo directorio y actualiza el proyecto.
3. **Given** un proyecto activo que ya concluyó, **When** el usuario selecciona "Archivar", **Then** el proyecto deja de mostrarse en el filtro predeterminado de proyectos activos pero permanece consultable y restaurable bajo el filtro "Archivados".
4. **Given** un proyecto registrado, **When** el usuario elige "Eliminar" y confirma la acción en el aviso de seguridad, **Then** el registro del proyecto se elimina de la aplicación sin borrar ni alterar ningún archivo de la carpeta real en el disco.

---

### User Story 3 - Diagnóstico de salud de carpetas y apertura rápida (Priority: P3)

Como usuario cuyos directorios en disco pueden moverse, renombrarse o borrarse fuera de la aplicación, quiero ver de inmediato si alguna carpeta vinculada dejó de estar disponible, poder relocalizarla fácilmente y abrir cualquier carpeta válida en mi explorador de archivos con un clic.

**Why this priority**: Evita errores silenciosos o bloqueos cuando la estructura de carpetas del equipo cambia fuera de la aplicación y agiliza el acceso cotidiano a los archivos del proyecto.

**Independent Test**: Se puede probar vinculando una carpeta de prueba a un proyecto, renombrando esa carpeta desde fuera de la aplicación, pulsando "Revalidar carpetas" (o reiniciando la app) para verificar el aviso "No encontrada", relocalizando la carpeta al nuevo nombre y abriéndola en el explorador del sistema.

**Acceptance Scenarios**:

1. **Given** un proyecto cuya carpeta vinculada fue movida o eliminada fuera de la aplicación, **When** la aplicación inicia o el usuario ejecuta la acción "Revalidar carpetas", **Then** el proyecto permanece intacto en el listado pero muestra el estado de salud "Carpeta no encontrada" y habilita el botón "Relocalizar carpeta".
2. **Given** un proyecto en estado "Carpeta no encontrada", **When** el usuario pulsa "Relocalizar carpeta" y selecciona la nueva ubicación válida, **Then** el estado vuelve a "Disponible" conservando intacta la identidad y metadatos del proyecto.
3. **Given** un proyecto con estado de carpeta "Disponible", **When** el usuario pulsa "Abrir carpeta", **Then** el sistema abre dicho directorio en el administrador de archivos del sistema operativo.

---

### Edge Cases

- **Repositorio Git recién inicializado sin commits:** Si la carpeta contiene un repositorio Git válido pero aún no tiene commits iniciales, el sistema lo clasifica como "Repositorio Git" e indica "Sin commits iniciales" en lugar de fallar al leer la rama.
- **Ruta inexistente, archivo suelto o sin permisos de lectura:** Si el usuario introduce o selecciona una ruta que no existe, apunta a un archivo en vez de una carpeta o carece de permisos de lectura, el sistema bloquea el vínculo o marca el estado "Sin acceso" con una explicación clara en español.
- **Enlaces simbólicos o rutas equivalentes (barras finales):** Al comparar rutas para evitar proyectos activos duplicados, el sistema normaliza la ubicación real del directorio para que `/ruta/proyecto` y `/ruta/proyecto/` se reconozcan como la misma carpeta.
- **Eliminación de un proyecto en la aplicación:** Eliminar un proyecto dentro de Mondey-Codefy elimina únicamente su registro interno; bajo ninguna circunstancia borra ni modifica archivos dentro de la carpeta del usuario.
- **Arranque sin conexión a internet:** La apertura de la aplicación y todas las operaciones sobre proyectos y carpetas funcionan al 100% sin conexión de red.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El sistema DEBE ofrecer una ventana principal de escritorio con una estructura de navegación preparada para alternar entre **Calendario** y **Proyectos**, habilitando en esta primera entrega la gestión completa de Proyectos y un estado informativo de próxima fase en la sección de Calendario.
- **FR-002**: El sistema DEBE permitir crear un proyecto especificando: nombre obligatorio (1 a 100 caracteres, sin ser solo espacios), carpeta local obligatoria, color identificador (elegido de una paleta predefinida con opción por defecto) y descripción opcional (hasta 500 caracteres).
- **FR-003**: El sistema DEBE permitir seleccionar la carpeta local mediante el diálogo nativo de selección de directorios del sistema operativo y mostrar la ruta absoluta seleccionada antes de guardar.
- **FR-004**: Al crear, editar o revalidar un proyecto, el sistema DEBE verificar la ruta e identificar automáticamente su tipo como **Repositorio Git** (mostrando rama actual o indicador de repositorio sin commits) o **Carpeta estándar**.
- **FR-005**: El sistema DEBE impedir que dos proyectos en estado `Activo` compartan la misma ruta de directorio canónica, informando explícitamente el nombre del proyecto que ya la tiene asignada.
- **FR-006**: El sistema DEBE almacenar localmente todos los proyectos para que persistan entre cierres y reinicios de la aplicación sin depender de servicios externos ni conexión a internet.
- **FR-007**: El sistema DEBE mostrar en el catálogo cada proyecto con su nombre, color identificador, ruta de carpeta, tipo de carpeta detectado y estado de salud (`Disponible`, `No encontrada` o `Sin acceso`).
- **FR-008**: El sistema DEBE permitir buscar proyectos en tiempo real por coincidencia en nombre o ruta, así como filtrar la vista entre proyectos `Activos` (predeterminado), `Archivados` y `Todos`.
- **FR-009**: El sistema DEBE permitir editar nombre, color, descripción y carpeta vinculada de cualquier proyecto existente, reejecutando la validación de unicidad y detección de tipo de carpeta.
- **FR-010**: El sistema DEBE permitir archivar y restaurar (desarchivar) proyectos, así como eliminarlos definitivamente tras una confirmación explícita que aclare que los archivos en disco no serán afectados.
- **FR-011**: El sistema DEBE verificar automáticamente el estado de salud de las carpetas de los proyectos al iniciar la aplicación y ofrecer una acción manual "Revalidar carpetas" para refrescar su estado en cualquier momento.
- **FR-012**: El sistema DEBE ofrecer una acción directa para abrir en el explorador de archivos del sistema operativo la carpeta de cualquier proyecto cuyo estado sea `Disponible`.

### Key Entities

- **Proyecto (`Project`)**: Representa un frente de trabajo, cliente o repositorio administrado por el usuario. Contiene identificador único, nombre, descripción opcional, color visual (para identificar sus tareas en el calendario de fases siguientes), estado del proyecto (`Activo` o `Archivado`), vínculo de carpeta y fechas de creación/última modificación.
- **Vínculo de Carpeta (`FolderBinding`)**: Representa la asociación verificada entre un proyecto y un directorio del equipo local. Incluye ruta absoluta ingresada, ruta canónica normalizada, clasificación del directorio (`Repositorio Git` o `Carpeta estándar`), referencia Git actual (si aplica), estado de salud (`Disponible`, `No encontrada`, `Sin acceso`) y marca de tiempo de última verificación.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un usuario puede crear un proyecto nuevo y vincularlo a una carpeta local existente en menos de 30 segundos desde que abre el formulario de creación.
- **SC-002**: Al iniciar la aplicación con hasta 100 proyectos registrados localmente, el catálogo completo y el estado de salud de sus carpetas se presentan en pantalla en menos de 1 segundo sin conexión a internet.
- **SC-003**: El 100% de los directorios válidos evaluados (repositorios Git con rama activa, repositorios Git vacíos sin commits y carpetas estándar) son clasificados sin errores ni bloqueos de interfaz.
- **SC-004**: Si una carpeta vinculada se mueve, renombra o elimina fuera de la aplicación, el cambio de estado a `No encontrada` se detecta en el 100% de las revalidaciones/reinicios y el usuario puede relocalizarla en máximo 3 clics sin perder ningún dato del proyecto.

## Assumptions

- La aplicación está orientada a un usuario individual en su estación de trabajo local, por lo que no se requiere autenticación de cuentas ni permisos multiusuario.
- La relación entre un proyecto activo y una ruta de carpeta principal es `1:1` para evitar ambigüedad cuando las tareas del calendario abran o creen espacios de trabajo sobre dicho directorio en fases posteriores.
- Toda la interfaz, etiquetas, estados y mensajes de error se presentan en español.
- El vínculo de proyectos con tablas remotas vía MCP y las acciones directas hacia Orca (`worktrees`, lanzamiento de agentes) quedan fuera del alcance de esta Fase 1 y se construirán en las fases `003-mcp-sync-engine` y `004-orca-integration` sobre la entidad `Proyecto` definida aquí.
