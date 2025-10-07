use actix_web::{get, http::header, web, HttpResponse, Responder};
use crate::{state::AppState, templates::*, auth::CurrentUser};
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


#[get("/tab2")]
pub async fn tab2(user: Option<CurrentUser>, _data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    // If not logged in → redirect to /login
    let Some(u) = user else {
        return Ok(HttpResponse::Found()
            .insert_header((header::LOCATION, "/login"))
            .finish());
    };

    // Authenticated → render
    let t = Tab2Template {
        title: "Title",
        is_logged_in: true,
        role: &u.role,                       // "admin" | "operator" | "viewer"
        username: Some(u.username.as_str()),
    };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}

#[get("/tab3")]
pub async fn tab3(user: Option<CurrentUser>, _data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    // If not logged in → redirect to /login
    let Some(u) = user else {
        return Ok(HttpResponse::Found()
            .insert_header((header::LOCATION, "/login"))
            .finish());
    };

    // Authenticated → render
    let t = Tab3Template {
        title: "Title",
        is_logged_in: true,
        role: &u.role,                       // "admin" | "operator" | "viewer"
        username: Some(u.username.as_str()),
    };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}



#[get("/admin")]
pub async fn admin(user: Option<CurrentUser>, _data: web::Data<AppState>) -> actix_web::Result<impl Responder> {
    // If not logged in → redirect to /login
    let Some(u) = user else {
        return Ok(HttpResponse::Found()
            .insert_header((header::LOCATION, "/login"))
            .finish());
    };

    // Authenticated → render
    let t = AdminTemplate {
        title: "Title",
        is_logged_in: true,
        role: &u.role,                       // "admin" | "operator" | "viewer"
        username: Some(u.username.as_str()),
    };
    let body = t.render().map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().content_type("text/html").body(body))
}
