//! La mesa de trabajo: ver cambios, prepararlos y hacer un surco (commit).
//! Escribe con el `git` del sistema (`git_cmd`). No descarta nada del usuario.

use crate::git_cmd::{correr, git};
use crate::repo::ViniloError;
use serde::Serialize;
use std::path::Path;

/// Tamaño máximo del diff por archivo, en bytes (mismo criterio que detail.rs).
const MAX_DIFF: usize = 200 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CambioArchivo {
    pub ruta: String,
    /// Estado en el área preparada: ' ' si no hay, o A, M, D, R, C...
    pub estado_preparado: char,
    /// Estado sin preparar: ' ' si no hay, M, D, o '?' si no está rastreado.
    pub estado_sin_preparar: char,
}

fn punto(c: char) -> char {
    if c == '.' { ' ' } else { c }
}

fn hay_cabeza(ruta: &Path) -> Result<bool, ViniloError> {
    Ok(correr(ruta, &["rev-parse", "--verify", "--quiet", "HEAD"])?.exito)
}

/// Cambios del disco: preparados, sin preparar y no rastreados.
pub fn estado(ruta: &Path) -> Result<Vec<CambioArchivo>, ViniloError> {
    let crudo = git(
        ruta,
        &["-c", "core.quotepath=false", "status", "--porcelain=v2", "-z", "-uall", "--no-renames"],
    )?;
    let mut out = Vec::new();
    for l in crudo.split('\0').filter(|l| !l.is_empty()) {
        let tipo = l.chars().next().unwrap_or(' ');
        let campos = match tipo {
            '1' => 9,
            'u' => 11,
            '?' => 2,
            _ => continue,
        };
        let partes: Vec<&str> = l.splitn(campos, ' ').collect();
        if partes.len() < campos {
            continue;
        }
        let ruta_a = partes[campos - 1].to_string();
        if tipo == '?' {
            out.push(CambioArchivo { ruta: ruta_a, estado_preparado: ' ', estado_sin_preparar: '?' });
        } else {
            let mut xy = partes[1].chars();
            let x = punto(xy.next().unwrap_or('.'));
            let y = punto(xy.next().unwrap_or('.'));
            out.push(CambioArchivo { ruta: ruta_a, estado_preparado: x, estado_sin_preparar: y });
        }
    }
    out.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    Ok(out)
}

fn con_rutas(ruta: &Path, base: &[&str], archivos: &[String]) -> Result<(), ViniloError> {
    if archivos.is_empty() {
        return Ok(());
    }
    let mut args: Vec<&str> = vec!["--literal-pathspecs"];
    args.extend_from_slice(base);
    args.push("--");
    args.extend(archivos.iter().map(String::as_str));
    git(ruta, &args).map(|_| ())
}

/// Prepara archivos (nuevos, modificados o borrados) para el próximo surco.
pub fn preparar(ruta: &Path, archivos: &[String]) -> Result<(), ViniloError> {
    con_rutas(ruta, &["add", "-A"], archivos)
}

/// Saca archivos del área preparada sin tocar su contenido en disco.
pub fn quitar_de_preparados(ruta: &Path, archivos: &[String]) -> Result<(), ViniloError> {
    if hay_cabeza(ruta)? {
        con_rutas(ruta, &["restore", "--staged"], archivos)
    } else {
        con_rutas(ruta, &["rm", "--cached", "-r", "-q"], archivos)
    }
}

/// Diff de un archivo: preparado (contra el último surco) o sin preparar.
pub fn diff_archivo(ruta: &Path, archivo: &str, preparado: bool) -> Result<String, ViniloError> {
    let mut args: Vec<&str> = vec!["-c", "core.quotepath=false", "--literal-pathspecs"];
    args.extend(["diff", "--no-color", "--no-ext-diff", "--no-textconv"]);
    if preparado {
        args.push("--cached");
    }
    args.extend(["--", archivo]);
    let mut s = correr(ruta, &args)?;
    if !s.exito {
        let linea = s.err.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("git falló");
        return Err(ViniloError::Git(linea.chars().take(200).collect()));
    }
    if s.out.is_empty() && !preparado {
        // ¿Archivo nuevo sin rastrear? Se muestra entero como agregado.
        let rastreado =
            correr(ruta, &["--literal-pathspecs", "ls-files", "--error-unmatch", "--", archivo])?.exito;
        if !rastreado && ruta.join(archivo).is_file() {
            // Sale con código 1 cuando hay diferencias: es normal.
            s = correr(
                ruta,
                &["diff", "--no-index", "--no-color", "--no-ext-diff", "--", "/dev/null", archivo],
            )?;
        }
    }
    Ok(limpiar(&s.out))
}

fn limpiar(texto: &str) -> String {
    if texto.lines().any(|l| l.starts_with("Binary files ") || l == "GIT binary patch") {
        return "Binario".to_string();
    }
    if texto.len() <= MAX_DIFF {
        return texto.to_string();
    }
    let mut corte = MAX_DIFF;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    format!("{}\n… diff recortado", &texto[..corte])
}

/// Hace un surco (commit) con lo preparado. Devuelve el id completo.
pub fn hacer_surco(ruta: &Path, mensaje: &str) -> Result<String, ViniloError> {
    if mensaje.trim().is_empty() {
        return Err(ViniloError::Git("Escribe un mensaje para el surco.".into()));
    }
    let preparados = git(ruta, &["diff", "--cached", "--name-only"])?;
    if preparados.trim().is_empty() {
        return Err(ViniloError::Git(
            "No hay nada preparado: prepara al menos un archivo antes de hacer el surco.".into(),
        ));
    }
    git(ruta, &["commit", "-q", "-m", mensaje.trim()])?;
    Ok(git(ruta, &["rev-parse", "HEAD"])?.trim().to_string())
}
