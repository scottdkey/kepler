// API module for path: /accounts/{account_id}/addressing/address_maps/{address_map_id}/ips/{ip_address}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_address_maps_add_an_ip_to_an_address_map(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps/{address_map_id}/ips/{ip_address}");
    client.put(&url).send().await?.json().await
}

pub async fn ip_address_management_address_maps_remove_an_ip_from_an_address_map(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps/{address_map_id}/ips/{ip_address}");
    client.delete(&url).send().await?.json().await
}

