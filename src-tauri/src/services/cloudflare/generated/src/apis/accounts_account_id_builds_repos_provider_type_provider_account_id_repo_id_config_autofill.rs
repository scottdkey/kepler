// API module for path: /accounts/{account_id}/builds/repos/{provider_type}/{provider_account_id}/{repo_id}/config_autofill

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getWorkerConfigAutofill(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/repos/{provider_type}/{provider_account_id}/{repo_id}/config_autofill");
    client.get(&url).send().await?.json().await
}

