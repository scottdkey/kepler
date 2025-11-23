// API module for path: /accounts/{account_id}/magic/sites/{site_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_sites_site_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_sites_update_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_sites_delete_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_sites_patch_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}");
    client.patch(&url).send().await?.json().await
}

