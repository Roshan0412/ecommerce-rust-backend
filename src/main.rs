use actix_web::{App, HttpServer, web};
use anyhow::Result;
use dotenvy::dotenv;
use sqlx::PgPool;
use std::env;

use ecommerce::config::db::init_db;
use ecommerce::routes::init_routes;
use ecommerce::services::email_event_consumer::consume_stock_alerts;
use ecommerce::services::order_event_consumer::consume_and_insert_order_events;
use ecommerce::utils::redis::init_redis;

#[actix_web::main]
async fn main() -> Result<()> {
    dotenv().ok();
    init_redis().expect("Failed to init Redis");

    tokio::spawn(async {
        if let Err(e) = consume_and_insert_order_events().await {
            eprintln!("Kafka consumer error: {}", e);
        }
    });

    tokio::spawn(async {
        if let Err(e) = consume_stock_alerts().await {
            eprintln!("Email alert consumer error: {}", e);
        }
    });

    let pool: PgPool = init_db().await.expect("Failed to create DB pool");

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("PORT").unwrap_or_else(|_| "5000".into());

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(init_routes)
    })
    .bind(format!("{}:{}", host, port))?
    .run()
    .await?;

    Ok(())
}
