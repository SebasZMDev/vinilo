//! Filtros del disco: por persona (autor) y por pista (rama).

use crate::repo::{Disco, Surco, ViniloError, git_err, surco_de};
use gix::revision::walk::Sorting;
use gix::traverse::commit::simple::CommitTimeOrder;
use serde::{Deserialize, Serialize};

const DESCONOCIDO: &str = "Desconocido";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filtro {
    /// Nombre de la persona; "Desconocido" corresponde a autores sin nombre.
    pub autor: Option<String>,
    /// Nombre de la pista (rama local o remota); `None` = todo el disco (HEAD y todas las pistas).
    pub pista: Option<String>,
}

fn nombre_visible(nombre: &str) -> &str {
    if nombre.trim().is_empty() { DESCONOCIDO } else { nombre }
}

impl Disco {
    fn recorrido(
        &self,
        puntas: Vec<gix::ObjectId>,
    ) -> Result<impl Iterator<Item = Result<gix::revision::walk::Info<'_>, ViniloError>>, ViniloError> {
        Ok(self
            .repo
            .rev_walk(puntas)
            .sorting(Sorting::ByCommitTime(CommitTimeOrder::NewestFirst))
            .all()
            .map_err(git_err)?
            .map(|r| r.map_err(git_err)))
    }

    /// Surcos que cumplen el filtro, más nuevo primero. La paginación
    /// (`desde`, `cantidad`) se aplica sobre el resultado ya filtrado.
    pub fn surcos_filtrados(&self, f: &Filtro, desde: usize, cantidad: usize) -> Result<Vec<Surco>, ViniloError> {
        let puntas = match &f.pista {
            Some(nombre) => {
                let pista = self
                    .pistas()?
                    .into_iter()
                    .find(|p| &p.nombre == nombre)
                    .ok_or_else(|| ViniloError::PistaNoExiste(nombre.clone()))?;
                vec![gix::ObjectId::from_hex(pista.punta.as_bytes()).map_err(git_err)?]
            }
            // Sin filtro: todo el disco, o sea HEAD y la punta de cada pista.
            None => {
                let mut puntas = Vec::new();
                if let Ok(id) = self.repo.head_id() {
                    puntas.push(id.detach());
                }
                for p in self.pistas()? {
                    puntas.push(gix::ObjectId::from_hex(p.punta.as_bytes()).map_err(git_err)?);
                }
                if puntas.is_empty() {
                    return Ok(Vec::new()); // repo sin commits
                }
                puntas
            }
        };
        let mut out = Vec::new();
        let mut vistos = 0usize;
        for info in self.recorrido(puntas)? {
            if out.len() >= cantidad {
                break;
            }
            let info = info?;
            let surco = surco_de(&info)?;
            if let Some(a) = &f.autor
                && nombre_visible(&surco.autor) != a
            {
                continue;
            }
            if vistos >= desde {
                out.push(surco);
            }
            vistos += 1;
        }
        Ok(out)
    }

    /// Autores únicos de todas las pistas (y HEAD), ordenados.
    pub fn autores(&self) -> Result<Vec<String>, ViniloError> {
        let mut puntas: Vec<gix::ObjectId> = Vec::new();
        if let Ok(id) = self.repo.head_id() {
            puntas.push(id.detach());
        }
        for p in self.pistas()? {
            puntas.push(gix::ObjectId::from_hex(p.punta.as_bytes()).map_err(git_err)?);
        }
        if puntas.is_empty() {
            return Ok(Vec::new());
        }
        let mut set = std::collections::BTreeSet::new();
        for info in self.recorrido(puntas)? {
            let info = info?;
            let commit = info.object().map_err(git_err)?;
            let autor = commit.author().map_err(git_err)?;
            let nombre = String::from_utf8_lossy(autor.name.as_ref()).into_owned();
            set.insert(nombre_visible(&nombre).to_string());
        }
        Ok(set.into_iter().collect())
    }
}
