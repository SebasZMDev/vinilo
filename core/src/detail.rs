//! Detalle de un surco: mensaje, archivos cambiados y diff (usa el `git` del sistema).

use crate::repo::{Disco, ViniloError, git_err};
use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

/// Tamaño máximo del diff por archivo, en bytes.
const MAX_DIFF: usize = 200 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct ArchivoCambiado {
    pub ruta: String,
    pub estado: char,
    pub diff: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetalleSurco {
    pub id: String,
    pub mensaje: String,
    pub archivos: Vec<ArchivoCambiado>,
}

impl Disco {
    fn carpeta_git(&self) -> PathBuf {
        self.repo
            .workdir()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.repo.git_dir().to_path_buf())
    }

    /// Ejecuta git sin shell; devuelve la salida cruda si termina bien.
    fn git_salida(&self, args: &[&str]) -> Result<Vec<u8>, ViniloError> {
        let mut cmd = Command::new("git");
        let o = crate::git_cmd::sin_ventana(&mut cmd)
            .args(["--literal-pathspecs", "-c", "core.quotepath=false", "-C"])
            .arg(self.carpeta_git())
            .args(args)
            .output()
            .map_err(|e| git_err(format!("no se pudo ejecutar git: {e}")))?;
        if !o.status.success() {
            return Err(git_err(String::from_utf8_lossy(&o.stderr).trim()));
        }
        Ok(o.stdout)
    }

    pub fn detalle(&self, id: &str) -> Result<DetalleSurco, ViniloError> {
        let valido = (4..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit());
        if !valido {
            return Err(ViniloError::SurcoNoExiste(id.to_string()));
        }
        let spec = format!("{id}^{{commit}}");
        let completo = self
            .git_salida(&["rev-parse", "--verify", "--quiet", &spec])
            .map_err(|_| ViniloError::SurcoNoExiste(id.to_string()))?;
        let completo = String::from_utf8_lossy(&completo).trim().to_string();

        let mensaje = self.git_salida(&["log", "-1", "--format=%B", &completo, "--"])?;
        let mensaje = String::from_utf8_lossy(&mensaje).trim_end().to_string();

        // Base de comparación: primer padre, o el árbol vacío en el surco inicial.
        let padre = self
            .git_salida(&["rev-parse", "--verify", "--quiet", &format!("{completo}^1")])
            .ok()
            .map(|b| String::from_utf8_lossy(&b).trim().to_string())
            .filter(|s| !s.is_empty());
        // Surco inicial: `diff-tree --root`; con padre: `diff-tree padre surco`.
        let comparar: Vec<&str> = match padre.as_deref() {
            Some(p) => vec!["diff-tree", "-r", "--no-commit-id", "--no-renames", p, &completo],
            None => vec!["diff-tree", "-r", "--root", "--no-commit-id", "--no-renames", &completo],
        };
        let con = |extra: &[&str], ruta: Option<&str>| {
            let mut v: Vec<&str> = vec![comparar[0]];
            v.extend_from_slice(extra);
            v.extend_from_slice(&comparar[1..]);
            v.push("--");
            if let Some(r) = ruta {
                v.push(r);
            }
            self.git_salida(&v)
        };

        let lista = con(&["--name-status", "-z"], None)?;
        let mut partes = lista.split(|b| *b == 0).filter(|p| !p.is_empty());
        let mut archivos = Vec::new();
        while let (Some(est), Some(ruta)) = (partes.next(), partes.next()) {
            let estado = est.first().map(|b| *b as char).unwrap_or('M');
            let ruta = String::from_utf8_lossy(ruta).into_owned();
            let crudo = con(&["-p", "--no-color", "--no-ext-diff", "--no-textconv"], Some(&ruta))?;
            archivos.push(ArchivoCambiado { ruta, estado, diff: limpiar_diff(&crudo) });
        }
        Ok(DetalleSurco { id: completo, mensaje, archivos })
    }
}

fn limpiar_diff(crudo: &[u8]) -> String {
    let texto = String::from_utf8_lossy(crudo);
    if texto.lines().any(|l| l.starts_with("Binary files ") || l == "GIT binary patch") {
        return "Binario".to_string();
    }
    if texto.len() <= MAX_DIFF {
        return texto.into_owned();
    }
    let mut corte = MAX_DIFF;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    format!("{}\n… diff recortado", &texto[..corte])
}
