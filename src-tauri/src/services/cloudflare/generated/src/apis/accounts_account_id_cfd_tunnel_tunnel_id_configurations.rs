// API module for path: /accounts/{account_id}/cfd_tunnel/{tunnel_id}/configurations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_configuration_get_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cfd_tunnel/{tunnel_id}/configurations");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_tunnel_configuration_put_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cfd_tunnel/{tunnel_id}/configurations");
    client.put(&url).send().await?.json().await
}

