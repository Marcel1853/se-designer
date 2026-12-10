//! SE Designer – Tauri-Hülle. Die Logik steckt in `se-core`.

mod appdirs;
mod commands;
mod logging;
mod settings;

use commands::AppState;

/// `se-designer --mcp`: MCP-Server ohne Fenster (stdio)
pub fn run_mcp() {
    logging::init("MCP (stdio)");
    // Testabsturz für tools/protokolle.sh (nur im Testmodus)
    if std::env::var_os("SE_TEST_DIR").is_some() && std::env::var_os("SE_TEST_PANIC").is_some() {
        panic!("Testabsturz");
    }
    se_mcp::run_stdio();
}

pub fn run() {
    logging::init("App");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new(settings::Settings::load()))
        .setup(|app| {
            commands::mcp_live::apply(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::logs::log_read,
            commands::logs::log_crashes,
            commands::logs::log_crashes_seen,
            commands::logs::log_ui,
            commands::logs::log_dir,
            commands::logs::log_report,
            commands::logs::open_url,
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
            commands::session::restore_session,
            commands::mcp_live::mcp_status,
            commands::blueprint::save_blueprint,
            commands::blueprint::save_blueprint_as,
            commands::edit::new_blueprint,
            commands::edit::set_grid_static,
            commands::edit::set_main_grid,
            commands::edit::delete_grid,
            commands::edit::rename_grid,
            commands::edit::remove_empty_grids,
            commands::edit::edit_place,
            commands::edit::edit_remove,
            commands::edit::edit_rotate,
            commands::edit::edit_mirror,
            commands::edit::edit_move,
            commands::edit::edit_copy,
            commands::edit::edit_cut,
            commands::edit::edit_clip_mirror,
            commands::edit::set_description,
            commands::thumb::set_thumbnail,
            commands::thumb::read_image,
            commands::modules::module_list,
            commands::modules::module_save,
            commands::modules::module_pick,
            commands::modules::module_info,
            commands::modules::module_toggle_dock,
            commands::modules::module_redetect,
            commands::modules::module_set_kind,
            commands::modules::module_delete,
            commands::edit::edit_paste,
            commands::edit::edit_undo,
            commands::edit::edit_redo,
            commands::physics::physics_options,
            commands::physics::analyze_flight,
            commands::physics::physics_links,
            commands::subgrids::attach_top,
            commands::subgrids::detach_top,
            commands::subgrids::split_blocks,
            commands::subgrids::merge_grids,
            commands::conveyor::conveyor_route,
            commands::conveyor::conveyor_tubes,
            commands::replace::replace_preview,
            commands::replace::replace_blocks,
            commands::replace::replace_targets,
            commands::guide::guide_plan,
            commands::guide::guide_bom,
            commands::guide::guide_refineries,
            commands::guide::write_export,
            commands::guide::open_path,
            commands::air::air_check,
            commands::conveyor::conveyor_net,
            commands::workshop::fetch_mod_names,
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
            commands::blocks::set_main_cockpit,
            commands::blocks::set_safe_zone,
            commands::models::model_texture,
            commands::models::model_normal,
            commands::models::skins,
            commands::models::skin_textures,
            commands::blocks::paint_blocks,
            commands::testing::test_enabled,
            commands::testing::test_take_commands,
            commands::testing::test_write,
            commands::testing::test_path,
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Start von SE Designer");
}
