use vinilo_core::graph::{Conexion, disponer, disponer_con_principales, puntas_principales};
use vinilo_core::repo::{Pista, Surco};

fn s(id: &str, padres: &[&str]) -> Surco {
    Surco {
        id: id.into(),
        padres: padres.iter().map(|p| p.to_string()).collect(),
        autor: "t".into(),
        email: "t@x".into(),
        fecha: 0,
        resumen: id.into(),
    }
}

fn c(d: u16, h: u16, f: usize) -> Conexion {
    Conexion { desde_carril: d, hacia_carril: h, hacia_fila: f }
}

#[test]
fn linea_recta_un_carril() {
    let f = disponer(&[s("c", &["b"]), s("b", &["a"]), s("a", &[])]);
    assert!(f.iter().all(|x| x.carril == 0));
    assert_eq!(f[0].conexiones, vec![c(0, 0, 1)]);
    assert_eq!(f[1].conexiones, vec![c(0, 0, 2)]);
    assert!(f[2].conexiones.is_empty());
    assert_eq!(f[1].surco_idx, 1);
}

#[test]
fn rama_abre_segundo_carril() {
    let f = disponer(&[s("x", &["a"]), s("y", &["a"]), s("a", &[])]);
    assert_eq!((f[0].carril, f[1].carril, f[2].carril), (0, 1, 0));
    assert_eq!(f[1].conexiones, vec![c(1, 0, 2)]);
}

#[test]
fn merge_dibuja_dos_conexiones() {
    let f = disponer(&[s("m", &["a", "b"]), s("a", &["r"]), s("b", &["r"]), s("r", &[])]);
    assert_eq!(f[0].conexiones, vec![c(0, 0, 1), c(0, 1, 2)]);
    assert_eq!((f[1].carril, f[2].carril, f[3].carril), (0, 1, 0));
    assert_eq!(f[2].conexiones, vec![c(1, 0, 3)]);
}

#[test]
fn carril_se_reutiliza_tras_cerrar() {
    let f = disponer(&[
        s("m", &["a", "b"]),
        s("b", &["a"]),
        s("a", &["c"]),
        s("c", &["d", "e"]),
        s("d", &["f"]),
        s("e", &["f"]),
        s("f", &[]),
    ]);
    assert_eq!(f[0].conexiones, vec![c(0, 0, 2), c(0, 1, 1)]);
    assert_eq!(f[1].conexiones, vec![c(1, 0, 2)]);
    // El carril 1 se cerró en la fila 1 y el segundo merge lo reutiliza.
    assert_eq!(f[3].conexiones, vec![c(0, 0, 4), c(0, 1, 5)]);
    assert_eq!(f.iter().map(|x| x.carril).max(), Some(1));
}

#[test]
fn lista_vacia_da_vacia() {
    assert!(disponer(&[]).is_empty());
}

#[test]
fn padres_fuera_de_tanda_no_hacen_panic() {
    // Tanda cortada: "fuera1" y "fuera2" no están en la lista => hacia_fila == len.
    let lista = [s("m", &["a", "fuera1"]), s("a", &["fuera2"])];
    let f = disponer(&lista);
    assert_eq!(f[0].conexiones, vec![c(0, 0, 1), c(0, 1, 2)]);
    assert_eq!(f[1].conexiones, vec![c(0, 0, 2)]);
    // Un solo surco cuyo padre no vino.
    let f = disponer(&[s("z", &["no-esta"])]);
    assert_eq!(f[0].conexiones, vec![c(0, 0, 1)]);
}

#[test]
fn es_determinista() {
    let l = [s("m", &["a", "b"]), s("a", &["r"]), s("b", &["r"]), s("r", &[])];
    assert_eq!(disponer(&l), disponer(&l));
}

#[test]
fn rama_paralela_cruza_filas_intermedias() {
    let f = disponer(&[s("m", &["a", "b"]), s("a", &["r"]), s("b", &["r"]), s("r", &[])]);
    assert!(f[0].carriles_activos.is_empty());
    assert_eq!(f[1].carriles_activos, vec![1]); // el carril 1 espera a "b"
    assert_eq!(f[2].carriles_activos, vec![0]); // el carril 0 espera a "r"
}

#[test]
fn carril_cerrado_deja_de_aparecer() {
    let f = disponer(&[s("m", &["a", "b"]), s("a", &["r"]), s("b", &["r"]), s("r", &[])]);
    // En "r" el otro carril converge y se cierra: no cruza de largo.
    assert!(f[3].carriles_activos.is_empty());
}

#[test]
fn padre_fuera_de_tanda_mantiene_carril_vivo() {
    let f = disponer(&[s("m", &["a", "fuera"]), s("a", &["b"]), s("b", &[])]);
    assert_eq!(f[1].carriles_activos, vec![1]);
    assert_eq!(f[2].carriles_activos, vec![1]);
}

// --- Columnas fijas para las ramas principales ---

fn carriles(f: &[vinilo_core::graph::Fila]) -> Vec<u16> {
    f.iter().map(|x| x.carril).collect()
}

#[test]
fn principal_va_primera_aunque_haya_algo_mas_nuevo() {
    // "f" (rama de trabajo) es más nuevo que "m" (punta de main).
    let l = [s("f", &["a"]), s("m", &["a"]), s("a", &[])];
    let f = disponer_con_principales(&l, &[("main", "m")]).0;
    assert_eq!(carriles(&f), vec![1, 0, 0]);
    // La línea de "f" baja por su columna y converge recién en "a".
    assert_eq!(f[0].conexiones, vec![c(1, 1, 2)]);
    assert!(f[0].carriles_activos.is_empty());
    assert_eq!(f[1].carriles_activos, vec![1]);
}

#[test]
fn cada_principal_tiene_su_columna_en_orden() {
    let l = [s("d", &["a"]), s("r", &["a"]), s("m", &["a"]), s("a", &[])];
    let f = disponer_con_principales(&l, &[("main", "m"), ("release", "r"), ("develop", "d")]).0;
    assert_eq!(carriles(&f), vec![2, 1, 0, 0]);
}

#[test]
fn principal_conserva_su_columna_si_otra_rama_llego_antes_al_padre() {
    let l = [s("f", &["a"]), s("m", &["b"]), s("b", &["a"]), s("a", &[])];
    let f = disponer_con_principales(&l, &[("main", "m")]).0;
    assert_eq!(carriles(&f), vec![1, 0, 0, 0]);
    let l = [s("m", &["b"]), s("f", &["a"]), s("b", &["a"]), s("a", &[])];
    let f = disponer_con_principales(&l, &[("main", "m")]).0;
    assert_eq!(carriles(&f), vec![0, 1, 0, 0]);
}

#[test]
fn principal_fuera_de_la_tanda_no_reserva_columna() {
    let l = [s("b", &["a"]), s("a", &[])];
    assert_eq!(disponer_con_principales(&l, &[("main", "no-esta")]), (disponer(&l), vec![]));
}

#[test]
fn informa_que_rol_quedo_en_cada_columna() {
    // develop apunta al mismo surco que main: no gasta columna propia.
    let l = [s("i", &["a"]), s("a", &[])];
    let (_, roles) = disponer_con_principales(&l, &[("main", "a"), ("develop", "a"), ("integration", "i")]);
    assert_eq!(roles, vec!["main", "integration"]);
}

#[test]
fn puntas_principales_ordena_main_release_develop() {
    let p = |n: &str, punta: &str, remota: bool| Pista {
        nombre: n.into(),
        punta: punta.into(),
        remota,
        actual: false,
    };
    let l = [s("d2", &["d"]), s("d", &[]), s("r", &[]), s("m", &[]), s("x", &[])];
    let pistas = [
        p("feat/x", "x", false),
        p("integration", "x", false),
        p("develop", "d", false),
        p("origin/develop", "d2", true), // más nueva que la local
        p("release/1.2", "r", false),
        p("master", "m", false),
    ];
    assert_eq!(puntas_principales(&pistas, &l), vec![("main", "m"), ("release", "r"), ("develop", "d2"), ("integration", "x")]);
}
