use crate::utils::jwt::decode_jwt;
use actix_service::{Service, Transform, forward_ready};
use actix_web::{
    dev::{ServiceRequest, ServiceResponse},
    Error, HttpMessage
};
use futures_util::future::{LocalBoxFuture, Ready, ready};
use std::sync::Arc;
use crate::utils::jwt::Claims;

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareImpl<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareImpl {
            service: Arc::new(service),
        }))
    }
}

pub struct AuthMiddlewareImpl<S> {
    service: Arc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareImpl<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Arc::clone(&self.service);

        Box::pin(async move {
            let token = req
                .headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|s| s.strip_prefix("Bearer "))
                .map(str::trim);

            match token {
                Some(token) => {
                    match decode_jwt(token) {
                        Ok(token_data) => {
                            req.extensions_mut().insert::<Claims>(token_data.claims);
                            service.call(req).await
                        }
                        Err(_) => Err(actix_web::error::ErrorUnauthorized("Invalid JWT")),
                    }
                }
                None => Err(actix_web::error::ErrorUnauthorized("Missing Authorization Header")),
            }
        })
    }
}
