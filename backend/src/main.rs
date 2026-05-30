use axum::{routing::get, Router};
use http::HeaderValue;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    // 開発環境（Vite: ポート5173）からのアクセスを許可するCORSレイヤー
    let cors = CorsLayer::new().allow_origin(
        "http://localhost:5173"
            .parse::<HeaderValue>()
            .unwrap(),
    );

    // ルーターの設定
    let app = Router::new()
        .route("/api/hello", get(|| async { "Hello from Axum!" }))
        .layer(cors);

    // 127.0.0.1:3000 でリスナーをバインド
    let listener = tokio::net::TcpListener::bind("127.0.0.1:5170").await.unwrap();
    println!("Backend server running on http://127.0.0.1:5170");
    
    // サーバーの起動
    axum::serve(listener, app).await.unwrap();
}