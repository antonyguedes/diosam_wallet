mod app;

pub mod auth;
pub mod error;
pub mod models;
pub mod routes;
pub mod repository;
pub mod solana;

use crate::app::App;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    dotenvy::dotenv()?;
    App::start().await
}

