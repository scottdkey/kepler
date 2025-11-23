// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/livestreams/{livestream_id}/disable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn disable_livestream(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/livestreams/{livestream_id}/disable");
    client.put(&url).send().await?.json().await
}

