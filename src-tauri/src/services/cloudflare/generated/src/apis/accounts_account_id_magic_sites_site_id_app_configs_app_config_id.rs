// API module for path: /accounts/{account_id}/magic/sites/{site_id}/app_configs/{app_config_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_app_configs_update_app_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/app_configs/{app_config_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_site_app_configs_delete_app_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/app_configs/{app_config_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_site_app_configs_patch_app_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/app_configs/{app_config_id}");
    client.patch(&url).send().await?.json().await
}

