use actix_web::{HttpRequest, Error as ActixError, error::ErrorUnauthorized};
use crate::utils::jwt::{decode_jwt, Claims};

pub async fn is_admin(req: HttpRequest) -> Result<(), ActixError> {
    if let Some(auth_header) = req.headers().get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = &auth_str[7..];
                if let Ok(token_data) = decode_jwt(token) {
                    let claims: &Claims = &token_data.claims;
                    if claims.role == "admin" {
                        return Ok(());
                    }
                }
            }
        }
    }

    Err(ErrorUnauthorized("Admin access required"))
}
