// API module for path: /accounts/{account_id}/magic/sites/{site_id}/lans/{lan_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_lans_lan_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans/{lan_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_lans_update_lan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans/{lan_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_site_lans_delete_lan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans/{lan_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_site_lans_patch_lan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans/{lan_id}");
    client.patch(&url).send().await?.json().await
}

