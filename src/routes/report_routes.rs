use actix_web::web;
use crate::controllers::report_controller::{ 
    daily_sales_report, 
    weekly_sales_report, 
    monthly_sales_report, 
    yearly_sales_report,
    custom_sales_report
};
use crate::middleware::auth_middleware::AuthMiddleware;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/reports")
            .wrap(AuthMiddleware)
            .route("/sales/daily", web::get().to(daily_sales_report))
            .route("/sales/weekly", web::get().to(weekly_sales_report))
            .route("/sales/monthly", web::get().to(monthly_sales_report))
            .route("/sales/yearly", web::get().to(yearly_sales_report))
            .route("/sales/custom", web::get().to(custom_sales_report))
    );
}
