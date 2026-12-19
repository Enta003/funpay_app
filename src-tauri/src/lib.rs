use tauri::{AppHandle, Emitter};
use reqwest::Client;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Order {
    order_id: String,
    created_at: String,
    game: String,
    category: String,
    title: String,
    buyer: String,
    status: String,
    price: f64,
}

fn parse_html_page(resp: &str) -> Vec<Order> {
    let mut orders = Vec::new();
    let doc = Html::parse_document(resp);
    let item_sel = Selector::parse("a.tc-item").unwrap();
    
    for item in doc.select(&item_sel) {
        let order_id = item.select(&Selector::parse(".tc-order").unwrap())
            .next().map(|e| e.text().collect::<String>().replace("#", "")).unwrap_or_default();
        
        let status_text = item.select(&Selector::parse(".tc-status").unwrap())
            .next().map(|e| e.text().collect::<String>()).unwrap_or_default();
        let price_text = item.select(&Selector::parse(".tc-price").unwrap())
            .next().map(|e| e.text().collect::<String>()).unwrap_or_default();
        
        orders.push(Order {
            order_id,
            created_at: item.select(&Selector::parse(".tc-date-time").unwrap())
                .next().map(|e| e.text().collect::<String>()).unwrap_or_default(),
            game: "FunPay".to_string(),
            category: "Category".to_string(),
            title: item.select(&Selector::parse(".order-desc > div").unwrap())
                .next().map(|e| e.text().collect::<String>()).unwrap_or_default(),
            buyer: item.select(&Selector::parse(".media-user-name").unwrap())
                .next().map(|e| e.text().collect::<String>()).unwrap_or_default(),
            status: status_text,
            price: price_text.replace("₽", "").replace(" ", "").parse::<f64>().unwrap_or(0.0),
        });
    }
    orders
}

#[tauri::command]
async fn parse_orders(app: AppHandle, key: String, mode: String, stop_id: Option<String>) -> Result<Vec<Order>, String> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
        .cookie_store(true)
        .build()
        .map_err(|e| e.to_string())?;

    let mut orders = Vec::new();
    let mut page = 1;
    let mut continue_token: Option<String> = None;

    loop {
        app.emit("parse-progress", format!("Парсинг страницы {}", page)).map_err(|e| e.to_string())?;

        // Защита от бесконечного цикла
        if page > 50 { break; }

        let mut req = client.get("https://funpay.com/orders/trade");
        if let Some(token) = &continue_token {
            req = req.query(&[("continue", token)]);
        }
        
        let resp = req.header("Cookie", format!("golden_key={}", key))
            .send()
            .await
            .map_err(|e| e.to_string())?
            .text()
            .await
            .map_err(|e| e.to_string())?;

        let page_orders = parse_html_page(&resp);
        if page_orders.is_empty() { break; }

        // Проверка на дублирование (остановка, если все заказы уже были)
        let mut new_found = false;
        for order in page_orders {
            if mode == "quick" && stop_id.is_some() && order.order_id == *stop_id.as_ref().unwrap() {
                return Ok(orders);
            }
            if !orders.iter().any(|o| o.order_id == order.order_id) {
                orders.push(order);
                new_found = true;
            }
        }
        if !new_found { break; }

        // Parse token in a separate scope so the doc object dies
        let token = {
            let doc = Html::parse_document(&resp);
            doc.select(&Selector::parse("input[name='continue']").unwrap())
                .next().and_then(|el| el.value().attr("value")).map(|v| v.to_string())
        };
        
        // Остановка, если токен не изменился или исчез
        if token.is_none() || token == continue_token { break; }
        
        continue_token = token;
        
        page += 1;
        tokio::time::sleep(Duration::from_millis(1500)).await;
    }

    Ok(orders)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![parse_orders])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
