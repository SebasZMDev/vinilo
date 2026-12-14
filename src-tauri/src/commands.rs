//! Comandos que la UI invoca. La lógica vive en funciones normales
//! (testeables sin Tauri); los `#[tauri::command]` solo las envuelven.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use vinilo_core::detail::DetalleSurco;
use vinilo_core::fetch::{ResultadoFetch, traer_lo_nuevo as fetch_repos};
use vinilo_core::filter::Filtro;
use vinilo_core::graph::{Fila, disponer};
use vinilo_core::repo::{Disco, Pista, Surco, abrir};

/// Cantidad de surcos por tanda.
pub const TANDA: usize = 500;

/// Un único disco abierto a la vez. `gix::Repository` no es `Send`, así que
/// se guarda la ruta ya validada y se reabre el disco en cada comando (barato).
#[derive(Default)]
pub struct Estado(pub Mutex<Option<PathBuf>>);

#[derive(Debug, Serialize)]
pub struct RespuestaSurcos {
    pub surcos: Vec<Surco>,
    pub filas: Vec<Fila>,
}

fn disco_abierto(estado: &Estado) -> Result<Disco, String> {
    let g: MutexGuard<'_, Option<PathBuf>> = estado
        .0
        .lock()
        .map_err(|_| "El estado interno de Vinilo quedó dañado; vuelve a abrir el repositorio".to_string())?;
    let ruta = g.as_ref().ok_or(SIN_DISCO)?;
    abrir(ruta).map_err(|e| e.to_string())
}

const SIN_DISCO: &str = "Todavía no hay un disco abierto";

pub fn abrir_repo_en(estado: &Estado, ruta: &str) -> Result<(), String> {
    abrir(Path::new(ruta)).map_err(|e| e.to_string())?;
    let mut g = estado
        .0
        .lock()
        .map_err(|_| "El estado interno de Vinilo quedó dañado; vuelve a abrir el repositorio".to_string())?;
    *g = Some(PathBuf::from(ruta));
    Ok(())
}

pub fn listar_pistas_en(estado: &Estado) -> Result<Vec<Pista>, String> {
    disco_abierto(estado)?.pistas().map_err(|e| e.to_string())
}

pub fn listar_autores_en(estado: &Estado) -> Result<Vec<String>, String> {
    disco_abierto(estado)?.autores().map_err(|e| e.to_string())
}

pub fn cargar_surcos_en(estado: &Estado, desde: usize, filtro: Filtro) -> Result<RespuestaSurcos, String> {
    let disco = disco_abierto(estado)?;
    let surcos = disco.surcos_filtrados(&filtro, desde, TANDA).map_err(|e| e.to_string())?;
    let filas = disponer(&surcos);
    Ok(RespuestaSurcos { surcos, filas })
}

pub fn detalle_surco_en(estado: &Estado, id: &str) -> Result<DetalleSurco, String> {
    disco_abierto(estado)?.detalle(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn abrir_repo(estado: tauri::State<Estado>, ruta: String) -> Result<(), String> {
    abrir_repo_en(&estado, &ruta)
}

#[tauri::command]
pub fn listar_pistas(estado: tauri::State<Estado>) -> Result<Vec<Pista>, String> {
    listar_pistas_en(&estado)
}

#[tauri::command]
pub fn listar_autores(estado: tauri::State<Estado>) -> Result<Vec<String>, String> {
    listar_autores_en(&estado)
}

#[tauri::command]
pub fn cargar_surcos(estado: tauri::State<Estado>, desde: usize, filtro: Filtro) -> Result<RespuestaSurcos, String> {
    cargar_surcos_en(&estado, desde, filtro)
}

#[tauri::command]
pub fn detalle_surco(estado: tauri::State<Estado>, id: String) -> Result<DetalleSurco, String> {
    detalle_surco_en(&estado, &id)
}

/// Corre en un hilo aparte para no congelar la UI (git fetch puede tardar).
#[tauri::command]
pub async fn traer_lo_nuevo(rutas: Vec<String>) -> Result<Vec<ResultadoFetch>, String> {
    let rutas: Vec<PathBuf> = rutas.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || fetch_repos(&rutas))
        .await
        .map_err(|e| format!("La tarea de traer lo nuevo falló: {e}"))
}
