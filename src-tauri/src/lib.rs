use contextual_bandit::{manager as cb_manager, notifications};
use embedding::service::EmbeddingManager;
use llm::{mcp_client, mcp_server, LoycaServer};
use ocr::OcrManager;
use screenshots::Screen;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

mod background_tasks;
mod constants;
mod contextual_bandit;
mod embedding;
mod helpers;
mod llm;
mod logging;
mod ocr;
mod sql;
mod window_manager;

#[tauri::command]
async fn create_avatar_window(app_handle: AppHandle) -> Result<(), String> {
    tracing::info!("Creating avatar window");
    let screens = Screen::all().map_err(|e| {
        let error_msg = format!("Failed to get screens: {}", e);
        tracing::error!("{}", error_msg);
        error_msg
    })?;
    let screen = screens.first().ok_or("No screens found")?;

    let avatar_width = 200.0;
    let avatar_height = 250.0;
    let margin = 20.0;

    // bottom right corner
    let x_position = screen.display_info.width as f64 - avatar_width - margin;
    let y_position = screen.display_info.height as f64 - avatar_height - margin;

    WebviewWindowBuilder::new(&app_handle, "avatar", WebviewUrl::App("/avatar".into()))
        .title("Avatar")
        .inner_size(avatar_width, avatar_height)
        .position(x_position, y_position)
        // .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .transparent(true)
        .shadow(false)
        .build()
        .map_err(|e| {
            let error_msg = format!("Failed to create avatar window: {}", e);
            tracing::error!("{}", error_msg);
            error_msg
        })?;
    tracing::info!(
        "Avatar window created successfully at position ({}, {})",
        x_position,
        y_position
    );
    Ok(())
}

#[tauri::command]
async fn create_main_window(app_handle: AppHandle) -> Result<(), String> {
    tracing::info!("Creating or focusing main window");
    // Check if main window already exists
    if let Some(main_window) = app_handle.get_webview_window("main") {
        // Window exists, just focus it
        main_window.set_focus().map_err(|e| {
            let error_msg = format!("Failed to focus main window: {}", e);
            tracing::error!("{}", error_msg);
            error_msg
        })?;
        tracing::info!("Main window focused successfully");
        return Ok(());
    }

    // Create new main window
    let screens = Screen::all().map_err(|e| format!("Failed to get screens: {}", e))?;
    let screen = screens.first().ok_or("No screens found")?;

    let window_width = 1200.0;
    let window_height = 900.0;

    // Center the window
    let x_position = (screen.display_info.width as f64 - window_width) / 2.0;
    let y_position = (screen.display_info.height as f64 - window_height) / 2.0;

    WebviewWindowBuilder::new(&app_handle, "main", WebviewUrl::App("/".into()))
        .title("Loyca.ai - Configuration")
        .inner_size(window_width, window_height)
        .position(x_position, y_position)
        .resizable(true)
        .decorations(true)
        .always_on_top(false)
        .skip_taskbar(false)
        .transparent(false)
        .shadow(true)
        .build()
        .map_err(|e| {
            let error_msg = format!("Failed to create main window: {}", e);
            tracing::error!("{}", error_msg);
            error_msg
        })?;

    tracing::info!(
        "Main window created successfully at position ({}, {})",
        x_position,
        y_position
    );
    tracing::info!("Avatar window closed successfully");
    Ok(())
}

#[tauri::command]
async fn close_app(app_handle: AppHandle) -> Result<(), String> {
    tracing::info!("Closing application");
    // Close avatar window if it exists
    if let Some(avatar_window) = app_handle.get_webview_window("avatar") {
        avatar_window
            .close()
            .map_err(|e| format!("Failed to close avatar window: {}", e))?;
    }

    // Close main window if it exists
    if let Some(main_window) = app_handle.get_webview_window("main") {
        main_window
            .close()
            .map_err(|e| format!("Failed to close main window: {}", e))?;
    }

    // Shutdown all MCP clients
    let mcp_manager = app_handle.state::<mcp_client::McpClientManager>();
    mcp_manager.shutdown_all().await;

    cb_manager::save_bandit_agent()?;

    tracing::info!("Application closed successfully");
    Ok(())
}

#[tauri::command]
async fn close_avatar_window(app_handle: AppHandle) -> Result<(), String> {
    tracing::info!("Closing avatar window");
    // Close avatar window if it exists
    if let Some(avatar_window) = app_handle.get_webview_window("avatar") {
        avatar_window
            .close()
            .map_err(|e| format!("Failed to close avatar window: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
fn resize_avatar_window(width: f64, height: f64, window: tauri::Window) -> Result<(), String> {
    let scale_factor = window.scale_factor().map_err(|e| e.to_string())?;

    let current_pos = window
        .outer_position()
        .map_err(|e| e.to_string())?
        .to_logical::<f64>(scale_factor);

    let current_size = window
        .inner_size()
        .map_err(|e| e.to_string())?
        .to_logical::<f64>(scale_factor);

    let right_edge = current_pos.x + current_size.width;
    let bottom_edge = current_pos.y + current_size.height;

    let new_pos = tauri::LogicalPosition {
        x: right_edge - width,
        y: bottom_edge - height,
    };

    let new_size = tauri::LogicalSize { width, height };

    window.set_size(new_size).map_err(|e| e.to_string())?;
    window.set_position(new_pos).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn set_config_value(app_handle: AppHandle, key: &str, value: &str) -> Result<(), String> {
    sql::set_config_value(key, value)?;
    if key == "screenshot_delay"
        || key == "user_intention_delay"
        || key == "enable_background_tasks"
    {
        background_tasks::manage_background_tasks(app_handle.clone()).await?;
    }

    if key == "enable_background_tasks" && value == "true" {
        sql::queries::unfocus_current_app().ok(); // unfocus current app
    }

    app_handle.emit("set-config-value", ()).map_err(|e| {
        let error_msg = format!("Failed to emit set-config-value event: {}", e);
        tracing::error!("{}", error_msg);
        error_msg
    })?;
    let log_value = if key.contains("api_key") {
        let visible_chars = 5.min(value.len());
        format!(
            "{}{}",
            &value[..visible_chars],
            "*".repeat(value.len().saturating_sub(visible_chars))
        )
    } else {
        value.to_string()
    };
    tracing::info!("Set config value: {} = {}", key, log_value);
    Ok(())
}

#[tauri::command]
async fn emit_to_avatar(
    app_handle: AppHandle,
    event: &str,
    payload: serde_json::Value,
) -> Result<(), String> {
    app_handle.emit(event, payload).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Initialize logging first
            let app_data_dir = app.path().app_data_dir().unwrap();
            if let Err(e) = logging::init_logging(&app_data_dir) {
                eprintln!("Failed to initialize logging: {}", e);
                std::process::exit(1);
            }

            // Clean up old log files (older than 3 days)
            if let Err(e) = logging::cleanup_old_logs(&app_data_dir, 3) {
                tracing::warn!("Failed to cleanup old logs: {}", e);
            }

            tracing::info!("Starting Loyca.ai application");

            if let Err(e) = sql::init(app) {
                tracing::error!("Failed to initialize database: {}", e);
                std::process::exit(1);
            }
            sql::queries::delete_windows_info_older_than(3600 * 24).ok(); // Clear all info older than 1 day

            // Initialize bandit agent
            if let Err(e) = contextual_bandit::manager::initialize_bandit_agent() {
                tracing::error!("Failed to initialize bandit agent: {}", e);
            }

            // Get app data directory for MCP config and initialize manager
            let app_data_dir = app.path().app_data_dir().unwrap();
            let config_path = app_data_dir.join("mcp_config.json");
            let mcp_manager = mcp_client::McpClientManager::with_config_path(config_path);

            // Store the MCP client manager in app state
            app.manage(mcp_manager.clone());

            // Initialize MCP server manager
            let mcp_server_manager =
                Arc::new(mcp_server::McpServerManager::new(app.handle().clone()));
            app.manage(mcp_server_manager.clone());

            // Initialize MCP manager and load servers from config
            tauri::async_runtime::spawn(async move {
                // Load existing servers from config file
                if let Err(e) = mcp_manager.load_servers_from_config().await {
                    tracing::error!("Failed to load MCP servers from config: {}", e);
                }
            });

            // Update Local Tools
            let loyca_server = LoycaServer::new(app.handle().clone());
            sql::queries::update_local_tools(loyca_server.list_tools(false))?;

            Ok(())
        })
        .manage(EmbeddingManager::new())
        .manage(OcrManager::new())
        .invoke_handler(tauri::generate_handler![
            create_avatar_window,
            create_main_window,
            close_app,
            resize_avatar_window,
            close_avatar_window,
            // LLM chat
            llm::chat::call_model,
            llm::chat::stop_model,
            llm::chat::validate_connection,
            llm::chat::get_all_chat_sessions,
            llm::chat::get_chat_sessions,
            llm::chat::delete_chat_session,
            llm::chat::delete_chat_sessions,
            llm::chat::delete_all_chat_sessions,
            llm::chat::get_chat_history,
            emit_to_avatar,
            // Testing purposes
            llm::image_analysis::take_screenshot,
            llm::user_intention::analyze_user_intention_command,
            llm::user_intention::get_user_intentions_command,
            llm::suggestions::generate_fake_suggestion,
            llm::suggestions::screenshots_context,
            // Semantic Search
            llm::local_tools::semantic_search_window_info,
            // Embedding service
            embedding::init_embedding_service,
            embedding::embedding_service_info,
            embedding::create_embedding,
            embedding::compute_text_similarity,
            embedding::compute_embedding_similarity,
            // OCR service
            ocr::init_ocr_service,
            ocr::ocr_service_info,
            ocr::process_image_from_url,
            ocr::take_screenshot_and_process,
            // window_manager
            window_manager::get_active_window_info,
            // sql
            set_config_value,
            sql::get_global_config,
            sql::get_window_info_by_pid,
            sql::get_window_info_by_pid_and_time,
            sql::get_all_apps,
            sql::get_apps_by_time_range,
            // background tasks
            background_tasks::init_background_task_manager,
            background_tasks::stop_all_background_tasks,
            background_tasks::manage_background_tasks,
            background_tasks::get_background_tasks_status,
            // contextual bandit
            cb_manager::get_choosen_arm_from_user_intention_id,
            cb_manager::get_bandit_stats,
            cb_manager::restart_contextual_bandit,
            notifications::send_notification,
            notifications::handle_notification_response,
            // MCP Client
            mcp_client::add_mcp_server,
            mcp_client::remove_mcp_server,
            mcp_client::list_mcp_servers,
            mcp_client::is_mcp_server_running,
            mcp_client::get_mcp_server_config,
            mcp_client::list_mcp_tools,
            mcp_client::update_tool_status,
            mcp_client::update_tool_status_by_server,
            // MCP Server
            mcp_server::start_mcp_server,
            mcp_server::stop_mcp_server,
            mcp_server::get_mcp_server_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
