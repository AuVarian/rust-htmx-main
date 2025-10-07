use crate::auth::JwtKeys;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub jwt_keys: JwtKeys,
    pub access_ttl: u64,
    
}
