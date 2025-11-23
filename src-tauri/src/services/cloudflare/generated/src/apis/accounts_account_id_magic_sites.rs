// API module for path: /accounts/{account_id}/magic/sites

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_sites_list_sites(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites");
    client.get(&url).send().await?.json().await
}

pub async fn magic_sites_create_site(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/sites");
    client.post(&url).send().await?.json().await
}

