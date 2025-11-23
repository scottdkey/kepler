// API module for path: /radar/verified_bots/top/categories

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_verified_bots_top_categories_by_http_requests(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/verified_bots/top/categories");
    client.get(&url).send().await?.json().await
}

