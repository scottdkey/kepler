// API module for path: /accounts/{account_id}/sso_connectors/{sso_connector_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_sso_connector(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors/{sso_connector_id}");
    client.get(&url).send().await?.json().await
}

pub async fn delete_sso_connector(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors/{sso_connector_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn update_sso_connector_state(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors/{sso_connector_id}");
    client.patch(&url).send().await?.json().await
}

