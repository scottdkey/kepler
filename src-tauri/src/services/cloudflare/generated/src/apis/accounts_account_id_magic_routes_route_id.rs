// API module for path: /accounts/{account_id}/magic/routes/{route_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_static_routes_route_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes/{route_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_static_routes_update_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes/{route_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_static_routes_delete_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes/{route_id}");
    client.delete(&url).send().await?.json().await
}

