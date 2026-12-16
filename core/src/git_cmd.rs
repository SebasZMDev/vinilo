//! Ayudante común: corre el `git` del sistema sin terminal interactiva ni credenciales.
//! Lo usan las operaciones que escriben (preparar, commit, pistas, mezclar).

use crate::repo::ViniloError;
use std::path::Path;
use std::process::{Command, Stdio};

/// Resultado crudo de git: éxito, stdout y stderr.
pub struct Salida {
    pub exito: bool,
    pub out: String,
    pub err: String,
}

/// En Windows, evita que cada `git`/`glab` lanzado abra una ventana de consola
/// (la app de escritorio no tiene consola propia). En otros sistemas no hace nada.
pub fn sin_ventana(c: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// Corre `git -C ruta <args>` y devuelve la salida cruda (no falla si git sale con error).
pub fn correr(ruta: &Path, args: &[&str]) -> Result<Salida, ViniloError> {
    let mut cmd = Command::new("git");
    let o = sin_ventana(&mut cmd)
        .arg("-C")
        .arg(ruta)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("GIT_EDITOR", "true")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|_| ViniloError::Git("No se pudo ejecutar git (¿está instalado?)".into()))?;
    Ok(Salida {
        exito: o.status.success(),
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
    })
}

/// Como `correr`, pero devuelve stdout o un `ViniloError::Git` con la primera línea útil del stderr.
pub fn git(ruta: &Path, args: &[&str]) -> Result<String, ViniloError> {
    let s = correr(ruta, args)?;
    if s.exito {
        Ok(s.out)
    } else {
        let linea = s.err.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("git falló");
        Err(ViniloError::Git(linea.chars().take(200).collect()))
    }
}
