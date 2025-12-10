use actix_web::web::{ServiceConfig};

pub mod health_check;
pub mod auth_routes;
pub mod category_routes;
pub mod product_routes;
pub mod order_routes;
pub mod report_routes;
pub mod admin_routes;

pub fn init_routes(cfg: &mut ServiceConfig) {
    health_check::init(cfg);
    auth_routes::init(cfg);
    category_routes::init(cfg);
    product_routes::init(cfg);
    order_routes::init(cfg);
    report_routes::init(cfg);
    admin_routes::init(cfg);
}
