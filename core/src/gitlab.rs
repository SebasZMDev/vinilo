//! GitLab a través de `glab`: listar tus proyectos y clonarlos.
//!
//! Vinilo no guarda ni ve ningún token: usa la sesión que `glab` ya tiene (su llavero).
//! Solo lee la lista de proyectos y clona en carpetas nuevas; nunca borra ni sobrescribe.

use crate::repo::ViniloError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Un proyecto de GitLab tal como lo muestra Vinilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProyectoRemoto {
    /// Ruta completa, p. ej. `grupo/subgrupo/proyecto`.
    pub ruta: String,
    pub nombre: String,
    pub descripcion: String,
    /// Fecha ISO de la última actividad (vacía si GitLab no la da).
    pub ultima_actividad: String,
    pub archivado: bool,
}

#[derive(Deserialize)]
struct ProyectoCrudo {
    path_with_namespace: Option<String>,
    name: Option<String>,
    description: Option<String>,
    last_activity_at: Option<String>,
    archived: Option<bool>,
}

fn glab(args: &[&str], dir: Option<&Path>) -> Result<(bool, String, String), ViniloError> {
    let mut c = Command::new("glab");
    c.args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("NO_PROMPT", "true")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = dir {
        c.current_dir(d);
    }
    let o = c
        .output()
        .map_err(|_| ViniloError::Git("No se encontró `glab`. Instálalo e inicia sesión con `glab auth login`.".into()))?;
    Ok((
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    ))
}

fn primera_linea(texto: &str) -> String {
    texto
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("glab falló")
        .chars()
        .take(200)
        .collect()
}

/// `true` si `glab` está instalado y con sesión iniciada.
pub fn glab_listo() -> bool {
    matches!(glab(&["auth", "status"], None), Ok((true, _, _)))
}

/// Convierte la salida JSON de `glab repo list -F json`. Acepta una lista o varias seguidas
/// (así sale con `--paginate`). Ordena por nombre de ruta.
pub fn parsear_proyectos(json: &str) -> Result<Vec<ProyectoRemoto>, ViniloError> {
    let mut todos = Vec::new();
    for pagina in serde_json::Deserializer::from_str(json).into_iter::<Vec<ProyectoCrudo>>() {
        let pagina = pagina.map_err(|_| ViniloError::Git("La respuesta de glab no tiene el formato esperado.".into()))?;
        for p in pagina {
            let Some(ruta) = p.path_with_namespace.filter(|r| !r.is_empty()) else { continue };
            todos.push(ProyectoRemoto {
                nombre: p.name.unwrap_or_else(|| ruta.rsplit('/').next().unwrap_or(&ruta).to_string()),
                ruta,
                descripcion: p.description.unwrap_or_default(),
                ultima_actividad: p.last_activity_at.unwrap_or_default(),
                archivado: p.archived.unwrap_or(false),
            });
        }
    }
    todos.sort_by(|a, b| a.ruta.to_lowercase().cmp(&b.ruta.to_lowercase()));
    todos.dedup_by(|a, b| a.ruta == b.ruta);
    Ok(todos)
}

/// Proyectos de los que eres miembro (los de tu trabajo y los tuyos).
pub fn listar_proyectos() -> Result<Vec<ProyectoRemoto>, ViniloError> {
    let (ok, out, err) = glab(&["repo", "list", "--member", "-F", "json", "--paginate"], None)?;
    if !ok {
        return Err(ViniloError::Git(primera_linea(&err)));
    }
    parsear_proyectos(&out)
}

/// Una ruta de proyecto válida: segmentos de letras, números, `.`, `_` o `-`, sin `..`
/// y sin que ninguno empiece con `-` (para que `glab` no lo tome como opción).
pub fn ruta_valida(ruta: &str) -> bool {
    let segmentos: Vec<&str> = ruta.split('/').collect();
    segmentos.len() >= 2
        && segmentos.iter().all(|s| {
            !s.is_empty()
                && *s != "."
                && *s != ".."
                && !s.starts_with('-')
                && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        })
}

/// Clona `proyecto` en `<carpeta_padre>/<nombre del proyecto>`. Falla si esa carpeta ya existe.
/// Devuelve la ruta de la carpeta clonada.
pub fn clonar(proyecto: &str, carpeta_padre: &Path) -> Result<PathBuf, ViniloError> {
    if !ruta_valida(proyecto) {
        return Err(ViniloError::Git("La ruta del proyecto no es válida.".into()));
    }
    if !carpeta_padre.is_dir() {
        return Err(ViniloError::Git("La carpeta de destino no existe.".into()));
    }
    let nombre = proyecto.rsplit('/').next().unwrap_or(proyecto);
    let destino = carpeta_padre.join(nombre);
    if destino.exists() {
        return Err(ViniloError::Git(format!("Ya existe una carpeta «{nombre}» en el destino; no se toca.")));
    }
    let destino_txt = destino.to_string_lossy().into_owned();
    let (ok, _out, err) = glab(&["repo", "clone", proyecto, &destino_txt], None)?;
    if !ok {
        return Err(ViniloError::Git(primera_linea(&err)));
    }
    Ok(destino)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const UNA_PAGINA: &str = r#"[
      {"path_with_namespace":"equipo/zeta","name":"Zeta","description":"Servicio Z","last_activity_at":"2026-12-10T10:00:00Z","archived":false},
      {"path_with_namespace":"equipo/alfa","name":"Alfa","description":null,"last_activity_at":"2026-12-12T08:30:00Z","archived":true},
      {"name":"sin ruta"}
    ]"#;

    #[test]
    fn parsea_ordena_y_salta_lo_incompleto() {
        let p = parsear_proyectos(UNA_PAGINA).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].ruta, "equipo/alfa");
        assert!(p[0].archivado);
        assert_eq!(p[0].descripcion, "");
        assert_eq!(p[1].nombre, "Zeta");
    }

    #[test]
    fn parsea_varias_paginas_seguidas_y_quita_repetidos() {
        let json = r#"[{"path_with_namespace":"a/uno","name":"uno"}][{"path_with_namespace":"a/uno","name":"uno"},{"path_with_namespace":"a/dos","name":"dos"}]"#;
        let p = parsear_proyectos(json).unwrap();
        assert_eq!(p.iter().map(|x| x.ruta.as_str()).collect::<Vec<_>>(), ["a/dos", "a/uno"]);
    }

    #[test]
    fn vacio_y_basura() {
        assert!(parsear_proyectos("").unwrap().is_empty());
        assert!(parsear_proyectos("no es json").is_err());
    }

    #[test]
    fn rutas_validas_e_invalidas() {
        assert!(ruta_valida("grupo/proyecto"));
        assert!(ruta_valida("grupo/sub.grupo/mi_proyecto-2"));
        assert!(!ruta_valida("proyecto"));
        assert!(!ruta_valida("--upload-pack=x/y"));
        assert!(!ruta_valida("grupo/-malo"));
        assert!(!ruta_valida("grupo/../otro"));
        assert!(!ruta_valida("grupo//x"));
        assert!(!ruta_valida("grupo/con espacio"));
        assert!(!ruta_valida("https://host/grupo/p"));
    }

    #[test]
    fn clonar_no_pisa_carpetas_existentes() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir(t.path().join("proyecto")).unwrap();
        let e = clonar("grupo/proyecto", t.path()).unwrap_err().to_string();
        assert!(e.contains("Ya existe"), "{e}");
        assert!(clonar("--mala/ruta", t.path()).is_err());
        assert!(clonar("grupo/p", &t.path().join("no-existe")).is_err());
    }
}
