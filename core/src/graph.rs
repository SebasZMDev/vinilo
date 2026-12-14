//! Layout de carriles del grafo: función pura que asigna un carril a cada
//! surco y las conexiones hacia sus padres.

use crate::repo::Surco;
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

/// Carril libre más a la izquierda (o uno nuevo al final).
fn carril_libre(carriles: &mut Vec<Option<&str>>) -> usize {
    match carriles.iter().position(Option::is_none) {
        Some(i) => i,
        None => {
            carriles.push(None);
            carriles.len() - 1
        }
    }
}

/// Reparte carriles. `surcos` va del más nuevo al más viejo. Determinista.
pub fn disponer(surcos: &[Surco]) -> Vec<Fila> {
    let fuera = surcos.len();
    let indice: HashMap<&str, usize> =
        surcos.iter().enumerate().map(|(i, s)| (s.id.as_str(), i)).collect();
    // carriles[c] = id del surco que ese carril está esperando.
    let mut carriles: Vec<Option<&str>> = Vec::new();
    let mut filas = Vec::with_capacity(surcos.len());

    for (i, s) in surcos.iter().enumerate() {
        let id = s.id.as_str();
        let carril = match carriles.iter().position(|c| *c == Some(id)) {
            Some(c) => c,
            None => carril_libre(&mut carriles),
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
            let hacia = match carriles.iter().position(|c| *c == Some(p)) {
                Some(c) => c, // el padre ya tiene carril: nos unimos a él
                None => {
                    // El primer padre hereda el carril propio; los demás abren uno libre.
                    let c = if n == 0 { carril } else { carril_libre(&mut carriles) };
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
    filas
}
