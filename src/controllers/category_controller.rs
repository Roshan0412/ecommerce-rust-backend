use actix_web::{web, HttpRequest, HttpResponse, Error};
use uuid::Uuid;
use sqlx::PgPool;

use crate::models::category::{CreateCategoryRequest, UpdateCategoryRequest};
use crate::services::category_service;
use crate::middleware::is_admin::is_admin; 

pub async fn create_category(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    json: web::Json<CreateCategoryRequest>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match category_service::create_category(&pool, json.into_inner()).await {
        Ok(category) => Ok(HttpResponse::Created().json(category)),
        Err(e) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to create category :: {}", e)))
        }
    }
}

pub async fn get_all_categories(
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    match category_service::get_all_categories(&pool).await {
        Ok(categories) => Ok(HttpResponse::Ok().json(categories)),
        Err(e) => {
            
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch categories :: {}", e)))
        }
    }
}

pub async fn get_category_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    match category_service::get_category_by_id(&pool, id.into_inner()).await {
        Ok(category) => Ok(HttpResponse::Ok().json(category)),
        Err(e) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch category :: {}", e)))
        }
    }
}

pub async fn update_category(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    json: web::Json<UpdateCategoryRequest>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match category_service::update_category(&pool, id.into_inner(), json.into_inner()).await {
        Ok(updated) => Ok(HttpResponse::Ok().json(updated)),
        Err(e) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to update category :: {}", e)))
        }
    }
}

pub async fn delete_category(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    is_admin(req.clone()).await?;

    match category_service::delete_category(&pool, id.into_inner()).await {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(e) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to delete category :: {}", e)))
        }
    }
}
