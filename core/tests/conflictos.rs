mod common;
use common::{commit, git, repo_temporal};
use std::path::Path;
use vinilo_core::conflictos::*;
use vinilo_core::pistas::*;

fn salida(dir: &Path, args: &[&str]) -> String {
    let o = std::process::Command::new("git").args(args).current_dir(dir).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn archivo(dir: &Path, nombre: &str, texto: &str, msg: &str) {
    std::fs::write(dir.join(nombre), texto).unwrap();
    git(dir, &["add", "-A"]);
    commit(dir, msg);
}

fn limpio() -> tempfile::TempDir {
    let d = repo_temporal();
    archivo(d.path(), "a.txt", "a", "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    archivo(d.path(), "b.txt", "b", "en otra");
    cambiar_pista(d.path(), "main").unwrap();
    archivo(d.path(), "c.txt", "c", "en main");
    d
}

fn con_conflicto() -> tempfile::TempDir {
    let d = repo_temporal();
    archivo(d.path(), "f ñ.txt", "base", "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    archivo(d.path(), "f ñ.txt", "otra", "en otra");
    cambiar_pista(d.path(), "main").unwrap();
    archivo(d.path(), "f ñ.txt", "main", "en main");
    d
}

fn merge_head(d: &Path) -> bool {
    d.join(".git/MERGE_HEAD").exists()
}

#[test]
fn vista_sin_conflicto_y_terminar() {
    let d = limpio();
    let p = d.path();
    let antes = salida(p, &["rev-parse", "HEAD"]);
    assert_eq!(iniciar_mezcla(p, "otra", ModoMezcla::Vista).unwrap(), ResultadoMezcla::EnCurso { archivos: vec![] });
    let e = estado_mezcla(p).unwrap();
    assert!(e.en_curso && e.sin_resolver.is_empty());
    assert_eq!(e.pista.as_deref(), Some("otra"));
    assert!(e.resueltos.contains(&"b.txt".to_string()));
    assert_eq!(salida(p, &["rev-parse", "HEAD"]), antes);
    let id = terminar_mezcla(p).unwrap();
    assert!(!id.is_empty() && !merge_head(p));
    assert_eq!(salida(p, &["rev-list", "--parents", "-n1", "HEAD"]).split(' ').count(), 3);
    assert!(!estado_mezcla(p).unwrap().en_curso);
}

#[test]
fn resolver_con_conflicto_deja_en_curso() {
    let d = con_conflicto();
    let p = d.path();
    match iniciar_mezcla(p, "otra", ModoMezcla::Resolver).unwrap() {
        ResultadoMezcla::EnCurso { archivos } => assert_eq!(archivos, vec!["f ñ.txt".to_string()]),
        r => panic!("{r:?}"),
    }
    let e = estado_mezcla(p).unwrap();
    assert!(e.en_curso);
    assert_eq!(e.sin_resolver, vec!["f ñ.txt".to_string()]);
}

#[test]
fn resolver_sin_conflicto_hace_el_surco() {
    let d = limpio();
    assert_eq!(iniciar_mezcla(d.path(), "otra", ModoMezcla::Resolver).unwrap(), ResultadoMezcla::Mezclada);
    assert!(!merge_head(d.path()));
}

#[test]
fn rapida_con_conflicto_aborta() {
    let d = con_conflicto();
    let p = d.path();
    let antes = salida(p, &["rev-parse", "HEAD"]);
    assert!(matches!(iniciar_mezcla(p, "otra", ModoMezcla::Rapida).unwrap(), ResultadoMezcla::Conflicto { .. }));
    assert_eq!(salida(p, &["status", "--porcelain"]), "");
    assert_eq!(salida(p, &["rev-parse", "HEAD"]), antes);
    assert!(!merge_head(p));
}

#[test]
fn abortar_deja_limpio() {
    let d = con_conflicto();
    let p = d.path();
    iniciar_mezcla(p, "otra", ModoMezcla::Resolver).unwrap();
    abortar_mezcla(p).unwrap();
    assert_eq!(salida(p, &["status", "--porcelain"]), "");
    assert!(!merge_head(p));
}

#[test]
fn terminar_con_sin_resolver_se_rechaza() {
    let d = con_conflicto();
    let p = d.path();
    iniciar_mezcla(p, "otra", ModoMezcla::Resolver).unwrap();
    let e = terminar_mezcla(p).unwrap_err().to_string();
    assert!(e.contains("sin resolver"), "{e}");
    assert!(merge_head(p));
}

#[test]
fn terminar_con_marcadores_se_rechaza() {
    let d = con_conflicto();
    let p = d.path();
    iniciar_mezcla(p, "otra", ModoMezcla::Resolver).unwrap();
    git(p, &["add", "f ñ.txt"]);
    assert!(estado_mezcla(p).unwrap().sin_resolver.is_empty());
    let e = terminar_mezcla(p).unwrap_err().to_string();
    assert!(e.contains("marcadores"), "{e}");
    assert!(merge_head(p));
    std::fs::write(p.join("f ñ.txt"), "resuelto").unwrap();
    git(p, &["add", "f ñ.txt"]);
    terminar_mezcla(p).unwrap();
    assert!(!merge_head(p));
}

#[test]
fn abortar_sin_mezcla_da_error() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    assert!(abortar_mezcla(d.path()).unwrap_err().to_string().contains("No hay"));
    assert!(terminar_mezcla(d.path()).is_err());
}

#[test]
fn nombre_con_guion_se_rechaza() {
    let d = repo_temporal();
    commit(d.path(), "uno");
    for m in [ModoMezcla::Rapida, ModoMezcla::Vista, ModoMezcla::Resolver] {
        assert!(iniciar_mezcla(d.path(), "-x", m).is_err());
    }
}

fn leer(p: &Path, f: &str) -> String {
    std::fs::read_to_string(p.join(f)).unwrap()
}

fn conflicto_con(base: &str, otra: &str, main: &str, nombre: &str) -> tempfile::TempDir {
    let d = repo_temporal();
    git(d.path(), &["config", "core.autocrlf", "false"]);
    archivo(d.path(), nombre, base, "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    archivo(d.path(), nombre, otra, "en otra");
    cambiar_pista(d.path(), "main").unwrap();
    archivo(d.path(), nombre, main, "en main");
    iniciar_mezcla(d.path(), "otra", ModoMezcla::Resolver).unwrap();
    d
}

#[test]
fn lee_un_bloque_con_comun_antes_y_despues() {
    let d = conflicto_con("a\nx\nz\n", "a\nOTRA\nz\n", "a\nMAIN\nz\n", "f.txt");
    let c = leer_conflicto(d.path(), "f.txt").unwrap();
    assert!(!c.binario);
    assert_eq!(c.trozos.len(), 3);
    assert_eq!(c.trozos[0], Trozo::Comun { texto: "a\n".into() });
    assert_eq!(c.trozos[1], Trozo::Conflicto { nuestro: "MAIN\n".into(), suyo: "OTRA\n".into(), base: None });
    assert_eq!(c.trozos[2], Trozo::Comun { texto: "z\n".into() });
}

#[test]
fn lee_varios_bloques() {
    let d = conflicto_con("a\n1\n2\n3\n4\n5\n6\nb\n", "A2\n1\n2\n3\n4\n5\n6\nB2\n", "A1\n1\n2\n3\n4\n5\n6\nB1\n", "f.txt");
    let c = leer_conflicto(d.path(), "f.txt").unwrap();
    let n = c.trozos.iter().filter(|t| matches!(t, Trozo::Conflicto { .. })).count();
    assert_eq!(n, 2);
}

#[test]
fn conserva_crlf() {
    let d = conflicto_con("a\r\nx\r\nz\r\n", "a\r\nOTRA\r\nz\r\n", "a\r\nMAIN\r\nz\r\n", "f.txt");
    let c = leer_conflicto(d.path(), "f.txt").unwrap();
    assert_eq!(c.trozos[0], Trozo::Comun { texto: "a\r\n".into() });
    match &c.trozos[1] {
        Trozo::Conflicto { nuestro, suyo, .. } => assert!(nuestro == "MAIN\r\n" && suyo == "OTRA\r\n", "{nuestro:?} {suyo:?}"),
        t => panic!("{t:?}"),
    }
}

#[test]
fn resolver_archivo_y_terminar() {
    let d = conflicto_con("x", "otra", "main", "f ñ con espacio.txt");
    let p = d.path();
    resolver_archivo(p, "f ñ con espacio.txt", "mezcla\r\nfinal\r\n").unwrap();
    assert_eq!(std::fs::read(p.join("f ñ con espacio.txt")).unwrap(), b"mezcla\r\nfinal\r\n");
    let e = estado_mezcla(p).unwrap();
    assert!(e.sin_resolver.is_empty());
    assert!(e.resueltos.contains(&"f ñ con espacio.txt".to_string()));
    terminar_mezcla(p).unwrap();
    assert!(!merge_head(p));
}

#[test]
fn resolver_archivo_con_marcadores_se_rechaza() {
    let d = conflicto_con("x", "otra", "main", "f.txt");
    for t in ["a\n<<<<<<< HEAD\nb", "a\n=======\nb", ">>>>>>> otra\n"] {
        let e = resolver_archivo(d.path(), "f.txt", t).unwrap_err().to_string();
        assert!(e.contains("marcadores"), "{e}");
    }
    assert_eq!(estado_mezcla(d.path()).unwrap().sin_resolver, vec!["f.txt".to_string()]);
}

#[test]
fn resolver_con_lado_nuestro_y_suyo() {
    let d = conflicto_con("x", "otra", "main", "f.txt");
    resolver_con_lado(d.path(), "f.txt", LadoCompleto::Nuestro).unwrap();
    assert_eq!(leer(d.path(), "f.txt"), "main");
    assert!(estado_mezcla(d.path()).unwrap().sin_resolver.is_empty());
    let d = conflicto_con("x", "otra", "main", "f.txt");
    resolver_con_lado(d.path(), "f.txt", LadoCompleto::Suyo).unwrap();
    assert_eq!(leer(d.path(), "f.txt"), "otra");
    terminar_mezcla(d.path()).unwrap();
}

/// otra modifica y main borra (o al revés).
fn modify_delete(borra_main: bool) -> tempfile::TempDir {
    let d = repo_temporal();
    archivo(d.path(), "f.txt", "base", "uno");
    crear_pista(d.path(), "otra", None, true).unwrap();
    if borra_main {
        archivo(d.path(), "f.txt", "otra", "en otra");
    } else {
        git(d.path(), &["rm", "-q", "f.txt"]);
        commit(d.path(), "borra en otra");
    }
    cambiar_pista(d.path(), "main").unwrap();
    if borra_main {
        git(d.path(), &["rm", "-q", "f.txt"]);
        commit(d.path(), "borra en main");
    } else {
        archivo(d.path(), "f.txt", "main", "en main");
    }
    iniciar_mezcla(d.path(), "otra", ModoMezcla::Resolver).unwrap();
    d
}

#[test]
fn modify_delete_es_binario_y_resuelve_ambos_lados() {
    for borra_main in [true, false] {
        for lado in [LadoCompleto::Nuestro, LadoCompleto::Suyo] {
            let d = modify_delete(borra_main);
            let p = d.path();
            let c = leer_conflicto(p, "f.txt").unwrap();
            assert!(c.binario && c.trozos.is_empty());
            resolver_con_lado(p, "f.txt", lado).unwrap();
            let borra_este_lado = (lado == LadoCompleto::Nuestro) == borra_main;
            assert_eq!(p.join("f.txt").exists(), !borra_este_lado, "borra_main={borra_main} lado={lado:?}");
            assert!(estado_mezcla(p).unwrap().sin_resolver.is_empty());
            terminar_mezcla(p).unwrap();
        }
    }
}

#[test]
fn archivo_con_bytes_nulos_es_binario() {
    let d = repo_temporal();
    for (rama, bytes) in [("base", [0u8, 1, 2]), ("otra", [0u8, 9, 9]), ("main", [0u8, 7, 7])] {
        match rama {
            "otra" => crear_pista(d.path(), "otra", None, true).unwrap(),
            "main" => cambiar_pista(d.path(), "main").unwrap(),
            _ => {}
        }
        std::fs::write(d.path().join("b.bin"), bytes).unwrap();
        git(d.path(), &["add", "-A"]);
        commit(d.path(), rama);
    }
    iniciar_mezcla(d.path(), "otra", ModoMezcla::Resolver).unwrap();
    let c = leer_conflicto(d.path(), "b.bin").unwrap();
    assert!(c.binario && c.trozos.is_empty());
}

#[test]
fn rutas_peligrosas_se_rechazan() {
    let d = conflicto_con("x", "otra", "main", "f.txt");
    for r in ["../f.txt", "a/../../x", "-f.txt", "/etc/passwd", "C:/x", ""] {
        assert!(leer_conflicto(d.path(), r).is_err(), "{r}");
        assert!(resolver_archivo(d.path(), r, "ok").is_err(), "{r}");
        assert!(resolver_con_lado(d.path(), r, LadoCompleto::Suyo).is_err(), "{r}");
    }
}

#[test]
fn archivo_fuera_de_conflicto_se_rechaza() {
    let d = limpio();
    iniciar_mezcla(d.path(), "otra", ModoMezcla::Vista).unwrap();
    let e = leer_conflicto(d.path(), "b.txt").unwrap_err().to_string();
    assert!(e.contains("no está en conflicto"), "{e}");
    assert!(resolver_archivo(d.path(), "b.txt", "x").is_err());
    assert!(resolver_con_lado(d.path(), "b.txt", LadoCompleto::Nuestro).is_err());
}

#[test]
fn nombre_con_tildes_y_espacios() {
    let d = conflicto_con("x\n", "otra\n", "main\n", "ñandú más.txt");
    let c = leer_conflicto(d.path(), "ñandú más.txt").unwrap();
    assert!(!c.binario && c.trozos.len() == 1);
    resolver_con_lado(d.path(), "ñandú más.txt", LadoCompleto::Suyo).unwrap();
    assert_eq!(leer(d.path(), "ñandú más.txt"), "otra\n");
}
