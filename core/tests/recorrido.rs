//! Recorrido de punta a punta: repite, sobre repos reales, las pruebas de docs/pruebas-manuales.md.
mod common;
use common::{git, repo_temporal};
use std::fs;
use vinilo_core::filter::Filtro;
use vinilo_core::mesa::*;
use vinilo_core::pistas::*;
use vinilo_core::repo::abrir;

fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn sin_filtro() -> Filtro {
    Filtro { autor: None, pista: None }
}

/// Repo de práctica del documento: main con 2 surcos y la pista `otra` con 1.
fn practica() -> tempfile::TempDir {
    let d = repo_temporal();
    let p = d.path();
    fs::write(p.join("a.txt"), "uno\n").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "primero"]);
    fs::write(p.join("a.txt"), "uno\ndos\n").unwrap();
    git(p, &["commit", "-qam", "segundo"]);
    git(p, &["switch", "-q", "-c", "otra"]);
    fs::write(p.join("b.txt"), "x\n").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "en otra pista"]);
    git(p, &["switch", "-q", "main"]);
    d
}

#[test]
fn recorrido_abrir_filtrar_y_trabajar() {
    let d = practica();
    let p = d.path();

    // 1-2. Abrir, ver el grafo y filtrar por pista.
    let disco = abrir(p).unwrap();
    assert_eq!(disco.surcos(0, 50).unwrap().len(), 2); // `surcos` es solo desde HEAD
    assert_eq!(disco.surcos_filtrados(&sin_filtro(), 0, 50).unwrap().len(), 3); // el grafo muestra todo el disco
    let nombres: Vec<_> = disco.pistas().unwrap().into_iter().map(|x| x.nombre).collect();
    assert!(nombres.contains(&"main".to_string()) && nombres.contains(&"otra".to_string()));
    let solo_otra = disco
        .surcos_filtrados(&Filtro { autor: None, pista: Some("otra".into()) }, 0, 50)
        .unwrap();
    assert_eq!(solo_otra.len(), 3); // otra incluye a sus ancestros
    assert_eq!(disco.surcos_filtrados(&sin_filtro(), 0, 50).unwrap().len(), 3);

    // 3. Detalle de un surco.
    let id = disco.surcos(0, 1).unwrap()[0].id.clone();
    let det = disco.detalle(&id).unwrap();
    assert!(!det.archivos.is_empty());

    // 4. Mesa: editar a.txt, crear c.txt; preparar, ver diff, quitar y volver a preparar.
    fs::write(p.join("a.txt"), "uno\ndos\ntres\n").unwrap();
    fs::write(p.join("c.txt"), "nuevo\n").unwrap();
    assert_eq!(estado(p).unwrap().len(), 2);
    preparar(p, &v(&["a.txt"])).unwrap();
    assert!(diff_archivo(p, "a.txt", true).unwrap().contains("+tres"));
    quitar_de_preparados(p, &v(&["a.txt"])).unwrap();
    preparar(p, &v(&["a.txt"])).unwrap();

    // 5-6. Mensaje vacío rechaza; con mensaje crea el surco; sin nada preparado rechaza.
    assert!(hacer_surco(p, "   ").is_err());
    hacer_surco(p, "agrega tres").unwrap();
    assert_eq!(abrir(p).unwrap().surcos_filtrados(&sin_filtro(), 0, 50).unwrap().len(), 4);
    let e = hacer_surco(p, "otra vez").unwrap_err().to_string();
    assert!(e.to_lowercase().contains("preparado") || e.to_lowercase().contains("nada"), "{e}");
    assert_eq!(fs::read_to_string(p.join("c.txt")).unwrap(), "nuevo\n"); // c.txt sigue ahí
}

#[test]
fn recorrido_pistas_y_mezclar() {
    let d = practica();
    let p = d.path();

    // 7. Crear `prueba` y pasarse; cambiar con un archivo editado que choca debe rechazar sin perder el cambio.
    crear_pista(p, "prueba", None, true).unwrap();
    assert!(abrir(p).unwrap().pistas().unwrap().iter().any(|x| x.nombre == "prueba" && x.actual));
    fs::write(p.join("a.txt"), "cambio local\n").unwrap();
    git(p, &["commit", "-qam", "base prueba"]); // surco propio en `prueba`
    cambiar_pista(p, "main").unwrap();
    fs::write(p.join("a.txt"), "editado sin guardar\n").unwrap();
    let err = cambiar_pista(p, "prueba");
    assert!(err.is_err(), "debía rechazar el cambio");
    assert_eq!(fs::read_to_string(p.join("a.txt")).unwrap(), "editado sin guardar\n");
    git(p, &["checkout", "--", "a.txt"]);

    // 8. Borrar una pista sin mezclar rechaza; una mezclada se borra.
    assert!(borrar_pista(p, "prueba").is_err());
    assert_eq!(mezclar(p, "otra").unwrap(), ResultadoMezcla::Mezclada); // 9. mezcla sin conflicto
    assert_eq!(mezclar(p, "otra").unwrap(), ResultadoMezcla::YaAlDia);
    borrar_pista(p, "otra").unwrap();
    assert!(!abrir(p).unwrap().pistas().unwrap().iter().any(|x| x.nombre == "otra"));
}

#[test]
fn recorrido_mezcla_con_conflicto_deja_el_repo_limpio() {
    let d = practica();
    let p = d.path();
    // 10. Misma línea editada en dos pistas.
    git(p, &["switch", "-q", "otra"]);
    fs::write(p.join("a.txt"), "versión otra\n").unwrap();
    git(p, &["commit", "-qam", "edita en otra"]);
    git(p, &["switch", "-q", "main"]);
    fs::write(p.join("a.txt"), "versión main\n").unwrap();
    git(p, &["commit", "-qam", "edita en main"]);

    match mezclar(p, "otra").unwrap() {
        ResultadoMezcla::Conflicto { archivos } => assert_eq!(archivos, vec!["a.txt".to_string()]),
        otro => panic!("esperaba conflicto, salió {otro:?}"),
    }
    assert!(!p.join(".git/MERGE_HEAD").exists(), "la mezcla debía abortarse");
    assert!(estado(p).unwrap().is_empty(), "el repo debía quedar limpio");
    assert_eq!(fs::read_to_string(p.join("a.txt")).unwrap().replace("\r\n", "\n"), "versión main\n");
}

#[test]
fn mesa_ve_los_conflictos_y_los_renombrados() {
    let d = practica();
    let p = d.path();
    // Renombrado: se ve como borrado + agregado (decisión de v2, --no-renames).
    git(p, &["mv", "a.txt", "z.txt"]);
    let e = estado(p).unwrap();
    assert!(e.iter().any(|c| c.ruta == "a.txt" && c.estado_preparado == 'D'));
    assert!(e.iter().any(|c| c.ruta == "z.txt" && c.estado_preparado == 'A'));
    git(p, &["reset", "-q", "--hard"]);

    // Conflicto sin abortar (con git directo): la mesa lo lista con 'U'.
    git(p, &["switch", "-q", "otra"]);
    fs::write(p.join("a.txt"), "otra\n").unwrap();
    git(p, &["commit", "-qam", "o"]);
    git(p, &["switch", "-q", "main"]);
    fs::write(p.join("a.txt"), "main\n").unwrap();
    git(p, &["commit", "-qam", "m"]);
    let _ = std::process::Command::new("git").args(["merge", "otra"]).current_dir(p).output();
    let e = estado(p).unwrap();
    let c = e.iter().find(|c| c.ruta == "a.txt").expect("a.txt debía aparecer");
    assert!(c.estado_preparado == 'U' || c.estado_sin_preparar == 'U', "{c:?}");
    git(p, &["merge", "--abort"]);
}
