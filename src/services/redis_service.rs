use anyhow::Result;
use deadpool_redis::redis::AsyncCommands;
use crate::utils::redis::get_redis_conn;
use crate::models::product::Product;
use serde_json;

const CACHE_KEY_ALL_PRODUCTS: &str = "products:all";
const CACHE_TTL: u64 = 120;

pub async fn get_cached_products() -> Result<Option<Vec<Product>>> {
    let mut conn = get_redis_conn().await?;

    match conn.get::<&str, String>(CACHE_KEY_ALL_PRODUCTS).await {
        Ok(cached_data) => {
            let products = serde_json::from_str::<Vec<Product>>(&cached_data)?;
            Ok(Some(products))
        }
        Err(_) => Ok(None),
    }
}

pub async fn cache_all_products(products: &[Product]) -> Result<()> {
    let mut conn = get_redis_conn().await?;
    let serialized = serde_json::to_string(products)?;
    let _: () = conn.set_ex(CACHE_KEY_ALL_PRODUCTS, serialized, CACHE_TTL).await?;
    Ok(())
}

pub async fn invalidate_product_cache() -> Result<()> {
    let mut conn = get_redis_conn().await?;
    let _: () = conn.del(CACHE_KEY_ALL_PRODUCTS).await?;
    Ok(())
}