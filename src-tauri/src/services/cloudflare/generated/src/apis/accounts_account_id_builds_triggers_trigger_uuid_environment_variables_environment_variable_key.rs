// API module for path: /accounts/{account_id}/builds/triggers/{trigger_uuid}/environment_variables/{environment_variable_key}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn deleteEnvironmentVariable(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}/environment_variables/{environment_variable_key}");
    client.delete(&url).send().await?.json().await
}

