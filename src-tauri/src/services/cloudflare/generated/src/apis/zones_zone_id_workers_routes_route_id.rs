// API module for path: /zones/{zone_id}/workers/routes/{route_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_routes_get_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/workers/routes/{route_id}");
    client.get(&url).send().await?.json().await
}

pub async fn worker_routes_update_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/workers/routes/{route_id}");
    client.put(&url).send().await?.json().await
}

pub async fn worker_routes_delete_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/workers/routes/{route_id}");
    client.delete(&url).send().await?.json().await
}

