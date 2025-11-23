// API module for path: /accounts/{account_id}/zt_risk_scoring/behaviors

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_risk_score_behaviors_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/behaviors");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_risk_score_behaviors_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/behaviors");
    client.put(&url).send().await?.json().await
}

