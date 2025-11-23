// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/livestreams

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn fetch_all_livestreams(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/livestreams");
    client.get(&url).send().await?.json().await
}

pub async fn post_accounts_account_id_realtime_kit_app_id_livestreams(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/livestreams");
    client.post(&url).send().await?.json().await
}

