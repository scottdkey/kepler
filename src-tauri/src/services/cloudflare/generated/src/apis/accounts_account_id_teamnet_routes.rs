// API module for path: /accounts/{account_id}/teamnet/routes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tunnel_route_list_tunnel_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes");
    client.get(&url).send().await?.json().await
}

pub async fn tunnel_route_create_a_tunnel_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes");
    client.post(&url).send().await?.json().await
}

