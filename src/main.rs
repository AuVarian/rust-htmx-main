mod models;
mod db;
mod auth;
mod templates;
mod state;
mod handlers;
mod pages;

use actix_web::{web, App, HttpServer};
use actix_files::Files;
use std::{env, time::Duration};
use sqlx::sqlite::SqlitePoolOptions;
use tracing_subscriber::EnvFilter;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // logging
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .try_init();

    // env/config
    let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data/app.db".into());
    let jwt_secret = env::var("FEVA_JWT_SECRET").unwrap_or_else(|_| "Il0v3Ch0co14te".into());
    //let poll_interval: u64 = env::var("FEVA_POLL_INTERVAL").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let access_ttl: u64 = env::var("FEVA_ACCESS_TTL").ok().and_then(|s| s.parse().ok()).unwrap_or(8*60*60);

    // DB
    let pool = SqlitePoolOptions::new().max_connections(5).connect(&db_url).await
        .expect("db");
    db::init_db(&pool).await.expect("init db");


    // Registry
    let jwt_keys = auth::JwtKeys::from_secret(jwt_secret.as_bytes());

    let state = state::AppState { db: pool.clone(), jwt_keys, access_ttl };

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(actix_cors::Cors::permissive())
            .service(Files::new("/static", "./static").prefer_utf8(true))
            .service(handlers::login)
            .service(handlers::logout)
            .service(handlers::whoami)
            .service(handlers::admin_users)
            .service(handlers::admin_upsert_user)
            .service(handlers::admin_delete_user)
            .service(pages::login_page)
            .service(pages::index)
    })
    .bind(("0.0.0.0", 8080))?
    .workers(4)
    .run()
    .await
}
