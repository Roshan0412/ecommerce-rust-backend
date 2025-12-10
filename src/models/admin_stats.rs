use serde::Serialize;
use uuid::Uuid;
use bigdecimal::BigDecimal;

#[derive(Serialize)]
pub struct DashboardData {
    pub total_sales: BigDecimal,
    pub active_users: i64,
    pub low_stock_count: i64,
    pub top_customers: Vec<TopCustomer>,
}

#[derive(Serialize)]
pub struct TopCustomer {
    pub user_id: Uuid,
    pub name: String,
    pub email: String,
    pub total_spent: BigDecimal,
}

#[derive(Serialize)]
pub struct LowStockProduct {
    pub product_id: Uuid,
    pub name: String,
    pub stock_quantity: i64,
}