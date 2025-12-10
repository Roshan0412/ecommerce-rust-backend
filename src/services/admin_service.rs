use sqlx::PgPool;
use anyhow::Result;
use bigdecimal::BigDecimal;

use crate::models::admin_stats::{DashboardData, TopCustomer, LowStockProduct};

pub async fn fetch_dashboard_data(pool: &PgPool) -> Result<DashboardData> {
    let total_sales_row = sqlx::query!(
        r#"SELECT COALESCE(SUM(total_amount), 0) AS "total_sales!: BigDecimal" FROM orders"#
    )
    .fetch_one(pool)
    .await?;

    let active_users: (i64,) = sqlx::query_as(
        "SELECT COUNT(DISTINCT user_id) FROM orders WHERE created_at > NOW() - INTERVAL '30 days'"
    )
    .fetch_one(pool)
    .await?;

    let low_stock_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM products WHERE stock_quantity < 10"
    )
    .fetch_one(pool)
    .await?;

    let raw_customers = sqlx::query!(
        r#"
        SELECT u.id AS user_id, u.name, u.email, SUM(o.total_amount) as total_spent
        FROM users u
        JOIN orders o ON o.user_id = u.id
        GROUP BY u.id
        ORDER BY total_spent DESC
        LIMIT 5
        "#
    )
    .fetch_all(pool)
    .await?;

    let top_customers = raw_customers
        .into_iter()
        .map(|c| TopCustomer {
            user_id: c.user_id,
            name: c.name,
            email: c.email,
            total_spent: c.total_spent.unwrap_or_else(|| BigDecimal::from(0)),
        })
        .collect();

    Ok(DashboardData {
        total_sales: total_sales_row.total_sales,
        active_users: active_users.0,
        low_stock_count: low_stock_count.0,
        top_customers,
    })
}

pub async fn fetch_low_stock_alerts(pool: &PgPool) -> Result<Vec<LowStockProduct>> {
    let products = sqlx::query_as!(
        LowStockProduct,
        "SELECT id AS product_id, name, stock_quantity FROM products WHERE stock_quantity < 10 AND is_active = TRUE ORDER BY stock_quantity ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(products)
}
