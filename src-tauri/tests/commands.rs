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

// --- Mezclas con conflictos ---

use vinilo_core::pistas::ResultadoMezcla;
use vinilo_lib::commands::{
    abortar_mezcla_en, cambiar_y_mezclar_en, estado_mezcla_en, iniciar_mezcla_en, resolver_archivo_en, terminar_mezcla_en,
};

fn escribir_y_guardar(d: &std::path::Path, texto: &str, msg: &str) {
    std::fs::write(d.join("a.txt"), texto).unwrap();
    git(d, &["add", "a.txt"]);
    git(d, &["-c", "user.name=T", "-c", "user.email=t@x.com", "commit", "-q", "-m", msg]);
}

/// Repo en `main` con una pista `otra` que choca con `main` en a.txt.
fn repo_con_conflicto() -> (tempfile::TempDir, Estado) {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    escribir_y_guardar(d.path(), "base\n", "base");
    git(d.path(), &["checkout", "-q", "-b", "otra"]);
    escribir_y_guardar(d.path(), "de otra\n", "otra");
    git(d.path(), &["checkout", "-q", "main"]);
    escribir_y_guardar(d.path(), "de main\n", "main");
    let estado = Estado::default();
    abrir_repo_en(&estado, d.path().to_str().unwrap()).unwrap();
    (d, estado)
}

#[test]
fn mezcla_resolver_con_conflicto_queda_en_curso_y_se_termina() {
    let (_d, estado) = repo_con_conflicto();
    let r = iniciar_mezcla_en(&estado, "otra", "resolver").unwrap();
    assert!(matches!(&r, ResultadoMezcla::EnCurso { archivos } if archivos == &vec!["a.txt".to_string()]));
    let est = estado_mezcla_en(&estado).unwrap();
    assert!(est.en_curso);
    assert_eq!(est.sin_resolver, vec!["a.txt"]);

    assert!(terminar_mezcla_en(&estado).unwrap_err().contains("sin resolver"));
    resolver_archivo_en(&estado, "a.txt", "resuelto\n").unwrap();
    let id = terminar_mezcla_en(&estado).unwrap();
    assert!(!id.is_empty());
    assert!(!estado_mezcla_en(&estado).unwrap().en_curso);
}

#[test]
fn abortar_mezcla_deja_limpio() {
    let (d, estado) = repo_con_conflicto();
    iniciar_mezcla_en(&estado, "otra", "resolver").unwrap();
    abortar_mezcla_en(&estado).unwrap();
    assert!(!estado_mezcla_en(&estado).unwrap().en_curso);
    assert_eq!(std::fs::read_to_string(d.path().join("a.txt")).unwrap().replace("\r\n", "\n"), "de main\n");
}

#[test]
fn modo_de_mezcla_invalido_da_error() {
    let (_d, estado) = repo_con_conflicto();
    let e = iniciar_mezcla_en(&estado, "otra", "loca").unwrap_err();
    assert!(e.contains("Modo de mezcla no válido"));
    assert!(!estado_mezcla_en(&estado).unwrap().en_curso);
}

#[test]
fn cambiar_y_mezclar_con_trabajo_sin_guardar_no_inicia_mezcla() {
    let (d, estado) = repo_con_conflicto();
    // Cambio sin guardar en a.txt: cambiar a `otra` chocaría.
    std::fs::write(d.path().join("a.txt"), "sucio\n").unwrap();
    let esperado = vinilo_lib::commands::cambiar_pista_en(&estado, "otra").unwrap_err();
    let e = cambiar_y_mezclar_en(&estado, "otra", "main", "resolver").unwrap_err();
    assert_eq!(e, esperado);
    assert!(!estado_mezcla_en(&estado).unwrap().en_curso);
}
