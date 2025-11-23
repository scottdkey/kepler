// API module for path: /accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_ipsec_tunnels_list_ipsec_tunnel_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_ipsec_tunnels_update_ipsec_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_ipsec_tunnels_delete_ipsec_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}");
    client.delete(&url).send().await?.json().await
}

