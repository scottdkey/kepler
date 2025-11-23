// API module for path: /accounts/{account_id}/access/apps/{app_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_applications_get_an_access_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}");
    client.get(&url).send().await?.json().await
}

pub async fn access_applications_update_an_access_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}");
    client.put(&url).send().await?.json().await
}

pub async fn access_applications_delete_an_access_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}");
    client.delete(&url).send().await?.json().await
}

