use actix_web::{web, HttpRequest, HttpResponse, Error};
use sqlx::PgPool;
use crate::services::admin_service::{fetch_dashboard_data, fetch_low_stock_alerts};
use crate::middleware::is_admin::is_admin;

pub async fn get_dashboard_data(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;
    
    match fetch_dashboard_data(&pool).await {
        Ok(dashboard) => Ok(HttpResponse::Ok().json(dashboard)),
        Err(e) => {
            eprintln!("Dashboard fetch error: {:?}", e);
            Ok(HttpResponse::InternalServerError().body("Failed to fetch dashboard data"))
        }
    }
}

pub async fn get_low_stock_alerts(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;

    match fetch_low_stock_alerts(&pool).await {
        Ok(alerts) => Ok(HttpResponse::Ok().json(alerts)),
        Err(e) => {
            eprintln!("Low stock fetch error: {:?}", e);
            Ok(HttpResponse::InternalServerError().body("Failed to fetch low stock alerts"))
        }
    }
}
