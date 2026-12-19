//! Comandos que la UI invoca. La lógica vive en funciones normales
//! (testeables sin Tauri); los `#[tauri::command]` solo las envuelven.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use vinilo_core::conflictos::{self, ArchivoEnConflicto, EstadoMezcla, LadoCompleto, ModoMezcla};
use vinilo_core::detail::DetalleSurco;
use vinilo_core::fetch::{ResultadoFetch, traer_lo_nuevo as fetch_repos};
use vinilo_core::filter::Filtro;
use vinilo_core::gitlab::{self, ProyectoRemoto};
use vinilo_core::graph::{Fila, disponer_con_principales, puntas_principales};
use vinilo_core::mesa::{self, CambioArchivo};
use vinilo_core::pistas::{self, ResultadoMezcla};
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
    /// Rol de la rama principal de cada una de las primeras columnas.
    pub principales: Vec<&'static str>,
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
    // El layout (carriles, conexiones) depende de todo lo que hay arriba, así
    // que se calcula sobre lo ACUMULADO 0..desde+TANDA y se devuelve entero.
    // La UI reemplaza su lista con esto en vez de concatenar tandas sueltas.
    let surcos = disco
        .surcos_filtrados(&filtro, 0, desde.saturating_add(TANDA))
        .map_err(|e| e.to_string())?;
    let pistas = disco.pistas().map_err(|e| e.to_string())?;
    let (filas, principales) = disponer_con_principales(&surcos, &puntas_principales(&pistas, &surcos));
    Ok(RespuestaSurcos { surcos, filas, principales })
}

pub fn detalle_surco_en(estado: &Estado, id: &str) -> Result<DetalleSurco, String> {
    disco_abierto(estado)?.detalle(id).map_err(|e| e.to_string())
}

const NIVELES_BUSQUEDA: usize = 2;

/// Carpetas con `.git` dentro de `ruta` (o `ruta` misma), hasta 2 niveles.
/// No sigue enlaces simbólicos ni entra en repos ya encontrados. Solo lee.
pub fn buscar_repos_en(ruta: &str) -> Result<Vec<String>, String> {
    let raiz = Path::new(ruta);
    if !raiz.is_dir() {
        return Err(format!("No pude leer la carpeta «{ruta}»"));
    }
    let mut hallados = Vec::new();
    if raiz.join(".git").exists() {
        hallados.push(raiz.to_string_lossy().into_owned());
    } else {
        buscar_en(raiz, NIVELES_BUSQUEDA, &mut hallados);
    }
    hallados.sort();
    Ok(hallados)
}

fn buscar_en(dir: &Path, niveles: usize, hallados: &mut Vec<String>) {
    let Ok(entradas) = std::fs::read_dir(dir) else { return };
    for e in entradas.flatten() {
        // `file_type` de DirEntry NO sigue symlinks: un enlace no cuenta como carpeta.
        let Ok(t) = e.file_type() else { continue };
        if !t.is_dir() {
            continue;
        }
        let p = e.path();
        if p.join(".git").exists() {
            hallados.push(p.to_string_lossy().into_owned());
        } else if niveles > 1 {
            buscar_en(&p, niveles - 1, hallados);
        }
    }
}

#[tauri::command]
pub fn buscar_repos(ruta: String) -> Result<Vec<String>, String> {
    buscar_repos_en(&ruta)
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

/// En un hilo aparte: el detalle lanza varios `git` y no debe congelar la UI.
#[tauri::command]
pub async fn detalle_surco(estado: tauri::State<'_, Estado>, id: String) -> Result<DetalleSurco, String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || {
        abrir(&ruta).map_err(|e| e.to_string())?.detalle(&id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("La lectura del detalle falló: {e}"))?
}

/// Corre en un hilo aparte para no congelar la UI (git fetch puede tardar).
#[tauri::command]
pub async fn traer_lo_nuevo(rutas: Vec<String>) -> Result<Vec<ResultadoFetch>, String> {
    let rutas: Vec<PathBuf> = rutas.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || fetch_repos(&rutas))
        .await
        .map_err(|e| format!("La tarea de traer lo nuevo falló: {e}"))
}

// --- Mesa de trabajo (v2): preparar y hacer surco ---

fn ruta_abierta(estado: &Estado) -> Result<PathBuf, String> {
    let g = estado.0.lock().map_err(|_| "El estado interno de Vinilo quedó dañado; vuelve a abrir el repositorio".to_string())?;
    g.clone().ok_or_else(|| SIN_DISCO.to_string())
}

pub fn estado_mesa_en(estado: &Estado) -> Result<Vec<CambioArchivo>, String> {
    mesa::estado(&ruta_abierta(estado)?).map_err(|e| e.to_string())
}

pub fn preparar_archivos_en(estado: &Estado, archivos: &[String]) -> Result<(), String> {
    mesa::preparar(&ruta_abierta(estado)?, archivos).map_err(|e| e.to_string())
}

pub fn quitar_preparados_en(estado: &Estado, archivos: &[String]) -> Result<(), String> {
    mesa::quitar_de_preparados(&ruta_abierta(estado)?, archivos).map_err(|e| e.to_string())
}

pub fn diff_mesa_en(estado: &Estado, archivo: &str, preparado: bool) -> Result<String, String> {
    mesa::diff_archivo(&ruta_abierta(estado)?, archivo, preparado).map_err(|e| e.to_string())
}

pub fn hacer_surco_en(estado: &Estado, mensaje: &str) -> Result<String, String> {
    mesa::hacer_surco(&ruta_abierta(estado)?, mensaje).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn estado_mesa(estado: tauri::State<Estado>) -> Result<Vec<CambioArchivo>, String> {
    estado_mesa_en(&estado)
}

#[tauri::command]
pub fn preparar_archivos(estado: tauri::State<Estado>, archivos: Vec<String>) -> Result<(), String> {
    preparar_archivos_en(&estado, &archivos)
}

#[tauri::command]
pub fn quitar_preparados(estado: tauri::State<Estado>, archivos: Vec<String>) -> Result<(), String> {
    quitar_preparados_en(&estado, &archivos)
}

#[tauri::command]
pub fn diff_mesa(estado: tauri::State<Estado>, archivo: String, preparado: bool) -> Result<String, String> {
    diff_mesa_en(&estado, &archivo, preparado)
}

#[tauri::command]
pub fn hacer_surco(estado: tauri::State<Estado>, mensaje: String) -> Result<String, String> {
    hacer_surco_en(&estado, &mensaje)
}

pub fn crear_pista_en(estado: &Estado, nombre: &str, desde: Option<&str>, cambiar: bool) -> Result<(), String> {
    pistas::crear_pista(&ruta_abierta(estado)?, nombre, desde, cambiar).map_err(|e| e.to_string())
}

pub fn cambiar_pista_en(estado: &Estado, nombre: &str) -> Result<(), String> {
    pistas::cambiar_pista(&ruta_abierta(estado)?, nombre).map_err(|e| e.to_string())
}

pub fn borrar_pista_en(estado: &Estado, nombre: &str) -> Result<(), String> {
    pistas::borrar_pista(&ruta_abierta(estado)?, nombre).map_err(|e| e.to_string())
}

pub fn mezclar_pista_en(estado: &Estado, pista: &str) -> Result<ResultadoMezcla, String> {
    pistas::mezclar(&ruta_abierta(estado)?, pista).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn crear_pista(estado: tauri::State<Estado>, nombre: String, desde: Option<String>, cambiar: bool) -> Result<(), String> {
    crear_pista_en(&estado, &nombre, desde.as_deref(), cambiar)
}

#[tauri::command]
pub fn cambiar_pista(estado: tauri::State<Estado>, nombre: String) -> Result<(), String> {
    cambiar_pista_en(&estado, &nombre)
}

#[tauri::command]
pub fn borrar_pista(estado: tauri::State<Estado>, nombre: String) -> Result<(), String> {
    borrar_pista_en(&estado, &nombre)
}

#[tauri::command]
pub fn mezclar_pista(estado: tauri::State<Estado>, pista: String) -> Result<ResultadoMezcla, String> {
    mezclar_pista_en(&estado, &pista)
}

// --- Mezclas con conflictos ---

fn parse_modo(modo: &str) -> Result<ModoMezcla, String> {
    match modo {
        "rapida" => Ok(ModoMezcla::Rapida),
        "vista" => Ok(ModoMezcla::Vista),
        "resolver" => Ok(ModoMezcla::Resolver),
        otro => Err(format!("Modo de mezcla no válido: «{otro}» (usa rapida, vista o resolver)")),
    }
}

fn parse_lado(lado: &str) -> Result<LadoCompleto, String> {
    match lado {
        "nuestro" => Ok(LadoCompleto::Nuestro),
        "suyo" => Ok(LadoCompleto::Suyo),
        otro => Err(format!("Lado no válido: «{otro}» (usa nuestro o suyo)")),
    }
}

pub fn iniciar_mezcla_en(estado: &Estado, pista: &str, modo: &str) -> Result<ResultadoMezcla, String> {
    let modo = parse_modo(modo)?;
    conflictos::iniciar_mezcla(&ruta_abierta(estado)?, pista, modo).map_err(|e| e.to_string())
}

pub fn estado_mezcla_en(estado: &Estado) -> Result<EstadoMezcla, String> {
    conflictos::estado_mezcla(&ruta_abierta(estado)?).map_err(|e| e.to_string())
}

pub fn leer_conflicto_en(estado: &Estado, archivo: &str) -> Result<ArchivoEnConflicto, String> {
    conflictos::leer_conflicto(&ruta_abierta(estado)?, archivo).map_err(|e| e.to_string())
}

pub fn resolver_con_lado_en(estado: &Estado, archivo: &str, lado: &str) -> Result<(), String> {
    let lado = parse_lado(lado)?;
    conflictos::resolver_con_lado(&ruta_abierta(estado)?, archivo, lado).map_err(|e| e.to_string())
}

pub fn resolver_archivo_en(estado: &Estado, archivo: &str, texto: &str) -> Result<(), String> {
    conflictos::resolver_archivo(&ruta_abierta(estado)?, archivo, texto).map_err(|e| e.to_string())
}

pub fn terminar_mezcla_en(estado: &Estado) -> Result<String, String> {
    conflictos::terminar_mezcla(&ruta_abierta(estado)?).map_err(|e| e.to_string())
}

pub fn abortar_mezcla_en(estado: &Estado) -> Result<(), String> {
    conflictos::abortar_mezcla(&ruta_abierta(estado)?).map_err(|e| e.to_string())
}

/// Cambia a `destino` (falla con el error de `cambiar_pista` si hay trabajo sin
/// guardar) y luego inicia la mezcla de `origen`. Si la mezcla falla no vuelve atrás.
pub fn cambiar_y_mezclar_en(estado: &Estado, destino: &str, origen: &str, modo: &str) -> Result<ResultadoMezcla, String> {
    let modo = parse_modo(modo)?;
    let ruta = ruta_abierta(estado)?;
    pistas::cambiar_pista(&ruta, destino).map_err(|e| e.to_string())?;
    conflictos::iniciar_mezcla(&ruta, origen, modo).map_err(|e| e.to_string())
}

const MSG_HILO: &str = "La tarea de mezcla falló";

#[tauri::command]
pub async fn iniciar_mezcla(estado: tauri::State<'_, Estado>, pista: String, modo: String) -> Result<ResultadoMezcla, String> {
    let modo = parse_modo(&modo)?;
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::iniciar_mezcla(&ruta, &pista, modo).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub fn estado_mezcla(estado: tauri::State<Estado>) -> Result<EstadoMezcla, String> {
    estado_mezcla_en(&estado)
}

#[tauri::command]
pub async fn leer_conflicto(estado: tauri::State<'_, Estado>, archivo: String) -> Result<ArchivoEnConflicto, String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::leer_conflicto(&ruta, &archivo).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub async fn resolver_con_lado(estado: tauri::State<'_, Estado>, archivo: String, lado: String) -> Result<(), String> {
    let lado = parse_lado(&lado)?;
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::resolver_con_lado(&ruta, &archivo, lado).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub async fn resolver_archivo(estado: tauri::State<'_, Estado>, archivo: String, texto: String) -> Result<(), String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::resolver_archivo(&ruta, &archivo, &texto).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub async fn terminar_mezcla(estado: tauri::State<'_, Estado>) -> Result<String, String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::terminar_mezcla(&ruta).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub async fn abortar_mezcla(estado: tauri::State<'_, Estado>) -> Result<(), String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || conflictos::abortar_mezcla(&ruta).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

#[tauri::command]
pub async fn cambiar_y_mezclar(
    estado: tauri::State<'_, Estado>,
    destino: String,
    origen: String,
    modo: String,
) -> Result<ResultadoMezcla, String> {
    let modo = parse_modo(&modo)?;
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || {
        pistas::cambiar_pista(&ruta, &destino).map_err(|e| e.to_string())?;
        conflictos::iniciar_mezcla(&ruta, &origen, modo).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("{MSG_HILO}: {e}"))?
}

// --- GitLab (vía glab) ---

#[tauri::command]
pub async fn glab_listo() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(gitlab::glab_listo)
        .await
        .map_err(|e| format!("La comprobación de glab falló: {e}"))
}

#[tauri::command]
pub async fn listar_proyectos_gitlab() -> Result<Vec<ProyectoRemoto>, String> {
    tauri::async_runtime::spawn_blocking(|| gitlab::listar_proyectos().map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("La lista de proyectos falló: {e}"))?
}

/// Usuario y foto de GitLab de los autores `(email, nombre)` del disco abierto.
/// Los que no se encuentran no vienen en la respuesta.
#[tauri::command]
pub async fn perfiles_gitlab(
    estado: tauri::State<'_, Estado>,
    autores: Vec<(String, String)>,
) -> Result<Vec<gitlab::PerfilGitlab>, String> {
    let ruta = ruta_abierta(&estado)?;
    tauri::async_runtime::spawn_blocking(move || gitlab::perfiles_de_autores(&ruta, &autores))
        .await
        .map_err(|e| format!("La búsqueda de perfiles falló: {e}"))
}

/// Clona `proyecto` dentro de `carpeta` y devuelve la ruta del repo clonado.
#[tauri::command]
pub async fn clonar_proyecto(proyecto: String, carpeta: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        gitlab::clonar(&proyecto, Path::new(&carpeta))
            .map(|r| r.to_string_lossy().into_owned())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("La clonación falló: {e}"))?
}
