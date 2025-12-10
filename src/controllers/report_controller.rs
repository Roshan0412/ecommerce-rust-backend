use actix_web::{HttpResponse, HttpRequest, Error};
use crate::services::report_service::{
    generate_daily_sales_report,
    generate_weekly_sales_report,
    generate_monthly_sales_report,
    generate_yearly_sales_report,
    generate_custom_sales_report,
};
use crate::middleware::is_admin::is_admin;
use serde::Deserialize;
use chrono::{DateTime, Utc};
use actix_web::web;

pub async fn daily_sales_report(
    req: HttpRequest,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;
    match generate_daily_sales_report().await {
        Ok(report) => Ok(HttpResponse::Ok().json(report)),
        Err(e) => Ok(HttpResponse::InternalServerError().body(format!("Error: {}", e))),
    }
}

pub async fn weekly_sales_report(
    req: HttpRequest,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;
    match generate_weekly_sales_report().await {
        Ok(report) => Ok(HttpResponse::Ok().json(report)),
        Err(e) => Ok(HttpResponse::InternalServerError().body(format!("Error: {}", e))),
    }
}

pub async fn monthly_sales_report(
    req: HttpRequest,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;
    match generate_monthly_sales_report().await {
        Ok(report) => Ok(HttpResponse::Ok().json(report)),
        Err(e) => Ok(HttpResponse::InternalServerError().body(format!("Error: {}", e))),
    }
}

pub async fn yearly_sales_report(
    req: HttpRequest,
) -> Result<HttpResponse, Error> {
    is_admin(req).await?;
    match generate_yearly_sales_report().await {
        Ok(report) => Ok(HttpResponse::Ok().json(report)),
        Err(e) => Ok(HttpResponse::InternalServerError().body(format!("Error: {}", e))),
    }
}

#[derive(Deserialize)]
pub struct DateRangeQuery {
    from: DateTime<Utc>,
    to: DateTime<Utc>,
}

pub async fn custom_sales_report(
    query: web::Query<DateRangeQuery>
) -> Result<HttpResponse, Error> {
    let from = query.from;
    let to = query.to;

    if from > to {
        return Ok(HttpResponse::BadRequest().body("`from` datetime must be before `to` datetime"));
    }

    let report = generate_custom_sales_report(from, to).await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(report))
}