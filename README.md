# Vinilo

Cliente Git local para escritorio. Lee y escribe en tus repositorios con el `git` de tu sistema, sin cuentas, sin tokens y sin nube.

El historial es un **disco**, cada rama es una **pista** y cada commit es un **surco**.

## Por qué existe

Los clientes con interfaz suelen cobrar por repositorios privados o exigir una cuenta. Vinilo es local: abres una carpeta y trabajas. No hace llamadas de red propias ni guarda credenciales.

## Qué hace hoy (v1 a v3)

**Ver el disco**
- Grafo de surcos y pistas, con mezclas de varios padres, que sigue fluido en historiales grandes.
- Filtros por persona y por pista.
- Detalle de un surco: autor, fecha, mensaje, archivos tocados y diff.
- Traer lo nuevo (fetch) de varios repositorios a la vez; si uno falla, los demás siguen.

**Trabajar**
- Mesa de trabajo: ver cambios, prepararlos o quitarlos, revisar el diff y hacer un surco con su mensaje.
- Pistas: crear, cambiar y borrar. Borrar solo funciona si la pista ya está mezclada.
- Mezclar una pista en la actual. Si hay conflicto, Vinilo aborta la mezcla, deja el repositorio como estaba y lista los archivos en conflicto.

**Límites a propósito:** no usa `--force`, `reset --hard` ni `clean`, y no descarta cambios tuyos.

Para configurarlo en otra PC con Claude Code: `docs/prompt-claude-trabajo.md`.

## Cómo compilarlo y correrlo

Necesitas Node, Rust y Git instalados.

```
npm install
npm run tauri dev      # ventana de desarrollo
npm run tauri build    # ejecutable e instaladores
```

Después de `tauri build` quedan:

- `target\release\vinilo.exe`: se abre directo, sin instalar.
- `target\release\bundle\nsis\vinilo_0.2.1_x64-setup.exe` y `bundle\msi\`: instaladores.

No abras el `.exe` mientras `tauri build` empaqueta: falla con «archivo en uso» (error 32).

## Cómo probarlo

```
cargo test --workspace
npm run check
npm test
```

Para probar la interfaz a mano, sigue `docs/pruebas-manuales.md`.

## Qué viene (v4)

Propuesto, aún sin implementar (`docs/superpowers/plans/2026-12-16-vinilo-v4.md`):

- Guardar a un lado (stash), para cambiar de pista con trabajo a medias.
- Resolver conflictos con tres paneles, en vez de solo abortar.

Más adelante, según `docs/hoja-de-ruta-gitkraken.md`: push y pull, deshacer, preparar por trozo, buscar surcos por texto.

## GitLab y agentes

Vinilo usa la sesión de `glab` (inicia sesión con `glab auth login`); no guarda tokens.

- En la app: **Traer desde GitLab** lista tus proyectos, los clonas en la carpeta que elijas y se suman a los discos. Nunca pisa una carpeta que ya existe.
- Para agentes y scripts, `vinilo-cli` imprime siempre JSON (`{"error": "..."}` y código 1 si falla):

```
vinilo-cli gitlab estado
vinilo-cli gitlab listar
vinilo-cli gitlab clonar grupo/proyecto D:\Trabajo\repos
vinilo-cli traer <ruta-repo> [<ruta-repo>...]
```

No hace push ni borra nada.
