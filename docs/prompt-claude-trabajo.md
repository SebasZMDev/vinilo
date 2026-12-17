# Prompt para configurar Vinilo en otra PC

Copia todo el bloque y pégaselo a Claude Code en la laptop.

```text
Quiero dejar Vinilo (cliente Git local) configurado en esta laptop Windows.
Repo: https://github.com/SebasZMDev/vinilo (release v0.1.0).

Reglas:
- Enséñame el plan antes de instalar y espera mi OK.
- No me pidas ni leas tokens ni contraseñas. Los inicios de sesión los hago yo en la terminal.
- No hagas push, no borres ni sobrescribas nada en mis repos, y no cambies mi git config.
- Si algo ya está instalado, dímelo y no lo reinstales.
- Si las políticas de esta laptop bloquean un instalador o un .exe, no lo esquives: avísame.

Pasos:
1. Revisa que existan `git` y `glab` (`git --version`, `glab --version`). Si falta alguno, propón
   instalarlo con winget (Git.Git, GLab.GLab).
2. Revisa `glab auth status`. Si no hay sesión en el GitLab del trabajo, pídeme el host y que yo
   ejecute: `glab auth login --hostname <host>` (protocolo HTTPS).
3. Descarga del release v0.1.0 `vinilo_0.1.0_x64-setup.exe` y `vinilo-cli.exe` a una carpeta nueva.
   El instalador no está firmado; ejecútalo solo con mi OK.
4. Copia `vinilo-cli.exe` a `%LOCALAPPDATA%\Programs\vinilo-cli\` y agrega esa carpeta al PATH
   de mi usuario (sin tocar el PATH del sistema ni recortar lo que ya tiene).
5. Comprueba con `vinilo-cli gitlab estado` (debe decir "glab_listo": true) y
   `vinilo-cli gitlab listar`.
   Si da false o 503, el GitLab del trabajo puede requerir la red interna o VPN: avísame.
6. Pregúntame en qué carpeta guardo mis repos. Para clonar usa
   `vinilo-cli gitlab clonar grupo/proyecto <carpeta>`, solo los que yo te diga.
7. Guarda en tu memoria: `vinilo-cli` imprime JSON y sirve para `gitlab estado`, `gitlab listar`,
   `gitlab clonar <proyecto> <dir>` y `traer <ruta-repo>...` (git fetch). No hace push ni borra.
8. Termina con un resumen de qué quedó instalado, dónde, y qué falló.

Aviso: mezclar y resolver conflictos en la app aún no se probaron a mano. Primero en un repo o
rama de práctica.
```
