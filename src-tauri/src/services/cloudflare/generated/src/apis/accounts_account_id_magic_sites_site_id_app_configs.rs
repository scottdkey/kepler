// API module for path: /accounts/{account_id}/magic/sites/{site_id}/app_configs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_app_configs_list_app_configs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/app_configs");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_app_configs_add_app_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/app_configs");
    client.post(&url).send().await?.json().await
}

