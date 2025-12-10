use actix_web::{web, HttpResponse, Error, HttpRequest, HttpMessage};
use uuid::Uuid;
use sqlx::PgPool;

use crate::models::order::{UpdateOrderStatusRequest, CreateOrderInput};
use crate::services::order_service;
use crate::middleware::is_admin::is_admin;
use crate::utils::jwt::Claims;

pub async fn create_order(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    payload: web::Json<CreateOrderInput>,
) -> Result<HttpResponse, Error> {

    let extensions = req.extensions();

    let claims = match extensions.get::<Claims>() {
        Some(c) => c,
        None => return Ok(HttpResponse::Unauthorized().body("Unauthorized")),
    };

    let user_id = claims.sub.clone();

    let items = payload.into_inner().items;

    match order_service::create_order(&pool, user_id, items).await {
        Ok((order, items)) => Ok(HttpResponse::Created().json((order, items))),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to create order: {}", err)))
        }
    }
}

pub async fn get_user_orders(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    let extensions = req.extensions();
    let claims = extensions
        .get::<Claims>()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Unauthorized"))?;

    let user_id = claims.sub;

    match order_service::get_user_orders(&pool, user_id).await {
        Ok(orders) => Ok(HttpResponse::Ok().json(orders)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch orders :: tog= get user orders :: {:?}", err)))
        }
    }
}

pub async fn get_user_order_by_id(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    order_id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    let extensions = req.extensions();
    let claims = extensions
        .get::<Claims>()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Unauthorized"))?;

    let user_id = claims.sub;

    match order_service::get_user_order_with_items(&pool, user_id, order_id.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(data)),
        Err(_) => Err(actix_web::error::ErrorNotFound("Order not found")),
    }
}

pub async fn cancel_order(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    order_id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    let extensions = req.extensions();
    let claims = extensions
        .get::<Claims>()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Unauthorized"))?;

    let user_id = claims.sub;

    match order_service::cancel_order(&pool, user_id, order_id.into_inner()).await {
        Ok(order) => Ok(HttpResponse::Ok().json(order)),
        Err(_) => Err(actix_web::error::ErrorBadRequest("Cannot cancel this order")),
    }
}

pub async fn get_all_orders(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;

    match order_service::get_all_orders(&pool).await {
        Ok(orders) => Ok(HttpResponse::Ok().json(orders)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch orders :: Admin get all orders error: {:?}", err)))
        }
    }
}

pub async fn get_orders_by_user_id(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    user_id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;

    match order_service::get_orders_by_user(&pool, user_id.into_inner()).await {
        Ok(orders) => Ok(HttpResponse::Ok().json(orders)),
        Err(err) => {
            Err(actix_web::error::ErrorInternalServerError(format!("Failed to fetch orders :: Admin fetch user orders error: {:?}", err)))
        }
    }
}

pub async fn get_order_by_id_admin(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    order_id: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;

    match order_service::get_order_with_items(&pool, order_id.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(data)),
        Err(_) => Err(actix_web::error::ErrorNotFound("Order not found")),
    }
}

pub async fn update_order_status(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    order_id: web::Path<Uuid>,
    payload: web::Json<UpdateOrderStatusRequest>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;

    match order_service::update_order_status(&pool, order_id.into_inner(), payload.status.clone()).await {
        Ok(order) => Ok(HttpResponse::Ok().json(order)),
        Err(_) => Err(actix_web::error::ErrorBadRequest("Cannot update status")),
    }
}
