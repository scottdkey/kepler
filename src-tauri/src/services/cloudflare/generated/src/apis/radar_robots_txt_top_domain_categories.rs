// API module for path: /radar/robots_txt/top/domain_categories

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_robots_txt_top_domain_categories_by_files_parsed(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/robots_txt/top/domain_categories");
    client.get(&url).send().await?.json().await
}

