// API module for path: /accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/content

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_environment_get_script_content(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/content");
    client.get(&url).send().await?.json().await
}

pub async fn worker_environment_put_script_content(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/content");
    client.put(&url).send().await?.json().await
}

