// API module for path: /accounts/{account_id}/magic/sites/{site_id}/wans/{wan_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_wans_wan_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/wans/{wan_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_wans_update_wan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/wans/{wan_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_site_wans_delete_wan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/wans/{wan_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn magic_site_wans_patch_wan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/wans/{wan_id}");
    client.patch(&url).send().await?.json().await
}

