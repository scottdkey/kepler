// API module for path: /radar/ranking/internet_services/categories

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ranking_internet_services_categories(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ranking/internet_services/categories");
    client.get(&url).send().await?.json().await
}

