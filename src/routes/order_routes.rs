use actix_web::web;
use crate::{controllers::order_controller::{
    cancel_order, create_order, get_all_orders, get_order_by_id_admin, get_orders_by_user_id, get_user_order_by_id, get_user_orders, update_order_status
}, middleware::auth_middleware::AuthMiddleware};

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/orders")
            .wrap(AuthMiddleware)
            .route("", web::post().to(create_order))                      
            .route("/user", web::get().to(get_user_orders))              
            .route("/user/{id}", web::get().to(get_user_order_by_id))    
            .route("/user/{id}/cancel", web::put().to(cancel_order))     

            .route("", web::get().to(get_all_orders))                    
            .route("/admin/user/{user_id}", web::get().to(get_orders_by_user_id)) 
            .route("/admin/{id}", web::get().to(get_order_by_id_admin)) 
            .route("/admin/{id}/status", web::put().to(update_order_status))
    );
}
