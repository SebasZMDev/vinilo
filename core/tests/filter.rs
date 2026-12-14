mod common;
use common::{commit, git, repo_temporal};
use vinilo_core::filter::Filtro;
use vinilo_core::repo::{ViniloError, abrir};

fn como(dir: &std::path::Path, nombre: &str) {
    git(dir, &["config", "user.name", nombre]);
}

/// Git no deja crear commits con nombre vacío por la vía normal: se escribe el objeto a mano.
fn commit_sin_nombre(dir: &std::path::Path, msg: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let arbol = Command::new("git").args(["hash-object", "-t", "tree", "-w", "--stdin"]).current_dir(dir)
        .stdin(Stdio::null()).output().unwrap();
    let arbol = String::from_utf8(arbol.stdout).unwrap().trim().to_string();
    let crudo = format!("tree {arbol}\nauthor  <anon@example.com> 1767300000 +0000\ncommitter  <anon@example.com> 1767300000 +0000\n\n{msg}\n");
    let mut h = Command::new("git").args(["hash-object", "-t", "commit", "-w", "--stdin", "--literally"])
        .current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    h.stdin.take().unwrap().write_all(crudo.as_bytes()).unwrap();
    let id = String::from_utf8(h.wait_with_output().unwrap().stdout).unwrap().trim().to_string();
    git(dir, &["update-ref", "refs/heads/main", &id]);
}

fn resumenes(v: &[vinilo_core::repo::Surco]) -> Vec<&str> {
    v.iter().map(|s| s.resumen.as_str()).collect()
}

#[test]
fn filtra_por_autor() {
    let d = repo_temporal();
    commit(d.path(), "a1");
    como(d.path(), "Ana");
    commit(d.path(), "b1");
    commit(d.path(), "b2");
    como(d.path(), "Sebas");
    commit(d.path(), "a2");
    let disco = abrir(d.path()).unwrap();
    let f = Filtro { autor: Some("Ana".into()), pista: None };
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 10).unwrap()), ["b2", "b1"]);
    // paginación después de filtrar
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 1, 5).unwrap()), ["b1"]);
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 1).unwrap()), ["b2"]);
    assert_eq!(disco.autores().unwrap(), ["Ana", "Sebas"]);
}

#[test]
fn filtra_por_pista_solo_alcanzables() {
    let d = repo_temporal();
    commit(d.path(), "base");
    git(d.path(), &["checkout", "-q", "-b", "feature"]);
    commit(d.path(), "solo-feature");
    git(d.path(), &["checkout", "-q", "main"]);
    commit(d.path(), "solo-main");
    let disco = abrir(d.path()).unwrap();
    let f = Filtro { autor: None, pista: Some("feature".into()) };
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 10).unwrap()), ["solo-feature", "base"]);
    let f = Filtro { autor: None, pista: Some("main".into()) };
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 10).unwrap()), ["solo-main", "base"]);
}

#[test]
fn pista_inexistente_da_error_claro() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    let disco = abrir(d.path()).unwrap();
    let f = Filtro { autor: None, pista: Some("fantasma".into()) };
    match disco.surcos_filtrados(&f, 0, 10) {
        Err(e @ ViniloError::PistaNoExiste(_)) => {
            assert!(e.to_string().contains("La pista \"fantasma\" no existe"))
        }
        otro => panic!("esperaba PistaNoExiste, vino {:?}", otro.map(|_| ())),
    }
}

#[test]
fn autor_vacio_se_lista_como_desconocido() {
    let d = repo_temporal();
    commit_sin_nombre(d.path(), "anon");
    como(d.path(), "Zoe");
    commit(d.path(), "z");
    let disco = abrir(d.path()).unwrap();
    assert_eq!(disco.autores().unwrap(), ["Desconocido", "Zoe"]);
    let f = Filtro { autor: Some("Desconocido".into()), pista: None };
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 10).unwrap()), ["anon"]);
}

#[test]
fn filtro_vacio_equivale_a_sin_filtro() {
    let d = repo_temporal();
    for m in ["uno", "dos", "tres"] {
        commit(d.path(), m);
    }
    let disco = abrir(d.path()).unwrap();
    let f = Filtro::default();
    assert_eq!(disco.surcos_filtrados(&f, 0, 10).unwrap(), disco.surcos(0, 10).unwrap());
    assert_eq!(disco.surcos_filtrados(&f, 1, 1).unwrap(), disco.surcos(1, 1).unwrap());
}

#[test]
fn autor_con_acentos_y_emoji_filtra() {
    let d = repo_temporal();
    commit(d.path(), "sebas");
    como(d.path(), "Ñandú 🎵");
    commit(d.path(), "canción");
    let disco = abrir(d.path()).unwrap();
    assert_eq!(disco.autores().unwrap(), ["Sebas", "Ñandú 🎵"]);
    let f = Filtro { autor: Some("Ñandú 🎵".into()), pista: None };
    assert_eq!(resumenes(&disco.surcos_filtrados(&f, 0, 10).unwrap()), ["canción"]);
}

#[test]
fn repo_vacio_filtra_y_lista_vacio() {
    let d = repo_temporal();
    let disco = abrir(d.path()).unwrap();
    assert!(disco.autores().unwrap().is_empty());
    assert!(disco.surcos_filtrados(&Filtro::default(), 0, 10).unwrap().is_empty());
}
