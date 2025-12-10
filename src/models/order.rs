use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use bigdecimal::BigDecimal;
use sqlx::Type;
use strum_macros::Display;

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Display)]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct Order {
    pub id: Uuid,
    pub user_id: Uuid,
    pub total_amount: BigDecimal,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateOrderItemInput {
    pub product_id: Uuid,
    pub quantity: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateOrderInput {
    pub items: Vec<CreateOrderItemInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: OrderStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrderEvent {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub total_amount: BigDecimal,
    pub status: String,
    pub is_new_customer: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrderItemEvent {
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub quantity: u32,
    pub price_at_order: BigDecimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

pub fn validate_create_order_items(items: &Vec<CreateOrderItemInput>) -> Result<(), String> {
    if items.is_empty() {
        return Err("Order must contain at least one item.".into());
    }

    for item in items {
        if item.quantity <= 0 {
            return Err(format!("Invalid quantity for product {}", item.product_id));
        }
    }

    Ok(())
}

