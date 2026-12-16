pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::Estado::default())
        .invoke_handler(tauri::generate_handler![
            commands::abrir_repo,
            commands::buscar_repos,
            commands::listar_pistas,
            commands::listar_autores,
            commands::cargar_surcos,
            commands::detalle_surco,
            commands::traer_lo_nuevo,
            commands::estado_mesa,
            commands::preparar_archivos,
            commands::quitar_preparados,
            commands::diff_mesa,
            commands::hacer_surco,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
