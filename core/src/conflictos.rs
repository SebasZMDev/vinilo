//! Mezclas en curso: iniciarlas para revisar o resolver, ver su estado, abortarlas o terminarlas.
//! Todo por `git_cmd`; las listas de archivos usan `-z` para soportar tildes y espacios.

use crate::git_cmd::{correr, git};
use crate::pistas::{bloquea_cambios, exigir_existe, pista_actual, validar_nombre, ResultadoMezcla};
use crate::repo::ViniloError;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoMezcla {
    /// Si hay conflicto aborta y avisa.
    Rapida,
    /// `--no-commit --no-ff`: deja la mezcla en curso siempre, para revisar.
    Vista,
    /// Si hay conflicto la deja en curso; si no, hace el surco.
    Resolver,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EstadoMezcla {
    pub en_curso: bool,
    pub pista: Option<String>,
    pub sin_resolver: Vec<String>,
    pub resueltos: Vec<String>,
}

fn error(msg: impl Into<String>) -> ViniloError {
    ViniloError::Git(msg.into())
}

fn lista_z(s: &str) -> Vec<String> {
    s.split('\0').filter(|x| !x.is_empty()).map(String::from).collect()
}

fn hay_mezcla(ruta: &Path) -> Result<bool, ViniloError> {
    Ok(correr(ruta, &["rev-parse", "-q", "--verify", "MERGE_HEAD"])?.exito)
}

fn sin_resolver(ruta: &Path) -> Result<Vec<String>, ViniloError> {
    Ok(lista_z(&git(ruta, &["diff", "--name-only", "--diff-filter=U", "-z"])?))
}

pub fn iniciar_mezcla(ruta: &Path, pista: &str, modo: ModoMezcla) -> Result<ResultadoMezcla, ViniloError> {
    validar_nombre(ruta, pista)?;
    exigir_existe(ruta, pista)?;
    if pista_actual(ruta)?.is_none() {
        return Err(error("No hay una pista actual (HEAD suelto): cámbiate a una pista antes de mezclar"));
    }
    if hay_mezcla(ruta)? {
        return Err(error("Ya hay una mezcla en curso: termínala o abórtala primero"));
    }
    let args: Vec<&str> = if modo == ModoMezcla::Vista {
        vec!["merge", "--no-commit", "--no-ff", pista]
    } else {
        vec!["merge", "--no-edit", pista]
    };
    let s = correr(ruta, &args)?;
    if s.exito {
        if s.out.contains("Already up to date") {
            return Ok(ResultadoMezcla::YaAlDia);
        }
        return Ok(if modo == ModoMezcla::Vista {
            ResultadoMezcla::EnCurso { archivos: vec![] }
        } else {
            ResultadoMezcla::Mezclada
        });
    }
    let archivos = sin_resolver(ruta)?;
    if archivos.is_empty() {
        if bloquea_cambios(&s.err) {
            return Err(error("No puedo mezclar: tienes cambios sin guardar que chocan. Guárdalos (commit) o descártalos primero"));
        }
        let linea = s.err.lines().chain(s.out.lines()).map(str::trim).find(|l| !l.is_empty()).unwrap_or("git falló");
        return Err(error(linea.chars().take(200).collect::<String>()));
    }
    if modo == ModoMezcla::Rapida {
        git(ruta, &["merge", "--abort"])?;
        Ok(ResultadoMezcla::Conflicto { archivos })
    } else {
        Ok(ResultadoMezcla::EnCurso { archivos })
    }
}

pub fn estado_mezcla(ruta: &Path) -> Result<EstadoMezcla, ViniloError> {
    if !hay_mezcla(ruta)? {
        return Ok(EstadoMezcla { en_curso: false, pista: None, sin_resolver: vec![], resueltos: vec![] });
    }
    let sin = sin_resolver(ruta)?;
    let resueltos = lista_z(&git(ruta, &["diff", "--cached", "--name-only", "-z"])?)
        .into_iter()
        .filter(|f| !sin.contains(f))
        .collect();
    let pista = correr(ruta, &["rev-parse", "--git-path", "MERGE_MSG"])
        .ok()
        .filter(|s| s.exito)
        .and_then(|s| {
            let p = Path::new(s.out.trim()).to_path_buf();
            let p = if p.is_absolute() { p } else { ruta.join(p) };
            std::fs::read_to_string(p).ok()
        })
        .and_then(|m| {
            let l = m.lines().next()?.to_string();
            let a = l.find('\'')?;
            let b = l[a + 1..].find('\'')?;
            Some(l[a + 1..a + 1 + b].to_string())
        });
    Ok(EstadoMezcla { en_curso: true, pista, sin_resolver: sin, resueltos })
}

pub fn abortar_mezcla(ruta: &Path) -> Result<(), ViniloError> {
    if !hay_mezcla(ruta)? {
        return Err(error("No hay ninguna mezcla en curso que abortar"));
    }
    git(ruta, &["merge", "--abort"]).map(|_| ())
}

pub fn terminar_mezcla(ruta: &Path) -> Result<String, ViniloError> {
    let est = estado_mezcla(ruta)?;
    if !est.en_curso {
        return Err(error("No hay ninguna mezcla en curso que terminar"));
    }
    if !est.sin_resolver.is_empty() {
        return Err(error(format!("Aún hay archivos sin resolver: {}", est.sin_resolver.join(", "))));
    }
    if !est.resueltos.is_empty() {
        let lit: Vec<String> = est.resueltos.iter().map(|f| format!(":(literal){f}")).collect();
        let mut args: Vec<&str> = vec!["grep", "--cached", "-l", "-z", "-E", "^<<<<<<< ", "--"];
        args.extend(lit.iter().map(String::as_str));
        let g = correr(ruta, &args)?;
        if g.exito && !g.out.is_empty() {
            return Err(error(format!("Quedan marcadores de conflicto (<<<<<<<) en: {}", lista_z(&g.out).join(", "))));
        }
    }
    git(ruta, &["commit", "--no-edit"])?;
    Ok(git(ruta, &["rev-parse", "--short", "HEAD"])?.trim().to_string())
}

// ---------- Resolución de conflictos por archivo ----------

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Trozo {
    Comun { texto: String },
    Conflicto { nuestro: String, suyo: String, base: Option<String> },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchivoEnConflicto {
    pub ruta: String,
    pub binario: bool,
    pub trozos: Vec<Trozo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadoCompleto {
    Nuestro,
    Suyo,
}

/// Rechaza rutas vacías, absolutas, con `..`, con nulos o que empiecen con `-`.
fn validar_ruta(archivo: &str) -> Result<(), ViniloError> {
    if archivo.is_empty() || archivo.contains('\0') {
        return Err(error("Nombre de archivo no válido"));
    }
    if archivo.starts_with('-') {
        return Err(error("Nombre de archivo no válido: no puede empezar con «-»"));
    }
    let p = Path::new(archivo);
    if p.is_absolute() || archivo.starts_with('/') || archivo.starts_with('\\') || archivo.chars().nth(1) == Some(':') {
        return Err(error("Nombre de archivo no válido: no puede ser una ruta absoluta"));
    }
    if archivo.split(['/', '\\']).any(|c| c == "..") {
        return Err(error("Nombre de archivo no válido: no puede contener «..»"));
    }
    Ok(())
}

/// Valida el nombre y que el archivo esté en la lista de sin resolver.
fn exigir_en_conflicto(ruta: &Path, archivo: &str) -> Result<(), ViniloError> {
    validar_ruta(archivo)?;
    let est = estado_mezcla(ruta)?;
    if !est.en_curso {
        return Err(error("No hay ninguna mezcla en curso"));
    }
    if !est.sin_resolver.iter().any(|f| f == archivo) {
        return Err(error(format!("«{archivo}» no está en conflicto")));
    }
    Ok(())
}

/// Ruta en disco, comprobando que (ya resuelta) quede dentro de la carpeta de trabajo.
fn ruta_segura(ruta: &Path, archivo: &str) -> Result<std::path::PathBuf, ViniloError> {
    let raiz = ruta.canonicalize().map_err(|e| error(format!("No se pudo abrir la carpeta de trabajo: {e}")))?;
    let p = raiz.join(archivo);
    let real = if p.exists() {
        p.canonicalize()
    } else {
        p.parent().unwrap_or(&raiz).canonicalize().map(|d| d.join(p.file_name().unwrap_or_default()))
    }
    .map_err(|e| error(format!("No se pudo resolver «{archivo}»: {e}")))?;
    if !real.starts_with(&raiz) {
        return Err(error(format!("«{archivo}» queda fuera de la carpeta de trabajo")));
    }
    Ok(real)
}

fn partir_trozos(texto: &str) -> Result<Vec<Trozo>, ViniloError> {
    #[derive(PartialEq)]
    enum E {
        Comun,
        Nuestro,
        Base,
        Suyo,
    }
    let mut est = E::Comun;
    let (mut comun, mut nuestro, mut suyo, mut base) = (String::new(), String::new(), String::new(), None::<String>);
    let mut trozos = Vec::new();
    for l in texto.split_inclusive('\n') {
        let sin_eol = l.trim_end_matches(['\n', '\r']);
        match est {
            E::Comun if sin_eol.starts_with("<<<<<<<") => {
                if !comun.is_empty() {
                    trozos.push(Trozo::Comun { texto: std::mem::take(&mut comun) });
                }
                est = E::Nuestro;
            }
            E::Nuestro if sin_eol.starts_with("|||||||") => {
                base = Some(String::new());
                est = E::Base;
            }
            E::Nuestro | E::Base if sin_eol == "=======" => est = E::Suyo,
            E::Suyo if sin_eol.starts_with(">>>>>>>") => {
                trozos.push(Trozo::Conflicto {
                    nuestro: std::mem::take(&mut nuestro),
                    suyo: std::mem::take(&mut suyo),
                    base: base.take(),
                });
                est = E::Comun;
            }
            E::Comun => comun.push_str(l),
            E::Nuestro => nuestro.push_str(l),
            E::Base => base.get_or_insert_with(String::new).push_str(l),
            E::Suyo => suyo.push_str(l),
        }
    }
    if est != E::Comun {
        return Err(error("Marcadores de conflicto incompletos en el archivo"));
    }
    if !comun.is_empty() {
        trozos.push(Trozo::Comun { texto: comun });
    }
    Ok(trozos)
}

pub fn leer_conflicto(ruta: &Path, archivo: &str) -> Result<ArchivoEnConflicto, ViniloError> {
    exigir_en_conflicto(ruta, archivo)?;
    let binario = |r: &str| ArchivoEnConflicto { ruta: r.to_string(), binario: true, trozos: vec![] };
    let p = ruta_segura(ruta, archivo)?;
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(binario(archivo)),
        Err(e) => return Err(error(format!("No se pudo leer «{archivo}»: {e}"))),
    };
    if bytes.contains(&0) {
        return Ok(binario(archivo));
    }
    let Ok(texto) = String::from_utf8(bytes) else { return Ok(binario(archivo)) };
    let trozos = partir_trozos(&texto)?;
    // Sin marcadores (p. ej. modify/delete con el archivo presente): solo se puede elegir un lado.
    if !trozos.iter().any(|t| matches!(t, Trozo::Conflicto { .. })) {
        return Ok(binario(archivo));
    }
    Ok(ArchivoEnConflicto { ruta: archivo.to_string(), binario: false, trozos })
}

/// Etapas del índice (2 = nuestro, 3 = suyo) que existen para el archivo.
fn etapas(ruta: &Path, archivo: &str) -> Result<Vec<u8>, ViniloError> {
    let lit = format!(":(literal){archivo}");
    let s = git(ruta, &["ls-files", "-u", "-z", "--", &lit])?;
    Ok(lista_z(&s)
        .iter()
        .filter_map(|e| {
            let (meta, nombre) = e.split_once('\t')?;
            if nombre != archivo {
                return None;
            }
            meta.split(' ').nth(2)?.parse::<u8>().ok()
        })
        .collect())
}

pub fn resolver_con_lado(ruta: &Path, archivo: &str, lado: LadoCompleto) -> Result<(), ViniloError> {
    exigir_en_conflicto(ruta, archivo)?;
    ruta_segura(ruta, archivo)?;
    let (etapa, flag) = match lado {
        LadoCompleto::Nuestro => (2u8, "--ours"),
        LadoCompleto::Suyo => (3u8, "--theirs"),
    };
    if etapas(ruta, archivo)?.contains(&etapa) {
        git(ruta, &["--literal-pathspecs", "checkout", flag, "--", archivo])?;
        git(ruta, &["--literal-pathspecs", "add", "--", archivo])?;
    } else {
        // Ese lado borró el archivo (modify/delete).
        git(ruta, &["--literal-pathspecs", "rm", "-q", "--", archivo])?;
    }
    Ok(())
}

pub fn resolver_archivo(ruta: &Path, archivo: &str, texto_final: &str) -> Result<(), ViniloError> {
    exigir_en_conflicto(ruta, archivo)?;
    if texto_final.split('\n').any(|l| ["<<<<<<<", "=======", ">>>>>>>"].iter().any(|m| l.starts_with(m))) {
        return Err(error("El texto final aún tiene marcadores de conflicto (<<<<<<<, ======= o >>>>>>>)"));
    }
    let p = ruta_segura(ruta, archivo)?;
    std::fs::write(&p, texto_final.as_bytes()).map_err(|e| error(format!("No se pudo escribir «{archivo}»: {e}")))?;
    git(ruta, &["--literal-pathspecs", "add", "--", archivo])?;
    Ok(())
}
