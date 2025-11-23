// API module for path: /accounts/{account_id}/magic/apps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_account_apps_list_apps(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/apps");
    client.get(&url).send().await?.json().await
}

pub async fn magic_account_apps_add_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/apps");
    client.post(&url).send().await?.json().await
}

