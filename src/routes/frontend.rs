use askama::Template;
use axum::Form;
use axum::{Router, response::Html, routing::get};
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde::Deserialize;

use crate::auth::user::{UnauthenticatedUser, User};

use crate::app::AppState;
use crate::error::AppError;
use crate::repository::Repository;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

async fn login(repository: Repository, jar: CookieJar, Form(request): Form<LoginForm>) -> Result<impl IntoResponse, AppError> {
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = match unauth_user.authenticate(&repository).await {
        Ok(user) => user,
        Err(AppError::UserNotFound) => unauth_user.register(&repository).await?,
        Err(other_err) => return Err(other_err),
    };

    let token = user.auth_token()?;

    let cookie = Cookie::build(("token", token)).http_only(true);

    Ok((jar.add(cookie) ,Redirect::to("/").into_response()))
    
}

async fn index(maybe_user: Option<User>) -> Result<Response, AppError>{
    match maybe_user {
        Some(user) => Ok(Html(format!("Hello, {}!", user.username())).into_response()),
        None => Ok(Redirect::to("/login").into_response())
    }
}