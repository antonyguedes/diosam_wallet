use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Serialize)]
struct RpcRequest {
    jsonrpc: String,
    id: u32,
    method: String,
    params: Vec<String>,
}

#[derive(Deserialize, Debug)]
struct RpcResponse {
    jsonrpc: String,
    result: Option<RpcResult>,
    error: Option<RpcError>,
}

#[derive(Deserialize, Debug)]
struct RpcResult {
    context: RpcContext,
    value: u64,
}

#[derive(Deserialize, Debug)]
struct RpcContext {
    slot: u64,
}

#[derive(Deserialize, Debug)]
struct RpcError {
    code: i32,
    message: String,
}

fn cmd_err(msg: impl std::fmt::Display) -> AppError {
    AppError::Database(sqlx::Error::Protocol(msg.to_string()))
}

pub async fn get_sol_balance(pubkey: &str) -> Result<f64, AppError> {
    let client = reqwest::Client::new();
    let request_body = RpcRequest {
        jsonrpc: "2.0".to_string(),
        id: 1,
        method: "getBalance".to_string(),
        params: vec![pubkey.to_string()],
    };

    let response = client
        .post("http://127.0.0.1:8899")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| cmd_err(format!("RPC connection error: {}", e)))?;

    let rpc_response: RpcResponse = response
        .json()
        .await
        .map_err(|e| cmd_err(format!("RPC json error: {}", e)))?;

    if let Some(err) = rpc_response.error {
        return Err(cmd_err(format!("RPC error: {}", err.message)));
    }

    if let Some(res) = rpc_response.result {
        return Ok(res.value as f64 / 1_000_000_000.0);
    }

    Ok(0.0)
}

pub async fn get_sancoin_balance(pubkey: &str) -> Result<f64, AppError> {
    let token_address = std::env::var("SAN_TOKEN_ADDRESS").unwrap_or_default();
    if token_address.is_empty() {
        return Ok(0.0);
    }

    let output = tokio::process::Command::new("spl-token")
        .arg("balance")
        .arg(&token_address)
        .arg("--owner")
        .arg(pubkey)
        .output()
        .await
        .map_err(|e| cmd_err(format!("spl-token error: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() {
        if let Ok(balance) = stdout.parse::<f64>() {
            return Ok(balance);
        }
    }
    Ok(0.0)
}

pub async fn mint_sancoin(pubkey: &str, amount: f64) -> Result<(), AppError> {
    let token_address = std::env::var("SAN_TOKEN_ADDRESS").unwrap_or_default();
    if token_address.is_empty() {
        return Ok(());
    }

    let _ = tokio::process::Command::new("spl-token")
        .arg("create-account")
        .arg(&token_address)
        .arg("--owner")
        .arg(pubkey)
        .arg("--fee-payer")
        .arg("platform.json")
        .output()
        .await;

    let output = tokio::process::Command::new("spl-token")
        .arg("mint")
        .arg(&token_address)
        .arg(amount.to_string())
        .arg("--recipient-owner")
        .arg(pubkey)
        .arg("--fee-payer")
        .arg("platform.json")
        .arg("--mint-authority")
        .arg("platform.json")
        .output()
        .await
        .map_err(|e| cmd_err(format!("spl-token error: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(cmd_err(format!("Mint error: {}", stderr)));
    }
    Ok(())
}

pub async fn transfer_sol(pubkey: &str, amount: f64) -> Result<(), AppError> {
    let output = tokio::process::Command::new("solana")
        .arg("transfer")
        .arg(pubkey)
        .arg(amount.to_string())
        .arg("--keypair")
        .arg("platform.json")
        .arg("--url")
        .arg("localhost")
        .arg("--allow-unfunded-recipient")
        .output()
        .await
        .map_err(|e| cmd_err(format!("solana error: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(cmd_err(format!("Transfer error: {}", stderr)));
    }
    Ok(())
}
