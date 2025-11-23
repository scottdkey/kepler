// API module for path: /accounts/{account_id}/magic/apps/{account_app_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_account_apps_update_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/apps/{account_app_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_account_apps_delete_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/apps/{account_app_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_account_apps_patch_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/apps/{account_app_id}");
    client.patch(&url).send().await?.json().await
}

