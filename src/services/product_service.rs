use sqlx::{PgPool, QueryBuilder};
use uuid::Uuid;
use bigdecimal::Zero;
use anyhow::{anyhow, Result};

use crate::models::product::{Product, CreateProductRequest, UpdateProductRequest};
use crate::models::query::ProductFilterQuery;
use crate::services::redis_service::{ cache_all_products, invalidate_product_cache, get_cached_products };

pub async fn create_product(pool: &PgPool, req: CreateProductRequest) -> Result<Product> {

    if req.price.is_zero(){
        return Err(anyhow!("Price must be greater than 0"));
    }

    if req.stock_quantity <= 0 {
        return Err(anyhow!("Stock quantity must be greater than 0"));
    }

    let rec = sqlx::query_as!(
        Product,
        r#"
        INSERT INTO products (name, description, price, stock_quantity, category_id, is_active)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, name, description, price, stock_quantity, category_id, created_at, is_active
        "#,
        req.name,
        req.description,
        req.price,
        req.stock_quantity,
        req.category_id,
        true 
    )
    .fetch_one(pool)
    .await?;

    invalidate_product_cache().await?;

    Ok(rec)
}

pub async fn get_all_products(pool: &PgPool) -> Result<Vec<Product>> {

    if let Some(products) = get_cached_products().await? {
        return Ok(products);
    }

    let products = sqlx::query_as!(
        Product,
        r#"
        SELECT id, name, description, price, stock_quantity, category_id, is_active, created_at
        FROM products 
        WHERE is_active = TRUE
        "#
    )
    .fetch_all(pool)
    .await?;

    cache_all_products(&products).await?;

    Ok(products)
}


pub async fn get_product_by_id(pool: &PgPool, id: Uuid) -> Result<Product> {
    let product = sqlx::query_as!(
        Product,
        r#"
        SELECT id, name, description, price, stock_quantity, category_id, is_active, created_at
        FROM products
        WHERE id = $1
        AND
        is_active = TRUE
        "#,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok(product)
}

pub async fn update_product(pool: &PgPool, id: Uuid, req: UpdateProductRequest) -> Result<Product> {
    
    if let Some(price) = &req.price {
        if price.is_zero() {
            return Err(anyhow!("Price must be greater than 0"));
        }
    }

    if let Some(stock) = req.stock_quantity {
        if stock <= 0 {
            return Err(anyhow!("Stock quantity must be greater than 0"));
        }
    }

    let updated = sqlx::query_as!(
        Product,
        r#"
        UPDATE products SET
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            price = COALESCE($3, price),
            stock_quantity = COALESCE($4, stock_quantity),
            category_id = COALESCE($5, category_id),
            is_active = COALESCE($6, is_active)
        WHERE id = $7 AND is_active = TRUE
        RETURNING id, name, description, price, stock_quantity, category_id, created_at, is_active
        "#,
        req.name,
        req.description,
        req.price,
        req.stock_quantity,
        req.category_id,
        req.is_active, 
        id
    )
    .fetch_one(pool)
    .await?;

    invalidate_product_cache().await?;

    Ok(updated)
}

pub async fn delete_product(pool: &PgPool, id: Uuid) -> Result<()> {
    let result = sqlx::query!(
        r#"
        UPDATE products
        SET is_active = false
        WHERE id = $1 AND is_active = true
        "#,
        id
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(anyhow!("Product not found or already inactive"));
    }

    invalidate_product_cache().await?;

    Ok(())
}

pub async fn inactive_products(pool: &PgPool) -> Result<Vec<Product>> {
    let products = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE is_active = false")
        .fetch_all(pool)
        .await?;

    Ok(products)
}

// ---

pub async fn restore_product(pool: &PgPool, id: Uuid) -> Result<()> {
    let result = sqlx::query!(
        r#"
        UPDATE products
        SET is_active = true
        WHERE id = $1 AND is_active = false
        "#,
        id
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(anyhow!("Product not found or already in system."));
    }

    invalidate_product_cache().await?;

    Ok(())
}

pub async fn search_products_by_keywords(pool: &PgPool, keywords: &[String]) -> Result<Vec<Product>> {
    let mut conditions = Vec::new();
    let mut params = Vec::new();

    for (i, kw) in keywords.iter().enumerate() {
        let param = format!("%{}%", kw);
        conditions.push(format!("(name ILIKE ${} OR description ILIKE ${})", i * 2 + 1, i * 2 + 2));
        params.push(param.clone());
        params.push(param);
    }

    let sql = format!(
        "SELECT id, name, description, price, stock_quantity, category_id, is_active, created_at
         FROM products
         WHERE is_active = TRUE AND ({})",
        conditions.join(" OR ")
    );

    let mut query = sqlx::query_as::<_, Product>(&sql);
    for param in params {
        query = query.bind(param);
    }

    let products = query.fetch_all(pool).await?;
    Ok(products)
}

pub async fn filter_products(query: ProductFilterQuery, pool: &PgPool) -> Result<Vec<Product>> {
    let mut builder = QueryBuilder::new("SELECT * FROM products WHERE 1=1");

    if let Some(category_id) = query.category_id {
        builder.push(" AND category_id = ").push_bind(category_id);
    }

    if let Some(min_price) = query.min_price {
        builder.push(" AND price >= ").push_bind(min_price);
    }

    if let Some(max_price) = query.max_price {
        builder.push(" AND price <= ").push_bind(max_price);
    }

    if let Some(in_stock) = query.in_stock {
        builder.push(" AND stock_quantity ");
        if in_stock {
            builder.push(" > 0 ");
        } else {
            builder.push(" = 0 ");
        }
    }

    if let Some(keyword) = &query.keyword {
        let like_pattern = format!("%{}%", keyword.to_lowercase());
        builder
            .push(" AND (LOWER(name) LIKE ")
            .push_bind(like_pattern.clone())  
            .push(" OR LOWER(description) LIKE ")
            .push_bind(like_pattern)          
            .push(")");
    }

    let query = builder.build_query_as::<Product>();

    let result = query.fetch_all(pool).await?;
    Ok(result)
}
