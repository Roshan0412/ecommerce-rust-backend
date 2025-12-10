use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct StockAlert {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub sent_to: String,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StockAlertEvent {
    pub product_id: Uuid,
    pub product_name: String,
    pub stock_quantity: i64,
    pub email: String,
}