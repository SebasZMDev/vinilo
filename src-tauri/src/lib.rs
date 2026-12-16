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
            commands::crear_pista,
            commands::cambiar_pista,
            commands::borrar_pista,
            commands::mezclar_pista,
            commands::iniciar_mezcla,
            commands::estado_mezcla,
            commands::leer_conflicto,
            commands::resolver_con_lado,
            commands::resolver_archivo,
            commands::terminar_mezcla,
            commands::abortar_mezcla,
            commands::cambiar_y_mezclar,
            commands::glab_listo,
            commands::listar_proyectos_gitlab,
            commands::clonar_proyecto,
            commands::perfiles_gitlab,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
