//! SE Designer – Tauri-Hülle. Die Logik steckt in `se-core`.

mod appdirs;
mod commands;
mod settings;

use commands::AppState;

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new(settings::Settings::load()))
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::get_paths,
            commands::settings::get_mods,
            commands::settings::get_worlds,
            commands::catalog::load_catalog,
            commands::catalog::suggest_dlcs,
            commands::catalog::block_icon,
            commands::blueprint::list_blueprints,
            commands::blueprint::blueprint_thumb,
            commands::blueprint::blueprint_summary,
            commands::uninstall::app_data_dirs,
            commands::uninstall::remove_app_data,
            commands::update::app_version,
            commands::update::check_update,
            commands::update::install_update,
            commands::blueprint::open_blueprint,
            commands::blueprint::current_blueprint,
            commands::blueprint::save_blueprint,
            commands::blueprint::save_blueprint_as,
            commands::edit::new_blueprint,
            commands::edit::edit_place,
            commands::edit::edit_remove,
            commands::edit::edit_rotate,
            commands::edit::edit_mirror,
            commands::edit::edit_move,
            commands::edit::edit_copy,
            commands::edit::edit_paste,
            commands::edit::edit_undo,
            commands::edit::edit_redo,
            commands::physics::physics_options,
            commands::physics::analyze_flight,
            commands::guide::guide_plan,
            commands::guide::guide_bom,
            commands::guide::guide_refineries,
            commands::guide::write_export,
            commands::guide::open_path,
            commands::air::air_check,
            commands::blocks::block_settings,
            commands::blocks::set_block_settings,
            commands::blocks::set_block_fields,
            commands::blocks::set_block_names,
            commands::blocks::grid_groups,
            commands::blocks::set_group,
            commands::blocks::programmable_blocks,
            commands::blocks::read_text_file,
            commands::models::block_model,
            commands::models::wheel_preview,
            commands::edit::edit_symmetry,
            commands::edit::placement_check,
            commands::blocks::block_inventory,
            commands::blocks::set_inventory_amount,
            commands::blocks::set_terminal_value,
            commands::blocks::set_safe_zone,
            commands::models::model_texture,
            commands::models::model_normal,
            commands::models::skins,
            commands::models::skin_textures,
            commands::blocks::paint_blocks,
            commands::testing::test_enabled,
            commands::testing::test_take_commands,
            commands::testing::test_write,
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Start von SE Designer");
}
