// API module for path: /radar/http/top/locations/browser_family/{browser_family}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_top_locations_by_browser_family(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/top/locations/browser_family/{browser_family}");
    client.get(&url).send().await?.json().await
}

