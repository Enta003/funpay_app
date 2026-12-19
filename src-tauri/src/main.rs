// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri_plugin_store::StoreBuilder;

#[tauri::command]
fn parse_orders(key: String) -> Result<String, String> {
    // Здесь будет логика парсинга (reqwest + scraper)
    // Сейчас возвращаем заглушку для проверки
    Ok(format!("Parsing orders with key: {}", key))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![parse_orders])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
