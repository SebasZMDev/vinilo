# Vinilo

Visor Git local para escritorio, con lenguaje de disquería: el historial es un **disco**, cada rama es una **pista** y cada commit es un **surco**.

## Qué hace (v1 a v3)

- Ver el grafo del disco (pistas y surcos, también mezclas con varios padres).
- Filtrar por persona y por pista.
- Abrir el detalle de un surco: autor, fecha, mensaje y archivos tocados.
- Traer lo nuevo (fetch) de varios repos a la vez; si uno falla, los demás siguen.

## Principio

Todo es local y sin tokens ni cuentas: Vinilo no hace llamadas de red propias ni guarda credenciales. Para traer lo nuevo usa el `git` de tu sistema.

## Cómo correrlo

Necesitas Node, Rust y Git instalados.

```
npm install
npm run tauri dev
```

Para generar el instalador: `npm run tauri build`.

## Cómo probar

```
cargo test --workspace
npm test
```

## Hoja de ruta

- v1: visor (grafo, filtros, detalle, traer lo nuevo).
- v2: mesa de trabajo (preparar y hacer surcos).
- v3: pistas (crear, cambiar, borrar) y mezclar; si hay conflicto se aborta y se avisa.
- v4 en adelante: ver `docs/hoja-de-ruta-gitkraken.md` (conflictos, stash, push/pull, deshacer...).
