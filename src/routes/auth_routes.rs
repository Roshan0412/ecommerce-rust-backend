use actix_web::web;
use crate::controllers::auth_controller::{login, register, profile};
use crate::middleware::auth_middleware::AuthMiddleware;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/login", web::post().to(login))
            .route("/register", web::post().to(register))
            .service(
                web::scope("/me")
                .wrap(AuthMiddleware)
                .route("", web::get().to(profile))
            )
    );
}
