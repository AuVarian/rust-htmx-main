use actix_web::{cookie::SameSite, delete, get, http::header, post, web, Either, HttpResponse, Responder};
use serde::{Deserialize};
use crate::{state::AppState, auth::{CurrentUser, create_token, require_role}};
use crate::db::*;

#[derive(serde::Deserialize)]
pub struct LoginForm { pub username: String, pub password: String }

#[post("/login")]
pub async fn login(
    payload: Either<web::Json<LoginForm>, web::Form<LoginForm>>,
    data: web::Data<AppState>
) -> actix_web::Result<impl Responder> {
    let body = match payload {
        Either::Left(json) => json.into_inner(),
        Either::Right(form) => form.into_inner(),
    };

    let user_opt = get_user(&data.db, &body.username)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    if let Some(user) = user_opt {
        if user.disabled == 0 && verify_password(&body.password, &user.password_hash) {
            let token = create_token(&data.jwt_keys, &user.username, &user.role, data.access_ttl as i64);
            let cookie = actix_web::cookie::Cookie::build("auth_token", token)
                .path("/")
                .http_only(true)
                .same_site(SameSite::Lax)   // good for form POST
                .max_age(time::Duration::seconds(data.access_ttl as i64))
                // .secure(true)             // only if you're on HTTPS
                .finish();

            // 1) For HTMX: instruct a full redirect
            // 2) For non-HTMX: 303 to /
            return Ok(HttpResponse::SeeOther()
                .cookie(cookie)
                .insert_header((header::LOCATION, "/"))
                .insert_header(("HX-Redirect", "/"))
                .finish());
                
        }
    }
    Err(actix_web::error::ErrorUnauthorized("bad credentials"))
}

#[post("/logout")]
pub async fn logout() -> actix_web::Result<impl Responder> {
    let cookie = actix_web::cookie::Cookie::build("auth_token", "")
        .path("/").http_only(true).max_age(time::Duration::seconds(-1)).finish();
    Ok(HttpResponse::Ok().cookie(cookie).insert_header((header::LOCATION, "/")).insert_header(("HX-Redirect", "/login")).finish())
}


#[get("/whoami")]
pub async fn whoami(user: crate::auth::CurrentUser) -> actix_web::Result<impl Responder> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "username": user.username,
        "role": user.role
    })))
}

#[get("/admin/users")]
pub async fn admin_users(user: CurrentUser, data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    require_role(&user, &["admin"])?;
    let users = crate::db::list_users(&data.db).await.map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "users": users })))
}

#[derive(Deserialize)]
pub struct UpsertUser {
    pub username: String,
    pub password: Option<String>,
    pub role: String,
}

#[post("/admin/users")]
pub async fn admin_upsert_user(user: CurrentUser, data: web::Data<AppState>, body: web::Json<UpsertUser>) -> actix_web::Result<impl Responder> {
    require_role(&user, &["admin"])?;
    if let Some(pw) = &body.password {
        if pw.len() < 6 { return Err(actix_web::error::ErrorBadRequest("password too short")); }
    }
    crate::db::upsert_user(&data.db, &body.username, body.password.as_deref(), &body.role)
        .await.map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "ok": true })))
}

#[delete("/admin/users/{username}")]
pub async fn admin_delete_user(user: CurrentUser, data: web::Data<AppState>, path: web::Path<String>) -> actix_web::Result<impl Responder> {
    require_role(&user, &["admin"])?;
    crate::db::delete_user(&data.db, &path.into_inner()).await.map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "ok": true })))
}
