//! Lectura de un repositorio Git: surcos (commits) y pistas (ramas).

use gix::bstr::ByteSlice;
use gix::revision::walk::Sorting;
use gix::traverse::commit::simple::CommitTimeOrder;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ViniloError {
    #[error("La carpeta {0:?} no es un repositorio Git")]
    NoEsRepo(PathBuf),
    #[error("Error de Git: {0}")]
    Git(String),
    #[error("La pista \"{0}\" no existe en este repositorio")]
    PistaNoExiste(String),
    #[error("El surco \"{0}\" no existe en este repositorio")]
    SurcoNoExiste(String),
}

pub(crate) fn git_err(e: impl std::fmt::Display) -> ViniloError {
    ViniloError::Git(e.to_string())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Surco {
    pub id: String,
    pub padres: Vec<String>,
    pub autor: String,
    pub email: String,
    pub fecha: i64,
    pub resumen: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Pista {
    pub nombre: String,
    pub punta: String,
    pub remota: bool,
    pub actual: bool,
}

pub struct Disco {
    pub(crate) repo: gix::Repository,
}

/// Abre el repositorio en `ruta` (sin buscar en carpetas superiores).
pub fn abrir(ruta: &Path) -> Result<Disco, ViniloError> {
    let es_repo = ruta.join(".git").exists() || gix::discover::is_git(ruta).is_ok();
    if !es_repo {
        return Err(ViniloError::NoEsRepo(ruta.to_path_buf()));
    }
    let repo = gix::open(ruta).map_err(git_err)?;
    Ok(Disco { repo })
}

impl Disco {
    pub fn pistas(&self) -> Result<Vec<Pista>, ViniloError> {
        let actual = self
            .repo
            .head_name()
            .map_err(git_err)?
            .map(|n| n.as_bstr().to_string());
        let refs = self.repo.references().map_err(git_err)?;
        let mut out = Vec::new();
        let ramas = refs.local_branches().map_err(git_err)?.map(|r| (r, false));
        let remotas = refs.remote_branches().map_err(git_err)?.map(|r| (r, true));
        for (r, remota) in ramas.chain(remotas) {
            let mut r = r.map_err(git_err)?;
            let completo = r.name().as_bstr().to_string();
            let nombre = r.name().shorten().to_string();
            if remota && nombre.ends_with("/HEAD") {
                continue;
            }
            let punta = match r.peel_to_id() {
                Ok(id) => id.to_string(),
                Err(_) => continue,
            };
            out.push(Pista {
                nombre,
                punta,
                remota,
                actual: !remota && actual.as_deref() == Some(completo.as_str()),
            });
        }
        Ok(out)
    }

    /// Surcos desde HEAD, más nuevo primero, paginados.
    pub fn surcos(&self, desde: usize, cantidad: usize) -> Result<Vec<Surco>, ViniloError> {
        let Ok(head) = self.repo.head_id() else {
            return Ok(Vec::new()); // repo sin commits
        };
        let walk = self
            .repo
            .rev_walk([head.detach()])
            .sorting(Sorting::ByCommitTime(CommitTimeOrder::NewestFirst))
            .all()
            .map_err(git_err)?;
        let mut out = Vec::new();
        for info in walk.skip(desde).take(cantidad) {
            let info = info.map_err(git_err)?;
            out.push(surco_de(&info)?);
        }
        Ok(out)
    }
}

/// Convierte un paso del recorrido en un `Surco`.
pub(crate) fn surco_de(info: &gix::revision::walk::Info<'_>) -> Result<Surco, ViniloError> {
    let commit = info.object().map_err(git_err)?;
    let autor = commit.author().map_err(git_err)?;
    let mensaje = commit.message_raw_sloppy();
    let resumen = mensaje.lines().next().unwrap_or_default().to_str_lossy().trim().to_string();
    Ok(Surco {
        id: info.id.to_string(),
        padres: info.parent_ids().map(|p| p.to_string()).collect(),
        autor: autor.name.to_str_lossy().into_owned(),
        email: autor.email.to_str_lossy().into_owned(),
        fecha: autor.seconds(),
        resumen,
    })
}
