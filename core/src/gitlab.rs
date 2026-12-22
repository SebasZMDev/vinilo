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

/// `glab` sin preguntas interactivas y sin ventana.
fn comando_glab(args: &[&str]) -> Command {
    let mut c = Command::new("glab");
    crate::git_cmd::sin_ventana(&mut c)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GLAB_NO_PROMPT", "true")
        .env_remove("NO_PROMPT")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

fn glab(args: &[&str], dir: Option<&Path>) -> Result<(bool, String, String), ViniloError> {
    let mut c = comando_glab(args);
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
        .find(|l| !l.is_empty() && *l != "ERROR" && !l.starts_with("DEPRECATION WARNING"))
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

/// Quién es un autor de surcos en GitLab: su usuario y la URL de su foto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfilGitlab {
    /// El email del surco con el que se buscó (la UI lo usa de clave).
    pub email: String,
    pub username: String,
    pub avatar_url: String,
}

#[derive(Deserialize)]
struct UsuarioCrudo {
    username: Option<String>,
    name: Option<String>,
    avatar_url: Option<String>,
}

/// Usuario dentro de un email privado de GitLab: `123-usuario@users.noreply.<host>` o
/// `usuario@users.noreply.<host>`.
pub fn usuario_de_noreply(email: &str) -> Option<String> {
    let (local, dominio) = email.split_once('@')?;
    if !dominio.starts_with("users.noreply.") {
        return None;
    }
    let usuario = match local.split_once('-') {
        Some((id, resto)) if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) => resto,
        _ => local,
    };
    (!usuario.is_empty()).then(|| usuario.to_string())
}

fn lista_usuarios(json: &str) -> Vec<UsuarioCrudo> {
    serde_json::from_str::<Vec<UsuarioCrudo>>(json).unwrap_or_default()
}

fn a_perfil(email: &str, u: UsuarioCrudo) -> Option<PerfilGitlab> {
    Some(PerfilGitlab {
        email: email.to_string(),
        username: u.username.filter(|s| !s.is_empty())?,
        avatar_url: u.avatar_url.unwrap_or_default(),
    })
}

/// Elige al usuario de una búsqueda: el único resultado, o el único cuyo nombre coincide
/// con `nombre`. Si hay duda devuelve `None` (mejor sin foto que con la de otra persona).
fn elegir_usuario(json: &str, email: &str, nombre: Option<&str>) -> Option<PerfilGitlab> {
    let mut usuarios = lista_usuarios(json);
    if usuarios.len() == 1 && nombre.is_none() {
        return a_perfil(email, usuarios.remove(0));
    }
    let nombre = nombre?.trim().to_lowercase();
    if nombre.is_empty() {
        return None;
    }
    let mut iguales: Vec<UsuarioCrudo> = usuarios
        .into_iter()
        .filter(|u| u.name.as_deref().map(|n| n.trim().to_lowercase()) == Some(nombre.clone()))
        .collect();
    (iguales.len() == 1).then(|| iguales.remove(0)).and_then(|u| a_perfil(email, u))
}

/// Codifica un texto para ir dentro de una URL (solo deja pasar letras, números y `-_.~`).
fn codificar(texto: &str) -> String {
    let mut s = String::new();
    for b in texto.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

fn api(carpeta: &Path, endpoint: &str) -> Option<String> {
    match glab(&["api", endpoint], Some(carpeta)) {
        Ok((true, out, _)) => Some(out),
        _ => None,
    }
}

/// Busca el perfil de GitLab de un autor. Orden: email privado de GitLab → búsqueda por
/// email → búsqueda por nombre exacto. Solo lee; usa la sesión de `glab` de la carpeta.
pub fn perfil_de_autor(carpeta: &Path, email: &str, nombre: &str) -> Option<PerfilGitlab> {
    if let Some(usuario) = usuario_de_noreply(email) {
        let json = api(carpeta, &format!("users?username={}", codificar(&usuario)))?;
        return elegir_usuario(&json, email, None);
    }
    if email.contains('@')
        && let Some(json) = api(carpeta, &format!("users?search={}", codificar(email)))
        && let Some(p) = elegir_usuario(&json, email, None)
    {
        return Some(p);
    }
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return None;
    }
    let json = api(carpeta, &format!("users?search={}", codificar(nombre)))?;
    elegir_usuario(&json, email, Some(nombre))
}

/// Texto en minúsculas, sin tildes y reducido a palabras (para comparar nombres).
fn palabras(texto: &str) -> Vec<String> {
    let limpio: String = texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    limpio.split_whitespace().map(str::to_string).collect()
}

/// Miembros del proyecto del repo (con `glab`, que deduce el proyecto del remoto).
fn miembros_del_proyecto(carpeta: &Path) -> Vec<UsuarioCrudo> {
    let Some(json) = (match glab(&["api", "projects/:fullpath/members/all?per_page=100", "--paginate"], Some(carpeta)) {
        Ok((true, out, _)) => Some(out),
        _ => None,
    }) else {
        return Vec::new();
    };
    serde_json::Deserializer::from_str(&json)
        .into_iter::<Vec<UsuarioCrudo>>()
        .filter_map(Result::ok)
        .flatten()
        .collect()
}

/// Busca al autor entre los miembros: usuario igual a la parte local del email, nombre
/// igual, o nombre contenido en el del miembro (o al revés). Solo si el resultado es único.
fn buscar_en_miembros(miembros: &[UsuarioCrudo], email: &str, nombre: &str) -> Option<PerfilGitlab> {
    let local = email.split('@').next().map(palabras).unwrap_or_default().concat();
    let propio = palabras(nombre);
    let unico = |filtro: &dyn Fn(&UsuarioCrudo) -> bool| -> Option<&UsuarioCrudo> {
        let mut it = miembros.iter().filter(|u| filtro(u));
        let primero = it.next()?;
        it.next().is_none().then_some(primero)
    };
    let por_usuario = |u: &UsuarioCrudo| {
        let usuario = u.username.as_deref().map(|x| palabras(x).concat()).unwrap_or_default();
        !local.is_empty() && usuario == local
    };
    let por_nombre = |u: &UsuarioCrudo| {
        let otro = u.name.as_deref().map(palabras).unwrap_or_default();
        !propio.is_empty() && otro == propio
    };
    let por_partes = |u: &UsuarioCrudo| {
        let otro = u.name.as_deref().map(palabras).unwrap_or_default();
        propio.len() >= 2
            && otro.len() >= 2
            && (propio.iter().all(|p| otro.contains(p)) || otro.iter().all(|p| propio.contains(p)))
    };
    let elegido = unico(&por_usuario).or_else(|| unico(&por_nombre)).or_else(|| unico(&por_partes))?;
    Some(PerfilGitlab {
        email: email.to_string(),
        username: elegido.username.clone().filter(|s| !s.is_empty())?,
        avatar_url: elegido.avatar_url.clone().unwrap_or_default(),
    })
}

/// Perfiles de varios autores (`(email, nombre)`). Primero mira los miembros del proyecto
/// (una sola consulta); a los que no encuentra los busca uno por uno, hasta 4 a la vez.
/// Los que no se encuentran simplemente no aparecen en el resultado.
pub fn perfiles_de_autores(carpeta: &Path, autores: &[(String, String)]) -> Vec<PerfilGitlab> {
    let miembros = miembros_del_proyecto(carpeta);
    let mut hallados = Vec::new();
    let mut faltan = Vec::new();
    for (email, nombre) in autores {
        match buscar_en_miembros(&miembros, email, nombre) {
            Some(p) => hallados.push(p),
            None => faltan.push((email.clone(), nombre.clone())),
        }
    }
    let extra = std::sync::Mutex::new(Vec::new());
    let siguiente = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4.min(faltan.len()) {
            s.spawn(|| {
                loop {
                    let i = siguiente.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Some((email, nombre)) = faltan.get(i) else { break };
                    if let Some(p) = perfil_de_autor(carpeta, email, nombre) {
                        extra.lock().unwrap_or_else(|e| e.into_inner()).push(p);
                    }
                }
            });
        }
    });
    hallados.extend(extra.into_inner().unwrap_or_else(|e| e.into_inner()));
    hallados
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_aviso_de_glab_no_tapa_el_error_real() {
        let err = "DEPRECATION WARNING: The environment variable X has been deprecated.\n\nglab: HTTP 503\n";
        assert_eq!(primera_linea(err), "glab: HTTP 503");
    }

    #[test]
    fn el_encabezado_de_error_de_glab_se_salta() {
        let err = "          \n   ERROR  \n          \n  GET https://gitlab.example.com/api/v4/projects: 503.\n";
        assert_eq!(primera_linea(err), "GET https://gitlab.example.com/api/v4/projects: 503.");
    }

    #[test]
    fn glab_se_lanza_con_la_variable_vigente() {
        let c = comando_glab(&["auth", "status"]);
        let envs: Vec<_> = c.get_envs().collect();
        assert!(envs.contains(&("GLAB_NO_PROMPT".as_ref(), Some("true".as_ref()))));
        // La antigua se quita aunque venga heredada del sistema.
        assert!(envs.contains(&("NO_PROMPT".as_ref(), None)));
    }

    #[test]
    fn usuario_dentro_del_email_privado() {
        assert_eq!(usuario_de_noreply("123-ana.q@users.noreply.gitlab.com").as_deref(), Some("ana.q"));
        assert_eq!(usuario_de_noreply("ana@users.noreply.midominio.pe").as_deref(), Some("ana"));
        assert_eq!(usuario_de_noreply("ana@gmail.com"), None);
        assert_eq!(usuario_de_noreply("sin-arroba"), None);
    }

    #[test]
    fn elige_solo_si_no_hay_duda() {
        let uno = r#"[{"username":"ana","name":"Ana Q","avatar_url":"https://x/a.png"}]"#;
        let p = elegir_usuario(uno, "a@x.pe", None).unwrap();
        assert_eq!((p.username.as_str(), p.avatar_url.as_str()), ("ana", "https://x/a.png"));

        let dos = r#"[{"username":"ana1","name":"Ana Q"},{"username":"ana2","name":"Ana Quispe"}]"#;
        assert!(elegir_usuario(dos, "a@x.pe", None).is_none());
        assert_eq!(elegir_usuario(dos, "a@x.pe", Some("ana quispe")).unwrap().username, "ana2");
        assert!(elegir_usuario(dos, "a@x.pe", Some("Otra")).is_none());
        assert!(elegir_usuario("basura", "a@x.pe", None).is_none());
    }

    fn miembros() -> Vec<UsuarioCrudo> {
        lista_usuarios(
            r#"[{"username":"lperez","name":"Lucia Perez Rojas","avatar_url":"https://x/j.png"},
                {"username":"mquispe","name":"María Quispe","avatar_url":"https://x/m.png"},
                {"username":"lramos","name":"Luis Ramos","avatar_url":"https://x/l1.png"},
                {"username":"lramos2","name":"Luis Ramos","avatar_url":"https://x/l2.png"}]"#,
        )
    }

    #[test]
    fn miembros_por_usuario_nombre_y_partes() {
        let m = miembros();
        // usuario = parte local del email
        assert_eq!(buscar_en_miembros(&m, "lperez@empresa.pe", "x").unwrap().username, "lperez");
        // nombre igual, con tildes
        assert_eq!(buscar_en_miembros(&m, "m@gmail.com", "Maria Quispe").unwrap().username, "mquispe");
        // nombre incompleto en git
        assert_eq!(buscar_en_miembros(&m, "j@gmail.com", "Lucia Perez").unwrap().username, "lperez");
        // dos miembros con el mismo nombre: duda, no se elige
        assert!(buscar_en_miembros(&m, "l@gmail.com", "Luis Ramos").is_none());
        // desconocido
        assert!(buscar_en_miembros(&m, "z@gmail.com", "Zoe").is_none());
    }

    #[test]
    fn codifica_para_url() {
        assert_eq!(codificar("a b@x.pe"), "a%20b%40x.pe");
        assert_eq!(codificar("Ñ"), "%C3%91");
    }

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
