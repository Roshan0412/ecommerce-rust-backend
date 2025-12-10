use actix_web::{web, HttpResponse};

async fn health_check() -> HttpResponse {
    HttpResponse::Ok().body("E-commerce API is up and running")
}

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/health")
            .route("", web::get().to(health_check))
    );
}
