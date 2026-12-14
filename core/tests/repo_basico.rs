use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};
use tempfile::TempDir;
use vinilo_core::repo::{ViniloError, abrir};

/// Reloj de prueba: cada llamada devuelve una fecha un segundo mayor.
static RELOJ: AtomicI64 = AtomicI64::new(1_767_225_600); // 2026-01-01T00:00:00Z

fn fecha_siguiente() -> String {
    format!("{} +0000", RELOJ.fetch_add(1, Ordering::SeqCst))
}

fn git(dir: &Path, args: &[&str]) {
    let fecha = fecha_siguiente();
    let s = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", &fecha)
        .env("GIT_COMMITTER_DATE", &fecha)
        .status()
        .expect("git no disponible");
    assert!(s.success(), "git {:?} falló", args);
}

fn repo_temporal() -> TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    git(d.path(), &["config", "user.name", "Sebas"]);
    git(d.path(), &["config", "user.email", "sebas@example.com"]);
    git(d.path(), &["config", "commit.gpgsign", "false"]);
    d
}

fn commit(dir: &Path, msg: &str) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", msg]);
}

#[test]
fn lista_surcos_en_orden() {
    let d = repo_temporal();
    for m in ["uno", "dos", "tres"] {
        commit(d.path(), m);
    }
    let disco = abrir(d.path()).unwrap();
    let s = disco.surcos(0, 10).unwrap();
    let r: Vec<_> = s.iter().map(|x| x.resumen.as_str()).collect();
    assert_eq!(r, ["tres", "dos", "uno"]);
    assert!(s[0].fecha > s[1].fecha && s[1].fecha > s[2].fecha, "fechas estrictamente decrecientes");
    assert_eq!(s[0].padres, vec![s[1].id.clone()]);
    assert!(s[2].padres.is_empty());
    assert_eq!(s[0].autor, "Sebas");
    assert_eq!(s[0].email, "sebas@example.com");
    let p = disco.surcos(1, 1).unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].resumen, "dos");
    assert!(disco.surcos(10, 5).unwrap().is_empty());
    let pistas = disco.pistas().unwrap();
    assert_eq!(pistas.len(), 1);
    assert_eq!(pistas[0].nombre, "main");
    assert!(pistas[0].actual && !pistas[0].remota);
    assert_eq!(pistas[0].punta, s[0].id);
}

#[test]
fn repo_vacio_da_lista_vacia() {
    let d = repo_temporal();
    let disco = abrir(d.path()).unwrap();
    assert!(disco.surcos(0, 10).unwrap().is_empty());
    assert!(disco.pistas().unwrap().is_empty());
}

#[test]
fn carpeta_sin_git_da_no_es_repo() {
    let d = tempfile::tempdir().unwrap();
    match abrir(d.path()) {
        Err(ViniloError::NoEsRepo(p)) => assert_eq!(p, d.path()),
        otro => panic!("esperaba NoEsRepo, vino {:?}", otro.map(|_| ())),
    }
    let msg = ViniloError::NoEsRepo(d.path().to_path_buf()).to_string();
    assert!(msg.contains("no es un repositorio Git"));
}

#[test]
fn detached_head_no_falla() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    commit(d.path(), "dos");
    git(d.path(), &["checkout", "-q", "--detach", "HEAD~1"]);
    let disco = abrir(d.path()).unwrap();
    let s = disco.surcos(0, 10).unwrap();
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].resumen, "uno");
    let pistas = disco.pistas().unwrap();
    assert!(pistas.iter().all(|p| !p.actual));
    assert!(pistas.iter().any(|p| p.nombre == "main"));
}

#[test]
fn autor_con_acentos_y_emoji() {
    let d = repo_temporal();
    git(d.path(), &["config", "user.name", "Ñandú 🎵"]);
    commit(d.path(), "canción ñoña 🎶");
    let disco = abrir(d.path()).unwrap();
    let s = disco.surcos(0, 10).unwrap();
    assert_eq!(s[0].autor, "Ñandú 🎵");
    assert_eq!(s[0].resumen, "canción ñoña 🎶");
}
