use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use clickhouse::Client;
use bigdecimal::{BigDecimal, FromPrimitive};

use crate::models::report::{CancelledProduct, RevenueByStatus, SalesReport, TopProduct, TotalStats, ProductStats, CustomerStats};

pub async fn generate_daily_sales_report() -> Result<SalesReport> {
    let now = Utc::now();
    let start = now
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    let end = start + Duration::days(1);
    
    query_sales_report(start, end).await
}

pub async fn generate_weekly_sales_report() -> Result<SalesReport> {
    let now = Utc::now();
    let start = (now.date_naive() - Duration::days(7))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    let end = (now.date_naive() + Duration::days(1))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    query_sales_report(start, end).await
}

pub async fn generate_monthly_sales_report() -> Result<SalesReport> {
    let now = Utc::now();
    let start = (now.date_naive() - Duration::days(30))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    let end = (now.date_naive() + Duration::days(1))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    query_sales_report(start, end).await
}

pub async fn generate_yearly_sales_report() -> Result<SalesReport> {
    let now = Utc::now();
    let start = (now.date_naive() - Duration::days(365))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    let end = (now.date_naive() + Duration::days(1))
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Utc)
        .unwrap();
    query_sales_report(start, end).await
}

pub async fn generate_custom_sales_report(from: DateTime<Utc>, to: DateTime<Utc>) -> Result<SalesReport> {
    query_sales_report(from, to).await
}

pub async fn query_sales_report(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<SalesReport> {
    let client = Client::default()
        .with_url("http://localhost:8123")
        .with_user("default")
        .with_password("")
        .with_database("ecommerce_analytics");

    let total_stats_query = format!(
        "SELECT 
            sum(toFloat64(total_amount)) as total_sales, 
            count(*) as total_orders 
         FROM order_events 
         WHERE parseDateTime64BestEffort(toString(created_at)) >= parseDateTime64BestEffort('{}')
           AND parseDateTime64BestEffort(toString(created_at)) < parseDateTime64BestEffort('{}')",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let row: Option<TotalStats> = client
        .query(&total_stats_query)
        .fetch_one()
        .await
        .ok();

    let fallback_query = format!(
        "SELECT 
            sum(toFloat64(total_amount)) as total_sales, 
            count(*) as total_orders 
         FROM order_events 
         WHERE toString(created_at) >= '{}'
           AND toString(created_at) < '{}'",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let row_fallback: Option<TotalStats> = if row.is_none() {
        client
            .query(&fallback_query)
            .fetch_one()
            .await
            .ok()
    } else {
        row
    };

    let final_row = row_fallback;
    
    let total_sales = BigDecimal::from_f64(final_row.as_ref().map(|r| r.total_sales).unwrap_or(0.0))
        .unwrap_or_default();
    let total_orders = final_row.map(|r| r.total_orders as i64).unwrap_or(0);

    let prod_query = format!(
        "SELECT sum(toUInt64(quantity)) as total_products_sold 
         FROM order_item_events 
         WHERE toString(created_at) >= '{}'
           AND toString(created_at) < '{}'",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let prod: Option<ProductStats> = client
        .query(&prod_query)
        .fetch_one()
        .await
        .ok();

    let total_products_sold = prod.map(|p| p.total_products_sold as i64).unwrap_or(0);

    let top_products_query = format!(
        "SELECT 
            toString(product_id) AS product_id, 
            sum(toUInt64(quantity)) as total_quantity_sold
        FROM order_item_events
        WHERE toString(created_at) >= '{}'
        AND toString(created_at) < '{}'
        GROUP BY product_id
        ORDER BY total_quantity_sold DESC
        LIMIT 5",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let top_selling_products: Vec<TopProduct> = client
        .query(&top_products_query)
        .fetch_all()
        .await
        .unwrap_or_default();

    let average_order_value = if total_orders > 0 {
        &total_sales / BigDecimal::from(total_orders)
    } else {
        BigDecimal::from(0)
    };

    let average_items_per_order = if total_orders > 0 {
        BigDecimal::from(total_products_sold) / BigDecimal::from(total_orders)
    } else {
        BigDecimal::from(0)
    };

    let customer_query = format!(
        "SELECT 
            countIf(toBool(is_new_customer) = true) as new_customer_orders, 
            countIf(toBool(is_new_customer) = false) as returning_customer_orders 
         FROM order_events 
         WHERE toString(created_at) >= '{}'
           AND toString(created_at) < '{}'",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let customer_stats: Option<CustomerStats> = client
        .query(&customer_query)
        .fetch_one()
        .await
        .ok();

    let new_customer_orders = customer_stats
        .as_ref()
        .map(|c| c.new_customer_orders as i64)
        .unwrap_or(0);
    let returning_customer_orders = customer_stats
        .as_ref()
        .map(|c| c.returning_customer_orders as i64)
        .unwrap_or(0);

    let revenue_query = format!(
        "SELECT 
            toString(status) as status, 
            sum(toFloat64(total_amount)) as revenue 
         FROM order_events 
         WHERE toString(created_at) >= '{}'
           AND toString(created_at) < '{}' 
         GROUP BY status",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let revenue_by_status: Vec<RevenueByStatus> = client
        .query(&revenue_query)
        .fetch_all()
        .await
        .unwrap_or_default();

    let cancelled_query = format!(
        "SELECT 
            toString(product_id) AS product_name, 
            count(toUInt64(quantity)) as cancel_count 
         FROM order_item_events 
         WHERE toString(status) = 'Cancelled' 
           AND toString(created_at) >= '{}'
           AND toString(created_at) < '{}' 
         GROUP BY product_id 
         ORDER BY cancel_count DESC 
         LIMIT 5",
        start.format("%Y-%m-%d %H:%M:%S"),
        end.format("%Y-%m-%d %H:%M:%S")
    );

    let most_cancelled_products: Vec<CancelledProduct> = client
        .query(&cancelled_query)
        .fetch_all()
        .await
        .unwrap_or_default();

    Ok(SalesReport {
        total_sales,
        total_orders,
        average_order_value,
        total_products_sold,
        average_items_per_order,
        new_customer_orders,
        returning_customer_orders,
        revenue_by_status,
        most_cancelled_products,
        top_selling_products,
        start_date: start.to_rfc3339(),
        end_date: end.to_rfc3339(),
    })
}