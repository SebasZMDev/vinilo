# Qué copiar de GitKraken (y hacerlo mejor)

Investigación del 2026-12-16. Fuentes: reseñas, docs de GitKraken y comparativas (algunas de competidores, con sesgo; no se pudo leer Reddit). **Los precios se contradicen entre reseñas: confírmalos antes de citarlos.**

Dato clave: en GitKraken Community (gratis) los **repos privados no entran** y pide cuenta siempre. Vinilo ya gana ahí: local, sin cuenta ni token, y grafo virtualizado (GitKraken es Electron: pesado en memoria y lento en repos grandes).

## Lista priorizada

| # | Función | Por qué sería mejor en Vinilo | Esfuerzo |
|---|---------|-------------------------------|----------|
| 1 | **Push y pull** desde la app | Sin esto hay que volver a la terminal. Usa el `git` del sistema y su gestor de credenciales; si pide clave, falla con mensaje claro (no guardamos nada). | Medio |
| 2 | **Resolver conflictos** (3 paneles, elegir por bloque) | En GitKraken es de pago en repos privados. Hoy Vinilo solo aborta la mezcla: es el hueco más grande. | Alto |
| 3 | **Deshacer** la última acción (surco, cambio de pista, mezcla) | Es lo más querido de GitKraken y quita el miedo. Versión simple y honesta: guarda el punto anterior (reflog) y dice exactamente qué revierte; no promete cubrir push. | Medio |
| 4 | **Stash** con nombre (guardar a un lado) | Para cambiar de pista con trabajo a medias. Hoy el cambio se rechaza. | Bajo |
| 5 | **Preparar por trozo/línea** (hunk) | Básico en un cliente serio; ahora la mesa solo prepara archivos completos. | Medio |
| 6 | **Buscar surcos por texto** (mensaje, id, archivo) | Hoy solo hay filtro por autor y pista. Sobre el grafo virtualizado puede ser más rápido que en GitKraken. | Bajo |
| 7 | **Cherry-pick**, **tags**, **amend** | Cosas pequeñas y frecuentes. | Bajo c/u |
| 8 | **Grupos de repos** (locales) | Ya se trae lo nuevo de varios repos; agruparlos es el «Workspace» de GitKraken pero sin nube. | Bajo |

## No copiar (por ahora)

- Pull requests, Launchpad, Workspaces en la nube: exigen cuentas y tokens; chocan con el principio de Vinilo.
- IA en el cliente: los usuarios veteranos la rechazan.
- Gitflow, LFS, submódulos, worktrees, rebase arrastrando: nicho o confuso para un junior. Rebase interactivo, más adelante.

## Cómo encajarlo en el plan

- **v4:** conflictos (#2) + stash (#4). Se pensaron juntos: stash evita muchos conflictos al cambiar de pista.
- **v5:** push/pull (#1) + deshacer (#3).
- **v6:** hunks (#5), búsqueda (#6), cherry-pick/tags/amend (#7), grupos (#8).

Cada versión sigue el mismo ritmo: núcleo Rust con tests en repos temporales, comandos Tauri, componente Svelte, y prueba a mano en un repo de práctica antes de usarlo con repos del trabajo.

## Ideas anotadas (Sebas, 2026-12-16)

Salieron probando la v4 (arrastrar para mezclar y resolver conflictos). Sin planificar ni aprobar todavía.

1. **Carpetas de repos en el panel izquierdo** (afina el #8 de arriba). Organizar los repos en carpetas, p. ej. por proyecto o por cliente.
   - **Un mismo repo puede estar en varias carpetas** (dos proyectos que usan el mismo repo): es una *referencia*, no una copia en disco. Quitarlo de una carpeta no lo borra ni lo saca de la otra.
   - Acción «copiar referencia» / «añadir a otra carpeta» desde el menú del repo.
   - Se guarda solo en local (la lista de repos ya vive en `src/lib/repos.ts`), sin nube.
2. **Indicador azul (bolita) de «hubo cambios»** junto a cada repo del panel.
   - Hay que decidir qué significa: (a) llegó algo nuevo al traer lo de GitHub/GitLab (`fetch`); (b) hay trabajo sin guardar en la mesa; o (c) las dos, con dos colores. El azul sería para (a), que es lo que ya calcula «Traer lo nuevo».
   - En una carpeta, mostrar la bolita también en la carpeta cerrada si algún repo de dentro tiene cambios.
   - Conviene que desaparezca al abrir el repo o al mezclar lo nuevo, y que no obligue a hacer fetch en cada arranque (respetar la poca RAM y las credenciales: nada de pedir clave).
3. **Orden de carriles del grafo** (aclarado hoy): hoy el carril de cada rama sale de cuándo aparece al recorrer la historia, no de su antigüedad. Opción: fijar la pista actual (o `main`) en el carril de la izquierda y el resto a su derecha por recencia, como GitKraken. Cambio en `core/src/graph.rs`.
4. **Pendientes menores ya conocidos:** stash (v4 parte A, sin hacer), renombrados que hoy se ven como borrar+agregar, textos de `DetalleSurco` sin revisión formal, quitar `mezclarPista` de `api.ts` (ya nadie lo usa), y el aviso de CRLF al resolver conflictos en Windows con `core.autocrlf` activo.
5. **Sección «Info» / «Cómo leer el grafo» dentro de la app.** Una pantalla corta que explique lo que Sebas descubrió hoy que no sabía, con el mismo ejemplo de las vías de tren:
   - **Vertical:** de arriba (más nuevo) a abajo (más viejo), ordenado por fecha del commit.
   - **Horizontal:** cada columna es una vía (carril). La rama nueva toma la vía libre más a la izquierda; al unirse dos ramas, una vía queda libre y se reusa. No significa «más reciente», significa «cuándo apareció y qué hueco había».
   - **Color:** sale del número de vía y se conserva si la vía se reusa.
   - **Círculos:** foto o inicial del autor; punto central = surco de mezcla (dos padres); línea punteada = el padre está fuera de lo cargado.
   - **Etiquetas de la izquierda:** pista actual en latón, locales con el color de su vía, remotas apagadas; arrastrar una sobre otra mezcla (con 3 s de espera).
   - Podría abrirse con un botón «?» en la barra, y servir de base para un mini tutorial la primera vez que se abre un repo.

