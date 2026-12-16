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
