use actix_web::{web, HttpResponse, Error, HttpRequest};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::query::{ProductSearchQuery, ProductFilterQuery};

use crate::models::product::{CreateProductRequest, UpdateProductRequest};
use crate::services::product_service;
use crate::middleware::is_admin::is_admin;

pub async fn create_product(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    payload: web::Json<CreateProductRequest>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match product_service::create_product(&pool, payload.into_inner()).await {
        Ok(product) => Ok(HttpResponse::Created().json(product)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to create product :: Create product error: {:?}", err)))
        }
    }
}

pub async fn get_all_products(
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    match product_service::get_all_products(&pool).await {
        Ok(products) => Ok(HttpResponse::Ok().json(products)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch products :: Fetch all products error: {:?}", err)))
        }
    }
}

pub async fn get_product_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    match product_service::get_product_by_id(&pool, id.into_inner()).await {
        Ok(product) => Ok(HttpResponse::Ok().json(product)),
        Err(err) => {
            Err(actix_web::error::ErrorNotFound(format!("Product not found :: Fetch product by ID error: {:?}", err)))
        }
    }
}

pub async fn update_product(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateProductRequest>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match product_service::update_product(&pool, id.into_inner(), payload.into_inner()).await {
        Ok(updated) => Ok(HttpResponse::Ok().json(updated)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to update product :: Update product error: {:?}", err)))
        }
    }
}

pub async fn delete_product(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match product_service::delete_product(&pool, id.into_inner()).await {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to delete product :: Delete product error: {:?}", err)))
        }
    }
}

// ----

pub async fn restore_product(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match product_service::restore_product(&pool, id.into_inner()).await {
        Ok(_) => Ok(HttpResponse::Ok().body("Product restored successfully.")),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to restore product :: Restore product error: {:?}", err)))
        }
    }
}

pub async fn inactive_products(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match product_service::inactive_products(&pool).await {
        Ok(products) => Ok(HttpResponse::Ok().json(products)),
        Err(err) => Err(actix_web::error::ErrorInternalServerError(format!(
            "Failed to fetch inactive products: {:?}",
            err
        ))),
    }
}

pub async fn search_products(
    query: web::Query<ProductSearchQuery>,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    let keywords: Vec<String> = query
        .query
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    if keywords.is_empty() {
        return Ok(HttpResponse::BadRequest().body("At least one query keyword is required"));
    }

    let products = product_service::search_products_by_keywords(&pool, &keywords).await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(products))
}

pub async fn filter_products(
    pool: web::Data<PgPool>,
    query: web::Query<ProductFilterQuery>,
) -> Result<HttpResponse, Error> {
    match product_service::filter_products(query.into_inner(), &pool).await {
        Ok(products) => Ok(HttpResponse::Ok().json(products)),
        Err(err) => Err(actix_web::error::ErrorInternalServerError(
            format!("Failed to search products :: {:?}", err),
        )),
    }
}