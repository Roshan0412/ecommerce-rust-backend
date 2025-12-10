use serde::{Serialize, Deserialize};
use bigdecimal::BigDecimal;
use clickhouse::Row;

#[derive(Debug, Serialize, Deserialize)]
pub struct SalesReport {
    pub total_sales: BigDecimal,
    pub total_orders: i64,
    pub average_order_value: BigDecimal,
    pub total_products_sold: i64,
    pub average_items_per_order: BigDecimal,
    pub new_customer_orders: i64,
    pub returning_customer_orders: i64,
    pub revenue_by_status: Vec<RevenueByStatus>,
    pub most_cancelled_products: Vec<CancelledProduct>,
    pub top_selling_products: Vec<TopProduct>,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize, Deserialize, Row)]
pub struct RevenueByStatus {
    pub status: String,
    pub revenue: f64,
}

#[derive(Debug, Serialize, Deserialize, Row)]
pub struct CancelledProduct {
    pub product_name: String,
    pub cancel_count: u64,
}

#[derive(Debug, Serialize, Deserialize, Row)]
pub struct TopProduct {
    pub product_id: String,
    pub total_quantity_sold: u64,
}

#[derive(Debug, Row, Deserialize)]
pub struct TotalStats {
    pub total_sales: f64,
    pub total_orders: u64,
}

#[derive(Debug, Row, Deserialize)]
pub struct ProductStats {
    pub total_products_sold: u64,
}

#[derive(Debug, Row, Deserialize)]
pub struct CustomerStats {
    pub new_customer_orders: u64,
    pub returning_customer_orders: u64,
}