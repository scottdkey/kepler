// API module for path: /accounts/{account_id}/magic/cloud/providers/{provider_id}/initial_setup

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn providers_initial_setup(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers/{provider_id}/initial_setup");
    client.get(&url).send().await?.json().await
}

