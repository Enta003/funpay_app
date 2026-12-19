// 1. Демо-генератор (наследие app.py)
function generateDemoOrders(count = 500) {
    const orders = [];
    const games = ["Honkai: Star Rail", "Dota 2", "Genshin Impact", "Brawl Stars", "Roblox"];
    for (let i = 0; i < count; i++) {
        orders.push({
            order_id: `DEMO-${100000 + i}`,
            created_at: new Date().toISOString(),
            game: games[Math.floor(Math.random() * games.length)],
            category: "Донат",
            title: "Товар #" + i,
            buyer: "buyer_" + i,
            status: Math.random() > 0.1 ? "completed" : "refunded",
            price: Math.floor(Math.random() * 5000) + 100
        });
    }
    return orders;
}

// 2. Агрегация данных (наследие app.py -> compute_analytics)
function computeAnalytics(orders) {
    const completed = orders.filter(o => o.status === "completed");
    const revenue = completed.reduce((acc, o) => acc + o.price, 0);
    return {
        summary: {
            total_revenue: revenue,
            completed_orders: completed.length,
            total_orders: orders.length
        },
        by_game: [] // Добавьте сюда логику группировки
    };
}

// 3. Вызов Rust
async function syncData() {
    const key = localStorage.getItem('golden_key');
    if (!key) return alert('Введите ключ');
    
    // Эмит прогресса
    window.__TAURI__.event.listen('parse-progress', (event) => {
        document.getElementById('sync-btn-text').innerText = event.payload;
    });

    try {
        const orders = await window.__TAURI__.core.invoke('parse_orders', { key, mode: 'full', stopId: null });
        localStorage.setItem('orders', JSON.stringify(orders));
        updateUI(computeAnalytics(orders));
    } catch (e) {
        alert('Ошибка: ' + e);
    }
}
