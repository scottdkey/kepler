// API module for path: /accounts/{account_id}/zt_risk_scoring/{user_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_risk_score_summary_get_for_user(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zt_risk_scoring/{user_id}");
    client.get(&url).send().await?.json().await
}

