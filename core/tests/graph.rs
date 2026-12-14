use vinilo_core::graph::{Conexion, disponer};
use vinilo_core::repo::Surco;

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
