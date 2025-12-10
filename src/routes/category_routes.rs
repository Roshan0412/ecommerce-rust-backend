use actix_web::web;
use crate::controllers::category_controller::{
    create_category, 
    delete_category, 
    get_all_categories, 
    get_category_by_id, 
    update_category,
};
use crate::middleware::auth_middleware::AuthMiddleware;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/categories")
            .wrap(AuthMiddleware)
            .route("", web::post().to(create_category))
            .route("", web::get().to(get_all_categories))
            .route("/{id}", web::get().to(get_category_by_id))
            .route("/{id}", web::put().to(update_category))
            .route("/{id}", web::delete().to(delete_category))
    );
}
