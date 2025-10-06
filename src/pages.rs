use actix_web::{get, http::header, web, HttpResponse, Responder};
use crate::{state::AppState, templates::{IndexTemplate, LoginTemplate}, auth::CurrentUser};
use askama::Template;

#[get("/login")]
pub async fn login_page() -> actix_web::Result<impl Responder> {
    let t = LoginTemplate {
        title: "Login",
        is_logged_in: false,
        role: "guest",
        username: None,
    };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

#[get("/")]
pub async fn index(user: Option<CurrentUser>, _data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    // If not logged in → redirect to /login
    let Some(u) = user else {
        return Ok(HttpResponse::Found()
            .insert_header((header::LOCATION, "/login"))
            .finish());
    };

    // Authenticated → render
    let t = IndexTemplate {
        title: "Title",
        is_logged_in: true,
        role: &u.role,                       // "admin" | "operator" | "viewer"
        username: Some(u.username.as_str()),
    };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}
