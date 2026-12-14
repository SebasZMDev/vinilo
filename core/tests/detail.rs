mod common;
use common::*;
use std::fs;
use vinilo_core::repo::{abrir, ViniloError};

fn cabeza(dir: &std::path::Path) -> String {
    let o = std::process::Command::new("git").args(["rev-parse", "HEAD"]).current_dir(dir).output().unwrap();
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}

#[test]
fn detalle_lista_archivos_y_estado() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("a.txt"), "uno\n").unwrap();
    fs::write(p.join("b.txt"), "dos\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "base");
    fs::write(p.join("a.txt"), "uno\ncambio\n").unwrap();
    fs::remove_file(p.join("b.txt")).unwrap();
    fs::write(p.join("c.txt"), "nuevo\n").unwrap();
    git(p, &["add", "-A"]);
    commit(p, "cambios\n\ncuerpo largo");
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    assert!(det.mensaje.starts_with("cambios"));
    assert!(det.mensaje.contains("cuerpo largo"));
    let est = |r: &str| det.archivos.iter().find(|a| a.ruta == r).unwrap().estado;
    assert_eq!(est("a.txt"), 'M');
    assert_eq!(est("b.txt"), 'D');
    assert_eq!(est("c.txt"), 'A');
    let a = det.archivos.iter().find(|a| a.ruta == "a.txt").unwrap();
    assert!(a.diff.contains("+cambio"));
}

#[test]
fn surco_inicial_sin_padre_funciona() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("x.txt"), "hola\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "inicio");
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    assert_eq!(det.archivos.len(), 1);
    assert_eq!(det.archivos[0].estado, 'A');
    assert!(det.archivos[0].diff.contains("+hola"));
}

#[test]
fn id_inexistente_da_error_claro() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    let disco = abrir(d.path()).unwrap();
    let e = disco.detalle("deadbeef").unwrap_err();
    assert!(matches!(e, ViniloError::SurcoNoExiste(_)));
    assert!(e.to_string().contains("surco"));
}

#[test]
fn id_con_forma_de_opcion_se_rechaza() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    let disco = abrir(d.path()).unwrap();
    for malo in ["--output=x", "-p", "", "abc", "zzzz", "HEAD"] {
        assert!(matches!(disco.detalle(malo), Err(ViniloError::SurcoNoExiste(_))), "{malo}");
    }
}

#[test]
fn diff_binario_no_rompe() {
    let d = repo_temporal();
    let p = d.path();
    commit(p, "vacio");
    fs::write(p.join("img.bin"), [0u8, 159, 146, 150, 0, 1, 2, 255]).unwrap();
    git(p, &["add", "."]);
    commit(p, "binario");
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    assert_eq!(det.archivos[0].diff, "Binario");
}

#[test]
fn merge_se_compara_contra_primer_padre() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("base.txt"), "b\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "base");
    git(p, &["checkout", "-q", "-b", "otra"]);
    fs::write(p.join("rama.txt"), "r\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "en rama");
    git(p, &["checkout", "-q", "main"]);
    fs::write(p.join("main.txt"), "m\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "en main");
    git(p, &["merge", "-q", "--no-ff", "-m", "mezcla", "otra"]);
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    let rutas: Vec<_> = det.archivos.iter().map(|a| a.ruta.as_str()).collect();
    assert_eq!(rutas, vec!["rama.txt"]);
}

#[test]
fn nombre_con_espacios_y_acentos() {
    let d = repo_temporal();
    let p = d.path();
    commit(p, "vacio");
    fs::write(p.join("canción nueva ñ.txt"), "la\n").unwrap();
    git(p, &["add", "."]);
    commit(p, "acentos");
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    assert_eq!(det.archivos[0].ruta, "canción nueva ñ.txt");
    assert!(det.archivos[0].diff.contains("+la"));
}

#[test]
fn diff_enorme_se_recorta() {
    let d = repo_temporal();
    let p = d.path();
    commit(p, "vacio");
    fs::write(p.join("grande.txt"), "linea larga de texto\n".repeat(30_000)).unwrap();
    git(p, &["add", "."]);
    commit(p, "grande");
    let det = abrir(p).unwrap().detalle(&cabeza(p)).unwrap();
    let diff = &det.archivos[0].diff;
    assert!(diff.ends_with("… diff recortado"));
    assert!(diff.len() < 210_000);
}
