use askama::Template;

#[derive(Template)]
#[template(path = "base.html")]
pub struct BaseTemplate<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,             // "admin" | "operator" | "viewer" | "guest"
    pub username: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,
    pub username: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginTemplate<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,
    pub username: Option<&'a str>,
}
