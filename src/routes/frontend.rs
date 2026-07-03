use askama::Template;
use axum::Form;
use axum::{Router, response::Html, routing::get};
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde::Deserialize;

use crate::auth::user::{UnauthenticatedUser, User};
use crate::models::{Asset, UserAssetView};
use crate::solana::{get_sancoin_balance, get_sol_balance, mint_sancoin, transfer_sol};

use crate::app::AppState;
use crate::error::AppError;
use crate::repository::Repository;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/wallet", axum::routing::post(save_wallet))
        .route("/assets", axum::routing::post(save_user_asset))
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

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage {
    user_name: String,
    solana_pubkey: Option<String>,
    solana_balance: f64,
    sancoin_balance: f64,
    assets: Vec<UserAssetView>,
    total_value: f64,
    available_assets: Vec<Asset>,
}

async fn index(repository: Repository, maybe_user: Option<User>) -> Result<Response, AppError> {
    let user = match maybe_user {
        Some(u) => u,
        None => return Ok(Redirect::to("/login").into_response()),
    };

    let user_record = repository.get_user_by_name(user.username()).await?.unwrap();
    let assets = repository.get_user_assets(user.id()).await?;
    let available_assets = repository.list_assets().await?;

    let mut solana_balance = 0.0;
    let mut sancoin_balance = 0.0;
    if let Some(pubkey) = &user_record.solana_pubkey {
        solana_balance = get_sol_balance(pubkey).await.unwrap_or(0.0);
        sancoin_balance = get_sancoin_balance(pubkey).await.unwrap_or(0.0);
    }

    let mut total_value = 0.0;
    for asset in &assets {
        total_value += asset.total_value;
    }
    total_value += solana_balance * 150.0; 
    total_value += sancoin_balance * 10.0;

    let page = DashboardPage {
        user_name: user_record.username,
        solana_pubkey: user_record.solana_pubkey,
        solana_balance,
        sancoin_balance,
        assets,
        total_value,
        available_assets,
    };

    Ok(Html(page.render()?).into_response())
}

#[derive(Deserialize)]
struct WalletForm {
    pubkey: String,
}

async fn save_wallet(repository: Repository, user: User, Form(request): Form<WalletForm>) -> Result<Response, AppError> {
    repository.update_user_solana_pubkey(user.id(), &request.pubkey).await?;
    Ok(Redirect::to("/").into_response())
}

#[derive(Deserialize)]
struct UserAssetForm {
    asset_id: i64,
    amount: f64,
}

async fn save_user_asset(repository: Repository, user: User, Form(request): Form<UserAssetForm>) -> Result<Response, AppError> {
    let user_record = repository.get_user_by_name(user.username()).await?.unwrap();
    
    let pubkey = match user_record.solana_pubkey {
        Some(pk) => pk,
        None => return Err(AppError::Database(sqlx::Error::Protocol("Vincule sua carteira Solana primeiro".into()))),
    };

    let asset = repository.get_asset(request.asset_id).await?.ok_or_else(|| AppError::Database(sqlx::Error::Protocol("Asset not found".into())))?;

    if asset.name == "Solana" {
        transfer_sol(&pubkey, request.amount).await?;
    } else {
        mint_sancoin(&pubkey, request.amount).await?;
    }

    repository.add_user_asset(user.id(), request.asset_id, request.amount).await?;

    Ok(Redirect::to("/").into_response())
}
