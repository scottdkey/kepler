// API module for path: /accounts/{account_id}/magic/gre_tunnels/{gre_tunnel_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_gre_tunnels_list_gre_tunnel_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels/{gre_tunnel_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_gre_tunnels_update_gre_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels/{gre_tunnel_id}");
    client.put(&url).send().await?.json().await
}

pub async fn magic_gre_tunnels_delete_gre_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels/{gre_tunnel_id}");
    client.delete(&url).send().await?.json().await
}

