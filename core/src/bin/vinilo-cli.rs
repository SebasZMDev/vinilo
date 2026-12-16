//! `vinilo-cli`: lo mismo que hace Vinilo, para agentes y scripts.
//! Siempre imprime JSON por la salida estándar. Si falla, imprime `{"error": "..."}` y sale con código 1.
//! No hace push, no borra ni sobrescribe nada.

use serde_json::{Value, json};
use std::path::PathBuf;
use vinilo_core::{fetch, gitlab};

const AYUDA: &str = "vinilo-cli (solo lectura y clonar; salida JSON)

  gitlab estado                    ¿glab está instalado y con sesión?
  gitlab listar                    tus proyectos de GitLab (usa la sesión de glab)
  gitlab clonar <proyecto> <dir>   clona <proyecto> dentro de <dir> (no pisa carpetas)
  traer <ruta-repo>...             git fetch de uno o más repos locales
  ayuda";

fn ejecutar(args: &[String]) -> Result<Value, String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["gitlab", "estado"] => Ok(json!({ "glab_listo": gitlab::glab_listo() })),
        ["gitlab", "listar"] => {
            let p = gitlab::listar_proyectos().map_err(|e| e.to_string())?;
            serde_json::to_value(p).map_err(|e| e.to_string())
        }
        ["gitlab", "clonar", proyecto, dir] => {
            let r = gitlab::clonar(proyecto, &PathBuf::from(dir)).map_err(|e| e.to_string())?;
            Ok(json!({ "ruta": r.to_string_lossy() }))
        }
        ["traer", rutas @ ..] if !rutas.is_empty() => {
            let rutas: Vec<PathBuf> = rutas.iter().map(PathBuf::from).collect();
            serde_json::to_value(fetch::traer_lo_nuevo(&rutas)).map_err(|e| e.to_string())
        }
        [] | ["ayuda"] | ["--help"] | ["-h"] => Ok(json!({ "ayuda": AYUDA })),
        _ => Err(format!("Comando no reconocido. {AYUDA}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match ejecutar(&args) {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).unwrap_or_else(|_| "null".into())),
        Err(e) => {
            println!("{}", json!({ "error": e }));
            std::process::exit(1);
        }
    }
}
