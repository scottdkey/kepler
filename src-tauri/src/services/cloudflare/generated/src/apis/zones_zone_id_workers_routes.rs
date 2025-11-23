// API module for path: /zones/{zone_id}/workers/routes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_routes_list_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/workers/routes");
    client.get(&url).send().await?.json().await
}

pub async fn worker_routes_create_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/workers/routes");
    client.post(&url).send().await?.json().await
}

