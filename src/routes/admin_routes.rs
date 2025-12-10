use actix_web::web;
use crate::controllers::admin_controller::{get_dashboard_data, get_low_stock_alerts};
use crate::middleware::auth_middleware::AuthMiddleware;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .wrap(AuthMiddleware) 
            .route("/dashboard", web::get().to(get_dashboard_data))
            .route("/stock-alerts", web::get().to(get_low_stock_alerts)),
    );
}
