// API module for path: /accounts/{account_id}/r2/temp-access-credentials

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_create_temp_access_credentials(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/temp-access-credentials");
    client.post(&url).send().await?.json().await
}

