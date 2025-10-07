use actix_web::{dev::Payload, error::ErrorUnauthorized, web, FromRequest, HttpMessage, HttpRequest};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey, Algorithm};
use serde::{Serialize, Deserialize};
use std::{future::{ready, Ready}, time::Duration};
use time::{OffsetDateTime, Duration as TimeDuration};
use crate::models::Role;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: i64,
}

#[derive(Clone)]
pub struct JwtKeys {
    pub enc: EncodingKey,
    pub dec: DecodingKey,
}

impl JwtKeys {
    pub fn from_secret(secret: &[u8]) -> Self {
        Self {
            enc: EncodingKey::from_secret(secret),
            dec: DecodingKey::from_secret(secret),
        }
    }
}

pub fn create_token(keys: &JwtKeys, username: &str, role: &str, ttl_seconds: i64) -> String {
    let exp = OffsetDateTime::now_utc() + TimeDuration::seconds(ttl_seconds);
    let claims = Claims{ sub: username.to_string(), role: role.to_string(), exp: exp.unix_timestamp() };
    encode(&Header::new(Algorithm::HS256), &claims, &keys.enc).expect("jwt")
}

#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub username: String,
    pub role: String,
}


impl FromRequest for CurrentUser {
    type Error = actix_web::Error;
    type Future = std::future::Ready<Result<Self, actix_web::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        // ✅ fetch Data<AppState>, not the raw AppState
        let keys = req
            .app_data::<web::Data<crate::state::AppState>>()
            .map(|d| d.jwt_keys.clone());

        let keys = match keys {
            Some(k) => k,
            None => return std::future::ready(Err(ErrorUnauthorized("missing app state"))),
        };

        // Try Authorization: Bearer ... then cookie auth_token
        let mut token_opt = None;
        if let Some(hv) = req.headers().get("Authorization") {
            if let Ok(s) = hv.to_str() {
                if let Some(t) = s.strip_prefix("Bearer ") { token_opt = Some(t.to_string()); }
            }
        }
        if token_opt.is_none() {
            if let Some(cookie) = req.cookie("auth_token") {
                token_opt = Some(cookie.value().to_string());
            }
        }

        let token = match token_opt {
            Some(t) => t,
            None => return std::future::ready(Err(ErrorUnauthorized("no token"))),
        };
        
        let data = jsonwebtoken::decode::<crate::auth::Claims>(
            &token,
            &keys.dec,
            &jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256)
        );

        match data {
            Ok(d) => std::future::ready(Ok(CurrentUser { username: d.claims.sub, role: d.claims.role })),
            Err(_) => std::future::ready(Err(ErrorUnauthorized("bad token"))),
        }
    }
}

// Simple role guard helper
pub fn require_role(user: &CurrentUser, allowed: &[&str]) -> Result<(), actix_web::Error> {
    if allowed.is_empty() { return Ok(()); }
    if allowed.iter().any(|r| *r == user.role) {
        Ok(())
    } else {
        Err(ErrorUnauthorized("insufficient role"))
    }
}
