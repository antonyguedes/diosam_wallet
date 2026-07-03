use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Asset {
    pub id: i64,
    pub name: String,
    pub unit_value: f64,
}

pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub solana_pubkey: Option<String>,
}

#[derive(Serialize)]
pub struct UserAssetView {
    pub id: i64,
    pub asset_id: i64,
    pub name: String,
    pub amount: f64,
    pub unit_value: f64,
    pub total_value: f64,
}