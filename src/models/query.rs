use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ProductSearchQuery {
    pub query: String,
}

#[derive(Deserialize)]
pub struct ProductFilterQuery {
    pub category_id: Option<Uuid>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub in_stock: Option<bool>,
    pub keyword: Option<String>,
}
