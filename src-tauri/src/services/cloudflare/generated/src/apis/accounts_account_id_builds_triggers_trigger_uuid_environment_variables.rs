// API module for path: /accounts/{account_id}/builds/triggers/{trigger_uuid}/environment_variables

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listEnvironmentVariables(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}/environment_variables");
    client.get(&url).send().await?.json().await
}

pub async fn upsertEnvironmentVariables(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}/environment_variables");
    client.patch(&url).send().await?.json().await
}

