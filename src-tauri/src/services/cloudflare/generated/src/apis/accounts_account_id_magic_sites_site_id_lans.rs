// API module for path: /accounts/{account_id}/magic/sites/{site_id}/lans

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_site_lans_list_lans(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans");
    client.get(&url).send().await?.json().await
}

pub async fn magic_site_lans_create_lan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites/{site_id}/lans");
    client.post(&url).send().await?.json().await
}

