//! Traer lo nuevo (fetch) de varios repos en paralelo con el `git` del sistema.
//!
//! Nunca lee ni guarda credenciales: git corre sin terminal interactiva y sin
//! askpass, así que si pidiera clave simplemente falla con un mensaje.

use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Máximo de repos consultados a la vez.
const MAX_HILOS: usize = 4;
/// Tiempo máximo por repo antes de matar su proceso git.
const LIMITE: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize)]
pub struct ResultadoFetch {
    pub ruta: PathBuf,
    pub ok: bool,
    pub mensaje: String,
}

/// Ejecuta `git fetch --all --prune` en cada ruta (máx. 4 a la vez).
/// Los resultados salen en el mismo orden que `rutas`.
/// Un repo sin remotos se reporta como fallo (ok=false), aunque git lo daría por bueno.
pub fn traer_lo_nuevo(rutas: &[PathBuf]) -> Vec<ResultadoFetch> {
    let resultados: Mutex<Vec<Option<ResultadoFetch>>> = Mutex::new(vec![None; rutas.len()]);
    let siguiente = AtomicUsize::new(0);
    let hilos = MAX_HILOS.min(rutas.len());
    std::thread::scope(|s| {
        for _ in 0..hilos {
            s.spawn(|| {
                loop {
                    let i = siguiente.fetch_add(1, Ordering::SeqCst);
                    let Some(ruta) = rutas.get(i) else { break };
                    let r = traer_uno(ruta, LIMITE);
                    resultados.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(r);
                }
            });
        }
    });
    resultados
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .zip(rutas)
        .map(|(r, ruta)| {
            r.unwrap_or_else(|| ResultadoFetch {
                ruta: ruta.clone(),
                ok: false,
                mensaje: "No se pudo traer lo nuevo (error interno)".into(),
            })
        })
        .collect()
}

fn traer_uno(ruta: &Path, limite: Duration) -> ResultadoFetch {
    let (ok, mensaje) = match intentar(ruta, limite) {
        Ok(m) => (true, m),
        Err(m) => (false, m),
    };
    ResultadoFetch { ruta: ruta.to_path_buf(), ok, mensaje }
}

fn comando(ruta: &Path) -> Command {
    let mut c = Command::new("git");
    crate::git_cmd::sin_ventana(&mut c)
        .args(["-c", "credential.interactive=never", "-C"])
        .arg(ruta)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

fn intentar(ruta: &Path, limite: Duration) -> Result<String, String> {
    if !ruta.is_dir() {
        return Err("La carpeta no existe".into());
    }
    let limite_total = Instant::now() + limite;
    // `git remote` falla si no es repo y nos dice si hay remotos.
    let (exito, salida, err) = correr(comando(ruta).arg("remote"), limite_total)?;
    if !exito {
        return Err(resumir(&err));
    }
    if salida.trim().is_empty() {
        return Err("Este repositorio no tiene remoto".into());
    }
    let (exito, _, err) = correr(comando(ruta).args(["fetch", "--all", "--prune"]), limite_total)?;
    if exito {
        Ok("Al día".into())
    } else {
        Err(resumir(&err))
    }
}

/// Corre el comando con plazo; si se pasa, mata solo ese hijo.
fn correr(cmd: &mut Command, limite: Instant) -> Result<(bool, String, String), String> {
    let mut hijo = cmd
        .spawn()
        .map_err(|_| "No se pudo ejecutar git (¿está instalado?)".to_string())?;
    let leer = |mut p: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = p.read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let h_out = hijo.stdout.take().map(|p| leer(Box::new(p)));
    let h_err = hijo.stderr.take().map(|p| leer(Box::new(p)));
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(e)) => break e,
            Ok(None) if Instant::now() >= limite => {
                let _ = hijo.kill();
                let _ = hijo.wait();
                return Err("Se agotó el tiempo esperando al remoto".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(_) => return Err("No se pudo vigilar el proceso de git".into()),
        }
    };
    let out = h_out.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
    let err = h_err.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
    Ok((estado.success(), out, err))
}

/// Mensaje corto en español a partir del stderr de git.
fn resumir(err: &str) -> String {
    let bajo = err.to_lowercase();
    if bajo.contains("not a git repository") {
        return "Esta carpeta no es un repositorio Git".into();
    }
    if bajo.contains("terminal prompts disabled")
        || bajo.contains("authentication failed")
        || bajo.contains("permission denied")
        || bajo.contains("could not read username")
    {
        return "El remoto pide usuario o clave; Vinilo no maneja credenciales".into();
    }
    if bajo.contains("could not resolve host")
        || bajo.contains("unable to access")
        || bajo.contains("connection")
        || bajo.contains("timed out")
    {
        return "No se pudo conectar con el remoto (¿sin red?)".into();
    }
    if bajo.contains("does not appear to be a git repository")
        || bajo.contains("repository not found")
    {
        return "El remoto no existe o no es accesible".into();
    }
    let linea = err.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let corta: String = linea.chars().take(120).collect();
    if corta.is_empty() {
        "No se pudo traer lo nuevo".into()
    } else {
        format!("No se pudo traer lo nuevo: {corta}")
    }
}

#[cfg(test)]
mod pruebas_tiempo {
    use super::*;
    use std::net::TcpListener;

    /// Un remoto que acepta la conexión y nunca responde: el fetch debe cortarse por tiempo.
    #[test]
    fn remoto_colgado_se_corta_por_tiempo() {
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = servidor.local_addr().unwrap().port();
        let _guardia = std::thread::spawn(move || {
            let _conexion = servidor.accept(); // la mantiene abierta sin responder
            std::thread::sleep(Duration::from_secs(10));
        });
        let d = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            assert!(Command::new("git").args(args).current_dir(d.path()).status().unwrap().success());
        };
        git(&["init", "-q"]);
        git(&["remote", "add", "origen", &format!("git://127.0.0.1:{puerto}/x.git")]);
        let inicio = Instant::now();
        let r = traer_uno(d.path(), Duration::from_secs(2));
        assert!(!r.ok);
        assert!(r.mensaje.contains("tiempo"), "mensaje inesperado: {}", r.mensaje);
        assert!(inicio.elapsed() < Duration::from_secs(8), "tardó demasiado en cortar");
    }
}
