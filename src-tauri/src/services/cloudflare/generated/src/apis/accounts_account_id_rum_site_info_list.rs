// API module for path: /accounts/{account_id}/rum/site_info/list

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web_analytics_list_sites(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/rum/site_info/list");
    client.get(&url).send().await?.json().await
}

