mod common;
use common::{commit, git, repo_temporal};
use std::path::PathBuf;
use vinilo_core::fetch::traer_lo_nuevo;

fn git_en(dir: &std::path::Path, args: &[&str]) {
    git(dir, args);
}

/// Remoto bare + clon con un commit inicial subido.
fn remoto_y_clon() -> (tempfile::TempDir, tempfile::TempDir) {
    let remoto = tempfile::tempdir().unwrap();
    git_en(remoto.path(), &["init", "-q", "--bare", "-b", "main"]);
    let clon = repo_temporal();
    commit(clon.path(), "inicial");
    let url = remoto.path().to_str().unwrap().to_string();
    git_en(clon.path(), &["remote", "add", "origin", &url]);
    git_en(clon.path(), &["push", "-q", "origin", "main"]);
    (remoto, clon)
}

#[test]
fn fetch_trae_commit_nuevo() {
    let (remoto, clon_a) = remoto_y_clon();
    let clon_b = tempfile::tempdir().unwrap();
    let url = remoto.path().to_str().unwrap().to_string();
    git_en(clon_b.path(), &["clone", "-q", &url, "."]);
    git_en(clon_b.path(), &["config", "user.name", "Otra"]);
    git_en(clon_b.path(), &["config", "user.email", "otra@example.com"]);
    git_en(clon_b.path(), &["config", "commit.gpgsign", "false"]);
    commit(clon_b.path(), "nuevo desde B");
    git_en(clon_b.path(), &["push", "-q", "origin", "main"]);

    let r = traer_lo_nuevo(&[clon_a.path().to_path_buf()]);
    assert_eq!(r.len(), 1);
    assert!(r[0].ok, "{}", r[0].mensaje);
    let out = std::process::Command::new("git")
        .args(["log", "-1", "--format=%s", "origin/main"])
        .current_dir(clon_a.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "nuevo desde B");
}

#[test]
fn repo_sin_remoto_falla_con_mensaje_y_otros_siguen() {
    let (_remoto, bueno) = remoto_y_clon();
    let sin = repo_temporal();
    commit(sin.path(), "solo local");
    let r = traer_lo_nuevo(&[sin.path().to_path_buf(), bueno.path().to_path_buf()]);
    assert!(!r[0].ok);
    assert!(r[0].mensaje.contains("no tiene remoto"), "{}", r[0].mensaje);
    assert!(r[1].ok, "{}", r[1].mensaje);
}

#[test]
fn ruta_inexistente_no_hace_panic() {
    let r = traer_lo_nuevo(&[PathBuf::from("Z:/no/existe/para-nada")]);
    assert_eq!(r.len(), 1);
    assert!(!r[0].ok);
    assert!(r[0].mensaje.contains("no existe"), "{}", r[0].mensaje);
}

#[test]
fn carpeta_que_no_es_repo() {
    let d = tempfile::tempdir().unwrap();
    let r = traer_lo_nuevo(&[d.path().to_path_buf()]);
    assert!(!r[0].ok);
    assert!(r[0].mensaje.contains("no es un repositorio"), "{}", r[0].mensaje);
}

#[test]
fn orden_de_resultados_coincide_con_la_entrada() {
    let repos: Vec<_> = (0..6)
        .map(|i| {
            let r = repo_temporal();
            commit(r.path(), &format!("c{i}"));
            r
        })
        .collect();
    // Intercalamos rutas buenas (sin remoto => falla) y malas para distinguirlas por mensaje.
    let mut rutas: Vec<PathBuf> = Vec::new();
    for (i, r) in repos.iter().enumerate() {
        if i % 2 == 0 {
            rutas.push(r.path().to_path_buf());
        } else {
            rutas.push(PathBuf::from(format!("Z:/no/existe/{i}")));
        }
    }
    let res = traer_lo_nuevo(&rutas);
    assert_eq!(res.len(), 6);
    for (i, x) in res.iter().enumerate() {
        assert_eq!(x.ruta, rutas[i]);
        let esperado = if i % 2 == 0 { "no tiene remoto" } else { "no existe" };
        assert!(x.mensaje.contains(esperado), "{i}: {}", x.mensaje);
    }
}
