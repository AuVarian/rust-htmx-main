use actix_web::{get, http::header, web, HttpResponse, Responder};
use crate::{state::AppState, templates::{IndexTemplate, LoginTemplate}, auth::CurrentUser};
use askama::Template;

#[get("/login")]
pub async fn login_page() -> actix_web::Result<impl Responder> {
    let t = LoginTemplate { title: "Login" };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

#[get("/")]
pub async fn index(user: Option<CurrentUser>, data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    // If not logged in → redirect to /login (full navigation)
    if user.is_none() {
        return Ok(HttpResponse::Found()
            .insert_header((header::LOCATION, "/login"))
            .finish());
    }

    // Authenticated → render the app
    let t = IndexTemplate { title: "Title"};
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

