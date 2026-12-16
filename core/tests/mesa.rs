mod common;
use common::{commit, repo_temporal};
use std::fs;
use vinilo_core::mesa::*;

fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn estado_preparar_y_quitar() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("a.txt"), "uno\n").unwrap();
    preparar(p, &v(&["a.txt"])).unwrap();
    hacer_surco(p, "base").unwrap();
    fs::write(p.join("a.txt"), "dos\n").unwrap();
    fs::write(p.join("nuevo.txt"), "x\n").unwrap();
    let e = estado(p).unwrap();
    assert_eq!(e.len(), 2);
    assert_eq!((e[0].ruta.as_str(), e[0].estado_preparado, e[0].estado_sin_preparar), ("a.txt", ' ', 'M'));
    assert_eq!((e[1].ruta.as_str(), e[1].estado_sin_preparar), ("nuevo.txt", '?'));
    preparar(p, &v(&["a.txt", "nuevo.txt"])).unwrap();
    let e = estado(p).unwrap();
    assert_eq!((e[0].estado_preparado, e[0].estado_sin_preparar), ('M', ' '));
    assert_eq!((e[1].estado_preparado, e[1].estado_sin_preparar), ('A', ' '));
    assert!(diff_archivo(p, "a.txt", true).unwrap().contains("+dos"));
    quitar_de_preparados(p, &v(&["nuevo.txt"])).unwrap();
    assert_eq!(estado(p).unwrap()[1].estado_sin_preparar, '?');
    assert_eq!(fs::read_to_string(p.join("nuevo.txt")).unwrap(), "x\n");
    assert!(diff_archivo(p, "nuevo.txt", false).unwrap().contains("+x"));
    commit(p, "vacio"); // no debe afectar nada más
}

#[test]
fn commit_ok_y_rechazos() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("a.txt"), "uno\n").unwrap();
    assert!(hacer_surco(p, "algo").unwrap_err().to_string().contains("nada preparado"));
    preparar(p, &v(&["a.txt"])).unwrap();
    assert!(hacer_surco(p, "   ").unwrap_err().to_string().contains("mensaje"));
    let id = hacer_surco(p, "primer surco").unwrap();
    assert_eq!(id.len(), 40);
    assert!(estado(p).unwrap().is_empty());
}

#[test]
fn repo_nuevo_sin_surcos_quitar_preparado() {
    let d = repo_temporal();
    let p = d.path();
    assert!(estado(p).unwrap().is_empty());
    fs::write(p.join("a.txt"), "uno\n").unwrap();
    preparar(p, &v(&["a.txt"])).unwrap();
    assert_eq!(estado(p).unwrap()[0].estado_preparado, 'A');
    quitar_de_preparados(p, &v(&["a.txt"])).unwrap();
    assert_eq!(estado(p).unwrap()[0].estado_sin_preparar, '?');
    assert!(p.join("a.txt").exists());
}

#[test]
fn nombres_con_espacios_y_tildes() {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("año nuevo ñandú.txt"), "hola\n").unwrap();
    let e = estado(p).unwrap();
    assert_eq!(e[0].ruta, "año nuevo ñandú.txt");
    preparar(p, &v(&["año nuevo ñandú.txt"])).unwrap();
    assert_eq!(estado(p).unwrap()[0].estado_preparado, 'A');
    hacer_surco(p, "tildes").unwrap();
}
