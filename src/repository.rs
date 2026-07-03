use axum::extract::FromRequestParts;
use std::convert::Infallible;
use sqlx::PgPool;


use crate::app::AppState;
use crate::models::{Asset, UserRecord, UserAssetView};

pub struct Repository {
    db: PgPool
}

impl Repository {
    pub async fn list_assets(&self) -> sqlx::Result<Vec<Asset>> {
        sqlx::query_as!(
            Asset,
            "SELECT id, name, unit_value FROM assets"
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn get_asset(&self, id: i64) -> sqlx::Result<Option<Asset>> {
        sqlx::query_as!(
            Asset,
            "SELECT id, name, unit_value FROM assets WHERE id = $1",
            id
        )
        .fetch_optional(&self.db)
        .await
    }

    pub async fn create_asset(&self, name: String, unit_value: f64) -> sqlx::Result<Asset> {
        sqlx::query_as!(
            Asset,
            "INSERT INTO assets (name, unit_value) VALUES ($1, $2) RETURNING id, name, unit_value",
            name,
            unit_value
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn update_asset(&self, asset_id: i64, name: Option<String>, unit_value: Option<f64>) -> sqlx::Result<Option<Asset>> {
        sqlx::query_as!(
            Asset,
            "UPDATE assets SET name = COALESCE($2, name), unit_value = COALESCE($3, unit_value) WHERE id = $1 RETURNING id, name, unit_value",
            asset_id,
            name,
            unit_value,
        )
        .fetch_optional(&self.db)
        .await
    }

    pub async fn add_user(&self, username: &str, password_hash: &str) -> sqlx::Result<UserRecord> {
        sqlx::query_as!(
            UserRecord,
            "INSERT INTO users (username, password_hash) VALUES ($1, $2) RETURNING id, username, password_hash, solana_pubkey",
            username,
            password_hash,
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn get_user_by_name(&self, username: &str) -> sqlx::Result<Option<UserRecord>> {
        sqlx::query_as!(
            UserRecord,
            "SELECT id, username, password_hash, solana_pubkey FROM users WHERE username = $1",
            username,
        )
        .fetch_optional(&self.db)
        .await
    }
    pub async fn update_user_solana_pubkey(&self, user_id: i64, pubkey: &str) -> sqlx::Result<()> {
        sqlx::query!(
            "UPDATE users SET solana_pubkey = $2 WHERE id = $1",
            user_id,
            pubkey
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn get_user_assets(&self, user_id: i64) -> sqlx::Result<Vec<UserAssetView>> {
        sqlx::query_as!(
            UserAssetView,
            "SELECT ua.id, ua.asset_id, a.name, ua.amount, a.unit_value, (ua.amount * a.unit_value) as \"total_value!\"
             FROM user_assets ua
             JOIN assets a ON ua.asset_id = a.id
             WHERE ua.user_id = $1",
            user_id
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn add_user_asset(&self, user_id: i64, asset_id: i64, amount: f64) -> sqlx::Result<()> {
        sqlx::query!(
            "INSERT INTO user_assets (user_id, asset_id, amount) VALUES ($1, $2, $3)
             ON CONFLICT (user_id, asset_id) DO UPDATE SET amount = user_assets.amount + $3",
            user_id,
            asset_id,
            amount
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }
}

impl FromRequestParts<AppState> for Repository {
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut axum::http::request::Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Ok(Self {
            db: state.db.clone()
        })
    }
}

#[cfg(test)]
impl From<PgPool> for Repository {
    fn from(db: PgPool) -> Self {
        Self {
            db
        }
    }
}