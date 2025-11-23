// API module for path: /user/load_balancers/preview/{preview_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_monitors_preview_result(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/load_balancers/preview/{preview_id}");
    client.get(&url).send().await?.json().await
}

