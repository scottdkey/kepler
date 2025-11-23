// API module for path: /accounts/{account_id}/teamnet/routes/{route_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tunnel_route_get_tunnel_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/{route_id}");
    client.get(&url).send().await?.json().await
}

pub async fn tunnel_route_delete_a_tunnel_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/{route_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn tunnel_route_update_a_tunnel_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/{route_id}");
    client.patch(&url).send().await?.json().await
}

