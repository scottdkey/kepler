// API module for path: /accounts/{account_id}/magic/sites/{site_id}/netflow_config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_netflow_config_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/netflow_config");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_netflow_config_create_netflow_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/netflow_config");
    client.post(&url).send().await?.json().await
}

pub async fn magic_site_netflow_config_update_netflow_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/netflow_config");
    client.put(&url).send().await?.json().await
}

pub async fn magic_site_netflow_config_delete_netflow_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/netflow_config");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_site_netflow_config_patch_netflow_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/netflow_config");
    client.patch(&url).send().await?.json().await
}

