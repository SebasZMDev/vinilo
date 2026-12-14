use std::io::Write;
use std::process::{Command, Stdio};
use vinilo_core::filter::Filtro;
use vinilo_lib::commands::{Estado, TANDA, abrir_repo_en, buscar_repos_en, cargar_surcos_en};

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

    // Con desde > 0 el backend devuelve lo ACUMULADO (0..desde+TANDA) con un
    // único layout, para que el grafo concatenado sea coherente.
    let r2 = cargar_surcos_en(&estado, TANDA, Filtro::default()).unwrap();
    assert_eq!(r2.surcos.len(), 620);
    assert_eq!(r2.filas.len(), 620);
}

#[test]
fn tanda_acumulada_es_coherente_con_la_primera() {
    let repo = repo_con(620);
    let estado = Estado::default();
    abrir_repo_en(&estado, repo.path().to_str().unwrap()).unwrap();
    let a = cargar_surcos_en(&estado, 0, Filtro::default()).unwrap();
    let b = cargar_surcos_en(&estado, TANDA, Filtro::default()).unwrap();
    // Mismos surcos al principio.
    let ids_a: Vec<_> = a.surcos.iter().map(|s| &s.id).collect();
    let ids_b: Vec<_> = b.surcos.iter().take(TANDA).map(|s| &s.id).collect();
    assert_eq!(ids_a, ids_b);
    // En la tanda 0 el padre del último queda "fuera" (= len); acumulado apunta a la fila real.
    assert_eq!(a.filas[TANDA - 1].conexiones[0].hacia_fila, TANDA);
    assert_eq!(b.filas[TANDA - 1].conexiones[0].hacia_fila, TANDA);
    assert!(b.filas[TANDA - 1].conexiones[0].hacia_fila < b.surcos.len());
    // El último de todos sí queda fuera.
    assert_eq!(b.filas[619].conexiones.len(), 0, "el commit raíz no tiene padres");
    // Índices de fila globales y contiguos.
    for (i, f) in b.filas.iter().enumerate() {
        assert_eq!(f.surco_idx, i);
    }
}

#[test]
fn buscar_repos_halla_hasta_dos_niveles_y_no_baja_mas() {
    let raiz = tempfile::tempdir().unwrap();
    let r = raiz.path();
    for sub in ["a", "grupo/b", "grupo/c", "x/y/z"] {
        let d = r.join(sub);
        std::fs::create_dir_all(&d).unwrap();
        git(&d, &["init", "-q"]);
    }
    std::fs::create_dir_all(r.join("vacia")).unwrap();
    let hallados = buscar_repos_en(r.to_str().unwrap()).unwrap();
    let nombres: Vec<String> = hallados
        .iter()
        .map(|p| std::path::Path::new(p).strip_prefix(r).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(nombres, vec!["a", "grupo/b", "grupo/c"]); // x/y/z está a 3 niveles
}

#[test]
fn buscar_repos_en_un_repo_devuelve_ese_repo() {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    let h = buscar_repos_en(d.path().to_str().unwrap()).unwrap();
    assert_eq!(h.len(), 1);
}

#[test]
fn buscar_repos_ruta_inexistente_da_error_en_espanol() {
    let e = buscar_repos_en("Z:/no/existe/jamas").unwrap_err();
    assert!(e.contains("carpeta"));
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
