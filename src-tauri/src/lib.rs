use tauri::{AppHandle, Emitter};
use reqwest::Client;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use chrono::Datelike;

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

fn parse_date(date_str: &str) -> String {
    let months = [
        ("января", "01"), ("февраля", "02"), ("марта", "03"), ("апреля", "04"),
        ("мая", "05"), ("июня", "06"), ("июля", "07"), ("августа", "08"),
        ("сентября", "09"), ("октября", "10"), ("ноября", "11"), ("декабря", "12")
    ];
    let now = chrono::Local::now();
    let lower = date_str.to_lowercase();
    
    if lower.contains("сегодня") {
        return now.format("%Y-%m-%d").to_string();
    } else if lower.contains("вчера") {
        return (now - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
    }

    for (name, num) in months {
        if lower.contains(name) {
            let parts: Vec<&str> = lower.split_whitespace().collect();
            if parts.len() >= 2 {
                let day = parts[0].parse::<u32>().unwrap_or(1);
                let year = if parts.len() > 2 { parts[2].parse::<i32>().unwrap_or(now.year()) } else { now.year() };
                return format!("{}-{:02}-{:02}", year, num, day);
            }
        }
    }
    now.format("%Y-%m-%d").to_string()
}

fn parse_html_page(resp: &str) -> Vec<Order> {
    let doc = Html::parse_document(resp);
    let item_sel = Selector::parse("a.tc-item").unwrap();
    let mut orders = Vec::new();
    
    for item in doc.select(&item_sel) {
        let order_id = item.select(&Selector::parse(".tc-order").unwrap())
            .next().map(|e| e.text().collect::<String>().trim().to_string()).unwrap_or_default();
        
        let status_class = item.value().attr("class").unwrap_or("");
        let status_text = item.select(&Selector::parse(".tc-status").unwrap())
            .next().map(|e| e.text().collect::<String>().trim().to_lowercase()).unwrap_or_default();
        
        let normalized_status = if status_class.contains("warning") { "open" }
            else if status_class.contains("danger") || status_text.contains("возврат") { "refunded" }
            else { "closed" };
            
        let price_text = item.select(&Selector::parse(".tc-price").unwrap())
            .next().map(|e| e.text().collect::<String>()).unwrap_or_default();
        
        let date_text = item.select(&Selector::parse(".tc-date-time, .tc-date").unwrap())
            .next().map(|e| e.text().collect::<String>()).unwrap_or_default();
            
        let desc_block = item.select(&Selector::parse(".tc-desc").unwrap()).next();
        let desc = desc_block.as_ref().map(|e| e.text().collect::<String>()).unwrap_or_default();
        let game = if let Some(_idx) = desc.find(',') {
            let parts: Vec<&str> = desc.splitn(2, ',').collect();
            (parts[0].trim().to_string(), parts[1].trim().to_string())
        } else {
            (desc.trim().to_string(), desc.trim().to_string())
        };

        let game_name = game.0.clone();
        orders.push(Order {
            order_id,
            created_at: parse_date(&date_text),
            game: game.0,
            category: game.1,
            title: desc.replace(&format!("{},", game_name), "").trim().to_string(),
            buyer: item.select(&Selector::parse(".media-user-name").unwrap())
                .next().map(|e| e.text().collect::<String>().trim().to_string()).unwrap_or_default(),
            status: normalized_status.to_string(),
            price: price_text.replace("₽", "").replace(" ", "").replace(",", ".").parse::<f64>().unwrap_or(0.0),
        });
    }
    orders
}

#[tauri::command]
async fn parse_orders(app: AppHandle, key: String, _mode: String, _stop_id: Option<String>) -> Result<Vec<Order>, String> {
    use std::collections::HashSet;

    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
        .cookie_store(true)
        .build()
        .map_err(|e| e.to_string())?;

    let mut orders = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut continue_token: Option<String> = None;
    let mut page = 1;

    loop {
        app.emit("parse-progress", format!("Парсинг страницы {}", page)).map_err(|e| e.to_string())?;

        let mut req = if continue_token.is_none() {
            client.get("https://funpay.com/orders/trade")
        } else {
            client.post("https://funpay.com/orders/trade")
                .header("X-Requested-With", "XMLHttpRequest")
                .header("Content-Type", "application/x-www-form-urlencoded")
        }
        .header("Cookie", format!("golden_key={}", key));

        if let Some(token) = &continue_token {
            let body = if token.starts_with('/') {
                // Если токен похож на путь, делаем GET
                String::new()
            } else {
                format!("continue={}", token)
            };
            
            if body.is_empty() {
                req = client.get(format!("https://funpay.com{}", token))
                    .header("Cookie", format!("golden_key={}", key));
            } else {
                req = req.body(body);
            }
        }
        
        let resp = req.send().await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
        
        let (page_orders, next_token) = {
            let doc = Html::parse_document(&resp);
            let orders = parse_html_page(&resp);
            let token = doc.select(&Selector::parse("input[name='continue']").unwrap())
                .next().and_then(|el| el.value().attr("value"))
                .filter(|v| !v.is_empty())
                .map(|v| v.to_string())
                .or_else(|| orders.last().map(|o| o.order_id.trim_start_matches('#').to_string()));
            (orders, token)
        };
        
        let mut new_items_count = 0;
        for order in page_orders {
            if !seen_ids.contains(&order.order_id) {
                seen_ids.insert(order.order_id.clone());
                orders.push(order);
                new_items_count += 1;
            }
        }
            
        if new_items_count == 0 || next_token.is_none() || next_token == continue_token {
            break;
        }
        
        continue_token = next_token;
        page += 1;
        tokio::time::sleep(Duration::from_millis(800)).await;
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
