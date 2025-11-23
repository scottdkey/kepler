// API module for path: /accounts/{account_id}/teamnet/routes/network/{ip_network_encoded}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tunnel_route_create_a_tunnel_route_with_cidr(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/network/{ip_network_encoded}");
    client.post(&url).send().await?.json().await
}

pub async fn tunnel_route_delete_a_tunnel_route_with_cidr(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/network/{ip_network_encoded}");
    client.delete(&url).send().await?.json().await
}

pub async fn tunnel_route_update_a_tunnel_route_with_cidr(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/network/{ip_network_encoded}");
    client.patch(&url).send().await?.json().await
}

