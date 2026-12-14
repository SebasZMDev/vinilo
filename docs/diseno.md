# Vinilo — diseño v1 (borrador para aprobar)

Fecha: 2026-12-14 · Estado: **borrador, sin aprobar, sin código**

## Qué es
Cliente Git de escritorio, propio, gratis y local. Un "GitKraken con alma de disquería".
Motivo: GitKraken cobra por ver repos privados del trabajo. Vinilo no cobra, no pide cuenta ni licencia.

## Principios
1. **Local siempre.** Todo corre sobre carpetas del PC; nada se sube ni se sincroniza con servicios propios.
2. **Cero tokens guardados.** Fetch/push usan el `git` del sistema y sus credenciales (como `glab`). La app no almacena secretos.
3. **Óptimo.** Núcleo en Rust, arranque rápido, poca RAM, grafo fluido con miles de commits.
4. **Alma ZM.** Oscuro, vintage jazz de disquería, azules/cianes sobre carbón, acento latón, títulos serif (ver skill `branding-zm`).

## Stack
- **Tauri 2** (Rust + UI web). Rust es el programa real; la UI solo pinta.
- **Git por dentro:** leer con `gix` (o `git2` si `gix` no alcanza); escribir/red llamando al `git` del sistema.
- **UI:** TypeScript + Svelte; grafo dibujado en Canvas.

## Lenguaje de disquería (en la interfaz)
| Git | Vinilo |
|---|---|
| commit | surco |
| rama | pista |
| main | grabación oficial |
| merge | mezclar |
| fetch | traer lo nuevo |
| historial | disco |

El grafo se dibuja como pistas de un vinilo, no como un panel corporativo.

## Alcance por versiones
- **v1 — Visor:** abrir repo, grafo de pistas y surcos, filtros (persona / repo / rama), detalle de un surco (autor, fecha, archivos, diff), fetch de varios repos a la vez (los 8 de `D:\Workspace\CGO-Basico`).
- **v2 — Escribir:** ver cambios, stage/unstage, commit.
- **v3 — Ramas:** crear/cambiar pistas, mezclar, resolver conflictos.
- Fuera de alcance por ahora: integraciones con GitLab/GitHub (PRs, issues), login, nube.

## Ejemplo de pantalla v1 (croquis)
```
┌───────────────────────────────────────────────┐
│ VINILO        [repo ▾]  [persona ▾] [pista ▾]│
├──────────┬────────────────────────────────────┤
│ Repos    │  ●──●──●────●  main                │
│ (8)      │      \      /                      │
│ Pistas   │       ●──●─●   feature/x           │
│ Remotos  ├────────────────────────────────────┤
│          │  Surco a1b2c3 · Ana · hace 2 h     │
│          │  archivos cambiados / diff         │
└──────────┴────────────────────────────────────┘
```

## Decisiones (2026-12-14)
- **UI: Svelte** (liviano, encaja con Tauri y con "lo más óptimo").
- **Grafo: Canvas** + virtualizado (solo se pinta lo visible); Rust entrega la historia por tandas de ~500.
- **Ícono:** disco de vinilo con un **33** en la etiqueta, latón sobre carbón; si el 33 estorba en tamaño chico, solo disco con surco.

## Riesgos
- `gix` aún no cubre todo (diff/merge); se mezcla con `git` del sistema donde falte.

## Siguiente paso (cuando se apruebe)
Plan de implementación de la v1 en tareas chicas (skill writing-plans), una por vez.
