// API module for path: /accounts/{account_id}/teamnet/routes/ip/{ip}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tunnel_route_get_tunnel_route_by_ip(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/routes/ip/{ip}");
    client.get(&url).send().await?.json().await
}

