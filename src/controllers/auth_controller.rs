use actix_web::{web, HttpResponse, Responder, HttpRequest, HttpMessage};
use sqlx::PgPool;
use serde::Deserialize;

use crate::models::user::{CreateUserRequest, UserResponse};
use crate::services::auth_service;
use crate::utils::jwt::Claims;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

pub async fn register(
    db_pool: web::Data<PgPool>,
    payload: web::Json<CreateUserRequest>,
) -> impl Responder {
    match auth_service::register_user(&db_pool, payload.into_inner()).await {
        Ok(user) => HttpResponse::Created().json(UserResponse::from(user)),
        Err(e) => HttpResponse::BadRequest().body(format!("Registration failed: {}", e)),
    }
}

pub async fn login(
    db_pool: web::Data<PgPool>,
    payload: web::Json<LoginRequest>,
) -> impl Responder {
    match auth_service::login_user(&db_pool, payload.email.clone(), payload.password.clone()).await {
        Ok(token) => HttpResponse::Ok().json(serde_json::json!({ "token": token })),
        Err(e) => HttpResponse::Unauthorized().body(format!("Login failed: {}", e)),
    }
}

pub async fn profile(
    req: HttpRequest,
    pool: web::Data<PgPool>
) -> impl Responder {
    let extension = req.extensions();
    let claims = extension.get::<Claims>()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing claims"))?;

    let user_id = claims.sub;

    match auth_service::user_profile(&pool, user_id).await {
        Ok(user) => Ok(HttpResponse::Ok().json(user)),
        Err(e) => Err(actix_web::error::ErrorInternalServerError(format!("Profile fetch error: {:?}", e)))
    }
}