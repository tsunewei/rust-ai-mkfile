use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

mod 

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/hello", get(hello));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("無法啟動伺服器");

    println!("API 正在 http://127.0.0.1:3000 執行");
    axum::serve(listener, app).await.expect("伺服器錯誤");
}

async fn hello() -> Json<Value> {
 
    Json(json!({ "message": "Hello, API!" }))
}