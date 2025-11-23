// API module for path: /accounts/{account_id}/builds/workers/{external_script_id}/builds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listBuildsByScript(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/workers/{external_script_id}/builds");
    client.get(&url).send().await?.json().await
}

