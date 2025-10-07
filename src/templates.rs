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


#[derive(Template)]
#[template(path = "tab2.html")]
pub struct Tab2Template<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,
    pub username: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "tab3.html")]
pub struct Tab3Template<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,
    pub username: Option<&'a str>,
}


#[derive(Template)]
#[template(path = "admin.html")]
pub struct AdminTemplate<'a> {
    pub title: &'a str,
    pub is_logged_in: bool,
    pub role: &'a str,
    pub username: Option<&'a str>,
}