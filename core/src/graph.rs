//! Layout de carriles del grafo: función pura que asigna un carril a cada
//! surco y las conexiones hacia sus padres.

use crate::repo::{Pista, Surco};
use serde::Serialize;
use std::collections::HashMap;

/// Una fila del grafo: el surco `surco_idx` de la lista de entrada vive en `carril`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Fila {
    pub surco_idx: usize,
    pub carril: u16,
    pub conexiones: Vec<Conexion>,
    /// Otros carriles (distintos de `carril`) con una línea vertical que cruza
    /// esta fila. Ordenado y sin duplicados.
    pub carriles_activos: Vec<u16>,
}

/// Línea desde el surco de esta fila (en `desde_carril`) hacia un padre.
///
/// `hacia_fila` es el índice de la fila del padre. Si el padre NO está en la
/// lista (la tanda se cortó, p. ej. a 500), vale `surcos.len()`: significa
/// "fuera de tanda" y el carril sigue reservado hasta el final de la lista.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Conexion {
    pub desde_carril: u16,
    pub hacia_carril: u16,
    pub hacia_fila: usize,
}

/// Carril libre más a la izquierda (o uno nuevo al final), sin contar los
/// primeros `reservados`, que son de las ramas principales.
fn carril_libre(carriles: &mut Vec<Option<&str>>, reservados: usize) -> usize {
    match carriles.iter().skip(reservados).position(Option::is_none) {
        Some(i) => i + reservados,
        None => {
            carriles.push(None);
            carriles.len() - 1
        }
    }
}

/// Puntas de las ramas principales con su rol, en orden de columna: main (o
/// master), la release más reciente, develop e integration. Entre la local y las remotas de cada una
/// gana la más nueva de `surcos`. Las que no están en la lista se omiten.
pub fn puntas_principales<'a>(pistas: &'a [Pista], surcos: &[Surco]) -> Vec<(&'static str, &'a str)> {
    let corto = |p: &'a Pista| match p.nombre.split_once('/') {
        Some((_, rama)) if p.remota => rama,
        _ => p.nombre.as_str(),
    };
    let grupos: [(&str, &dyn Fn(&str) -> bool); 4] = [
        ("main", &|n| n == "main" || n == "master"),
        ("release", &|n| n == "release" || n.starts_with("release/") || n.starts_with("release-")),
        ("develop", &|n| n == "develop"),
        ("integration", &|n| n == "integration"),
    ];
    grupos
        .iter()
        .filter_map(|(rol, es)| {
            pistas
                .iter()
                .filter(|p| es(corto(p)))
                .filter_map(|p| Some((surcos.iter().position(|s| s.id == p.punta)?, p.punta.as_str())))
                .min_by_key(|(i, _)| *i)
                .map(|(_, punta)| (*rol, punta))
        })
        .collect()
}

/// Reparte carriles. `surcos` va del más nuevo al más viejo. Determinista.
pub fn disponer(surcos: &[Surco]) -> Vec<Fila> {
    disponer_con_principales(surcos, &[]).0
}

/// Como `disponer`, pero la línea de primeros padres de cada punta de
/// `principales` (rol, punta) tiene columna propia, en el orden dado. Devuelve
/// también el rol que quedó en cada una de esas columnas.
pub fn disponer_con_principales(
    surcos: &[Surco],
    principales: &[(&'static str, &str)],
) -> (Vec<Fila>, Vec<&'static str>) {
    let fuera = surcos.len();
    let indice: HashMap<&str, usize> =
        surcos.iter().enumerate().map(|(i, s)| (s.id.as_str(), i)).collect();

    // fijo[id] = columna reservada de ese surco. Gana la rama de más prioridad.
    let mut fijo: HashMap<&str, usize> = HashMap::new();
    let mut roles = Vec::new();
    for &(rol, punta) in principales {
        let reservados = roles.len();
        let mut actual = indice.get(punta).copied();
        let mut usada = false;
        while let Some(i) = actual {
            let s = &surcos[i];
            if fijo.contains_key(s.id.as_str()) {
                break;
            }
            fijo.insert(s.id.as_str(), reservados);
            usada = true;
            actual = s.padres.first().and_then(|p| indice.get(p.as_str()).copied());
        }
        if usada {
            roles.push(rol);
        }
    }

    let reservados = roles.len();
    // carriles[c] = id del surco que ese carril está esperando.
    let mut carriles: Vec<Option<&str>> = vec![None; reservados];
    let mut filas = Vec::with_capacity(surcos.len());

    for (i, s) in surcos.iter().enumerate() {
        let id = s.id.as_str();
        let carril = match fijo.get(id) {
            Some(&c) => c,
            None => match carriles.iter().position(|c| *c == Some(id)) {
                Some(c) => c,
                None => carril_libre(&mut carriles, reservados),
            },
        };
        // Carriles ajenos que siguen esperando a otro surco: cruzan esta fila.
        let carriles_activos: Vec<u16> = carriles
            .iter()
            .enumerate()
            .filter(|(c, e)| *c != carril && e.is_some() && **e != Some(id))
            .map(|(c, _)| c as u16)
            .collect();
        // Otros carriles que esperaban este surco convergen aquí y se cierran.
        for (c, esperado) in carriles.iter_mut().enumerate() {
            if c != carril && *esperado == Some(id) {
                *esperado = None;
            }
        }
        carriles[carril] = None;

        let mut conexiones = Vec::with_capacity(s.padres.len());
        for (n, padre) in s.padres.iter().enumerate() {
            let p = padre.as_str();
            let hacia_fila = indice.get(p).copied().unwrap_or(fuera);
            // Una rama principal sigue por su columna aunque otra ya espere al padre.
            let sigue_fija = n == 0 && fijo.get(id) == Some(&carril) && fijo.get(p) == Some(&carril);
            let esperando = if sigue_fija { None } else { carriles.iter().position(|c| *c == Some(p)) };
            let hacia = match esperando {
                Some(c) => c, // el padre ya tiene carril: nos unimos a él
                None => {
                    // El primer padre hereda el carril propio; los demás abren uno libre.
                    let c = if n == 0 { carril } else { carril_libre(&mut carriles, reservados) };
                    carriles[c] = Some(p);
                    c
                }
            };
            conexiones.push(Conexion {
                desde_carril: carril as u16,
                hacia_carril: hacia as u16,
                hacia_fila,
            });
        }
        filas.push(Fila { surco_idx: i, carril: carril as u16, conexiones, carriles_activos });
    }
    (filas, roles)
}
