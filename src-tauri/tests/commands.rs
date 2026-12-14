use std::io::Write;
use std::process::{Command, Stdio};
use vinilo_core::filter::Filtro;
use vinilo_lib::commands::{Estado, TANDA, abrir_repo_en, cargar_surcos_en};

fn git(dir: &std::path::Path, args: &[&str]) {
    let s = Command::new("git").args(args).current_dir(dir).status().expect("git no disponible");
    assert!(s.success(), "git {args:?} falló");
}

/// Repo con `n` commits vacíos creados de golpe con fast-import.
fn repo_con(n: usize) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    let mut flujo = String::new();
    for i in 0..n {
        flujo.push_str(&format!(
            "commit refs/heads/main\nmark :{m}\ncommitter Sebas <s@x.com> {t} +0000\ndata 3\nc{i}\n",
            m = i + 1,
            t = 1_767_225_600 + i as i64,
            i = i % 10
        ));
        if i > 0 {
            flujo.push_str(&format!("from :{}\n", i));
        }
        flujo.push('\n');
    }
    let mut p = Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(d.path())
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(flujo.as_bytes()).unwrap();
    assert!(p.wait().unwrap().success());
    d
}

#[test]
fn cargar_surcos_devuelve_500_y_filas_alineadas() {
    let repo = repo_con(620);
    let estado = Estado::default();
    abrir_repo_en(&estado, repo.path().to_str().unwrap()).unwrap();

    let r = cargar_surcos_en(&estado, 0, Filtro::default()).unwrap();
    assert_eq!(r.surcos.len(), TANDA);
    assert_eq!(r.filas.len(), r.surcos.len());

    let r2 = cargar_surcos_en(&estado, TANDA, Filtro::default()).unwrap();
    assert_eq!(r2.surcos.len(), 120);
    assert_eq!(r2.filas.len(), 120);
}

#[test]
fn sin_disco_abierto_da_error_en_espanol() {
    let e = cargar_surcos_en(&Estado::default(), 0, Filtro::default()).unwrap_err();
    assert!(e.contains("disco"));
}

#[test]
fn carpeta_sin_git_da_error_claro() {
    let d = tempfile::tempdir().unwrap();
    let e = abrir_repo_en(&Estado::default(), d.path().to_str().unwrap()).unwrap_err();
    assert!(e.contains("no es un repositorio Git"));
}

#[test]
fn mutex_envenenado_devuelve_error() {
    let estado = std::sync::Arc::new(Estado::default());
    let e2 = estado.clone();
    let _ = std::thread::spawn(move || {
        let _g = e2.0.lock().unwrap();
        panic!("envenenar");
    })
    .join();
    let e = cargar_surcos_en(&estado, 0, Filtro::default()).unwrap_err();
    assert!(e.contains("dañado"));
}
