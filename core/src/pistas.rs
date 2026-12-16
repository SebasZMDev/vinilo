//! Operaciones que escriben sobre las pistas (ramas): crear, cambiar, borrar y mezclar.
//! Usan el `git` del sistema. Nunca fuerzan nada (sin `--force`, `reset --hard`, `clean` ni `branch -D`).

use crate::git_cmd::{correr, git};
use crate::repo::ViniloError;
use serde::Serialize;
use std::path::Path;

/// Resultado de mezclar una pista en la actual.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum ResultadoMezcla {
    Mezclada,
    YaAlDia,
    /// Hubo conflicto: la mezcla se abortó y el repositorio quedó como estaba.
    Conflicto { archivos: Vec<String> },
}

fn error(msg: impl Into<String>) -> ViniloError {
    ViniloError::Git(msg.into())
}

fn validar_nombre(ruta: &Path, nombre: &str) -> Result<(), ViniloError> {
    let ok = !nombre.trim().is_empty()
        && !nombre.starts_with('-')
        && correr(ruta, &["check-ref-format", "--branch", nombre])?.exito;
    if ok {
        Ok(())
    } else {
        Err(error(format!("«{nombre}» no es un nombre válido para una pista")))
    }
}

fn existe(ruta: &Path, nombre: &str) -> Result<bool, ViniloError> {
    let r = format!("refs/heads/{nombre}");
    Ok(correr(ruta, &["rev-parse", "--verify", "--quiet", &r])?.exito)
}

fn exigir_existe(ruta: &Path, nombre: &str) -> Result<(), ViniloError> {
    if existe(ruta, nombre)? {
        Ok(())
    } else {
        Err(ViniloError::PistaNoExiste(nombre.to_string()))
    }
}

fn pista_actual(ruta: &Path) -> Result<Option<String>, ViniloError> {
    let s = correr(ruta, &["symbolic-ref", "--short", "-q", "HEAD"])?;
    Ok(s.exito.then(|| s.out.trim().to_string()).filter(|n| !n.is_empty()))
}

fn bloquea_cambios(err: &str) -> bool {
    err.contains("would be overwritten") || err.contains("local changes") || err.contains("Please commit")
}

/// Crea una pista (desde `desde` o desde donde estás). Si `cambiar`, te pasa a ella.
pub fn crear_pista(ruta: &Path, nombre: &str, desde: Option<&str>, cambiar: bool) -> Result<(), ViniloError> {
    validar_nombre(ruta, nombre)?;
    if existe(ruta, nombre)? {
        return Err(error(format!("Ya existe una pista llamada «{nombre}»")));
    }
    let base = desde.map(str::trim).filter(|d| !d.is_empty());
    if let Some(b) = base {
        let spec = format!("{b}^{{commit}}");
        if b.starts_with('-') || !correr(ruta, &["rev-parse", "--verify", "--quiet", &spec])?.exito {
            return Err(error(format!("No encuentro «{b}» para crear la pista desde ahí")));
        }
    }
    let mut args: Vec<&str> = if cambiar { vec!["switch", "-c", nombre] } else { vec!["branch", nombre] };
    if let Some(b) = base {
        args.push(b);
    }
    let s = correr(ruta, &args)?;
    if s.exito {
        Ok(())
    } else if bloquea_cambios(&s.err) {
        Err(error("Tienes cambios sin guardar que impiden crear la pista y pasarte a ella. Guárdalos (commit) o descártalos primero"))
    } else {
        git(ruta, &args).map(|_| ())
    }
}

/// Cambia a otra pista. Sin forzar: si hay cambios que lo impiden, falla con un mensaje claro.
pub fn cambiar_pista(ruta: &Path, nombre: &str) -> Result<(), ViniloError> {
    validar_nombre(ruta, nombre)?;
    exigir_existe(ruta, nombre)?;
    let s = correr(ruta, &["switch", nombre])?;
    if s.exito {
        Ok(())
    } else if bloquea_cambios(&s.err) {
        Err(error(format!(
            "No puedo pasar a «{nombre}»: tienes cambios sin guardar que se perderían. Guárdalos (commit) o descártalos primero"
        )))
    } else {
        git(ruta, &["switch", nombre]).map(|_| ())
    }
}

/// Borra una pista ya mezclada (`git branch -d`). Nunca la actual ni una sin mezclar.
pub fn borrar_pista(ruta: &Path, nombre: &str) -> Result<(), ViniloError> {
    validar_nombre(ruta, nombre)?;
    exigir_existe(ruta, nombre)?;
    if pista_actual(ruta)?.as_deref() == Some(nombre) {
        return Err(error(format!("No puedes borrar «{nombre}» porque es la pista actual. Cámbiate a otra primero")));
    }
    let s = correr(ruta, &["branch", "-d", nombre])?;
    if s.exito {
        Ok(())
    } else if s.err.contains("not fully merged") {
        Err(error(format!("«{nombre}» tiene surcos sin mezclar; no la borro para no perder trabajo")))
    } else {
        git(ruta, &["branch", "-d", nombre]).map(|_| ())
    }
}

/// Mezcla `pista` en la pista actual. Si hay conflicto, aborta y deja el repo limpio.
pub fn mezclar(ruta: &Path, pista: &str) -> Result<ResultadoMezcla, ViniloError> {
    validar_nombre(ruta, pista)?;
    exigir_existe(ruta, pista)?;
    if pista_actual(ruta)?.is_none() {
        return Err(error("No hay una pista actual (HEAD suelto): cámbiate a una pista antes de mezclar"));
    }
    let s = correr(ruta, &["merge", "--no-edit", pista])?;
    if s.exito {
        return Ok(if s.out.contains("Already up to date") { ResultadoMezcla::YaAlDia } else { ResultadoMezcla::Mezclada });
    }
    let u = correr(ruta, &["diff", "--name-only", "--diff-filter=U"])?;
    let archivos: Vec<String> = u.out.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    if archivos.is_empty() {
        if bloquea_cambios(&s.err) {
            return Err(error("No puedo mezclar: tienes cambios sin guardar que chocan. Guárdalos (commit) o descártalos primero"));
        }
        let linea = s.err.lines().chain(s.out.lines()).map(str::trim).find(|l| !l.is_empty()).unwrap_or("git falló");
        return Err(error(linea.chars().take(200).collect::<String>()));
    }
    git(ruta, &["merge", "--abort"])?;
    Ok(ResultadoMezcla::Conflicto { archivos })
}
