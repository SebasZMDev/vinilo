mod common;
use common::{commit, git, repo_temporal};
use std::path::Path;
use vinilo_core::pistas::*;
use vinilo_core::repo::abrir;

fn salida(dir: &Path, args: &[&str]) -> String {
    let o = std::process::Command::new("git").args(args).current_dir(dir).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn archivo(dir: &Path, nombre: &str, texto: &str, msg: &str) {
    std::fs::write(dir.join(nombre), texto).unwrap();
    git(dir, &["add", "-A"]);
    commit(dir, msg);
}

fn actual(dir: &Path) -> String {
    salida(dir, &["branch", "--show-current"])
}

fn nombres(dir: &Path) -> Vec<String> {
    abrir(dir).unwrap().pistas().unwrap().into_iter().map(|p| p.nombre).collect()
}

#[test]
fn crear_sin_cambiar_y_cambiando() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    crear_pista(d.path(), "a", None, false).unwrap();
    assert_eq!(actual(d.path()), "main");
    assert!(nombres(d.path()).contains(&"a".to_string()));
    crear_pista(d.path(), "b", Some("a"), true).unwrap();
    assert_eq!(actual(d.path()), "b");
    assert!(crear_pista(d.path(), "a", None, false).is_err());
}

#[test]
fn cambiar_pista_ok_y_bloqueado_por_cambios() {
    let d = repo_temporal();
    archivo(d.path(), "f.txt", "base", "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    archivo(d.path(), "f.txt", "otra", "en otra");
    cambiar_pista(d.path(), "main").unwrap();
    assert_eq!(actual(d.path()), "main");
    std::fs::write(d.path().join("f.txt"), "sucio").unwrap();
    let e = cambiar_pista(d.path(), "otra").unwrap_err().to_string();
    assert!(e.contains("cambios sin guardar"), "{e}");
    assert_eq!(actual(d.path()), "main");
    assert_eq!(std::fs::read_to_string(d.path().join("f.txt")).unwrap(), "sucio");
}

#[test]
fn borrar_mezclada_ok() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    crear_pista(d.path(), "vieja", None, false).unwrap();
    borrar_pista(d.path(), "vieja").unwrap();
    assert!(!nombres(d.path()).contains(&"vieja".to_string()));
}

#[test]
fn borrar_actual_rechazado() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    let e = borrar_pista(d.path(), "main").unwrap_err().to_string();
    assert!(e.contains("pista actual"), "{e}");
}

#[test]
fn borrar_no_mezclada_rechazado() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    crear_pista(d.path(), "nueva", None, true).unwrap();
    commit(d.path(), "solo en nueva");
    cambiar_pista(d.path(), "main").unwrap();
    let e = borrar_pista(d.path(), "nueva").unwrap_err().to_string();
    assert!(e.contains("sin mezclar"), "{e}");
    assert!(nombres(d.path()).contains(&"nueva".to_string()));
}

#[test]
fn nombre_invalido() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    for n in ["", "con espacio", "a..b", "-x", "a~b"] {
        assert!(crear_pista(d.path(), n, None, false).is_err(), "{n:?}");
    }
}

#[test]
fn mezcla_fast_forward() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    crear_pista(d.path(), "f", None, true).unwrap();
    commit(d.path(), "dos");
    cambiar_pista(d.path(), "main").unwrap();
    assert_eq!(mezclar(d.path(), "f").unwrap(), ResultadoMezcla::Mezclada);
    assert_eq!(salida(d.path(), &["rev-parse", "main"]), salida(d.path(), &["rev-parse", "f"]));
}

#[test]
fn mezcla_con_surco_de_mezcla() {
    let d = repo_temporal();
    archivo(d.path(), "a.txt", "a", "uno");
    crear_pista(d.path(), "f", None, true).unwrap();
    archivo(d.path(), "b.txt", "b", "en f");
    cambiar_pista(d.path(), "main").unwrap();
    archivo(d.path(), "c.txt", "c", "en main");
    assert_eq!(mezclar(d.path(), "f").unwrap(), ResultadoMezcla::Mezclada);
    assert_eq!(salida(d.path(), &["rev-list", "--parents", "-n1", "HEAD"]).split(' ').count(), 3);
}

#[test]
fn ya_al_dia() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    crear_pista(d.path(), "f", None, false).unwrap();
    assert_eq!(mezclar(d.path(), "f").unwrap(), ResultadoMezcla::YaAlDia);
}

#[test]
fn conflicto_aborta_y_deja_limpio() {
    let d = repo_temporal();
    archivo(d.path(), "f.txt", "base", "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    archivo(d.path(), "f.txt", "otra", "en otra");
    cambiar_pista(d.path(), "main").unwrap();
    archivo(d.path(), "f.txt", "main", "en main");
    let antes = salida(d.path(), &["rev-parse", "HEAD"]);
    match mezclar(d.path(), "otra").unwrap() {
        ResultadoMezcla::Conflicto { archivos } => assert_eq!(archivos, vec!["f.txt".to_string()]),
        r => panic!("esperaba conflicto, vino {r:?}"),
    }
    assert_eq!(salida(d.path(), &["status", "--porcelain"]), "");
    assert_eq!(salida(d.path(), &["rev-parse", "HEAD"]), antes);
    assert!(!d.path().join(".git/MERGE_HEAD").exists());
}

#[test]
fn pista_inexistente() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    assert!(mezclar(d.path(), "nada").unwrap_err().to_string().contains("no existe"));
    assert!(cambiar_pista(d.path(), "nada").is_err());
    assert!(borrar_pista(d.path(), "nada").is_err());
}

#[test]
fn cambiar_a_una_remota_crea_la_local_que_la_sigue() {
    let origen = repo_temporal();
    commit(origen.path(), "uno");
    git(origen.path(), &["branch", "develop"]);
    let d = repo_temporal();
    git(d.path(), &["remote", "add", "origin", origen.path().to_str().unwrap()]);
    git(d.path(), &["fetch", "origin"]);
    cambiar_pista(d.path(), "origin/develop").unwrap();
    assert_eq!(actual(d.path()), "develop");
    assert_eq!(salida(d.path(), &["rev-parse", "--abbrev-ref", "develop@{upstream}"]), "origin/develop");
}
