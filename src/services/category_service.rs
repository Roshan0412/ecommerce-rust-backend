use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::models::category::{Category, CreateCategoryRequest, UpdateCategoryRequest};

pub async fn create_category(pool: &PgPool, req: CreateCategoryRequest) -> Result<Category> {
    let rec = sqlx::query_as!(
        Category,
        r#"
        INSERT INTO categories (name)
        VALUES ($1)
        RETURNING id, name, created_at
        "#,
        req.name,
    )
    .fetch_one(pool)
    .await?;

    Ok(rec)
}

pub async fn get_all_categories(pool: &PgPool) -> Result<Vec<Category>> {
    let categories = sqlx::query_as!(
        Category,
        r#"
        SELECT id, name, created_at
        FROM categories
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

pub async fn get_category_by_id(pool: &PgPool, id: Uuid) -> Result<Category> {
    let category = sqlx::query_as!(
        Category,
        r#"
        SELECT id, name, created_at
        FROM categories
        WHERE id = $1
        "#,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok(category)
}

pub async fn update_category(pool: &PgPool, id: Uuid, req: UpdateCategoryRequest) -> Result<Category> {
    let updated = sqlx::query_as!(
        Category,
        r#"
        UPDATE categories SET
            name = COALESCE($1, name)
        WHERE id = $2
        RETURNING id, name, created_at
        "#,
        req.name,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok(updated)
}

pub async fn delete_category(pool: &PgPool, id: Uuid) -> Result<()> {
    sqlx::query!(
        r#"DELETE FROM categories WHERE id = $1"#,
        id
    )
    .execute(pool)
    .await?;

    Ok(())
}
