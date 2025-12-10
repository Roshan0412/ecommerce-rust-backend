use actix_web::web;
use crate::controllers::product_controller::{
    create_product, 
    delete_product, 
    get_all_products, 
    get_product_by_id, 
    update_product,
    search_products,
    filter_products,
    restore_product,
    inactive_products
};
use crate::middleware::auth_middleware::AuthMiddleware;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/products")
        .route("/search", web::get().to(search_products))
        .route("/filter", web::get().to(filter_products))
        .route("", web::get().to(get_all_products))
        .route("/{id}", web::get().to(get_product_by_id))
            .service(
                web::scope("")
                .wrap(AuthMiddleware)
            .route("", web::post().to(create_product))
            .route("/{id}", web::put().to(update_product))
            .route("/{id}", web::delete().to(delete_product))
            .route("/{id}/restore", web::post().to(restore_product))
            .route("/inactive", web::get().to(inactive_products))
            )
    );
}
