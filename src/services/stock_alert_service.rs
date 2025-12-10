use crate::models::product::Product;
use crate::models::stock_alert::StockAlertEvent;
use anyhow::{Context, Result};
use chrono::Utc;
use sqlx::{PgPool, query_as, query};
use uuid::Uuid;

use crate::services::email_event_producer::produce_stock_alert_event;

const LOW_STOCK_THRESHOLD: i64 = 10;

pub async fn check_and_alert_stock(db_pool: &PgPool, product_id: Uuid) -> Result<()> {
    let product = query_as!(
        Product,
        r#"
        SELECT id, name, description, price, stock_quantity, category_id, is_active, created_at
        FROM products
        WHERE id = $1
        "#,
        product_id
    )
    .fetch_optional(db_pool)
    .await?
    .context("Product not found")?;

    if product.stock_quantity > LOW_STOCK_THRESHOLD {
        return Ok(());
    }

    let admins = sqlx::query!(
        r#"
        SELECT email
        FROM users
        WHERE role = 'admin'
        "#
    )
    .fetch_all(db_pool)
    .await?;

    for admin in admins {
        let event = StockAlertEvent {
            product_id: product.id,
            product_name: product.name.clone(),
            stock_quantity: product.stock_quantity,
            email: admin.email.clone(),
        };

        if let Err(e) = produce_stock_alert_event(event).await {
            eprintln!("Failed to produce stock alert event: {}", e);
        }

        query!(
            r#"
            INSERT INTO stock_alerts (id, product_id, sent_to, sent_at)
            VALUES ($1, $2, $3, $4)
            "#,
            Uuid::new_v4(),
            product.id,
            admin.email,
            Utc::now()
        )
        .execute(db_pool)
        .await?;
    }

    Ok(())
}
