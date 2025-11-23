// API module for path: /zones/{zone_id}/page_shield/cookies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_list_cookies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/cookies");
    client.get(&url).send().await?.json().await
}

