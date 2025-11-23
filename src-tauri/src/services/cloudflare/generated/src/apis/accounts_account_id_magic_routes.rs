// API module for path: /accounts/{account_id}/magic/routes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_static_routes_list_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes");
    client.get(&url).send().await?.json().await
}

pub async fn magic_static_routes_create_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes");
    client.post(&url).send().await?.json().await
}

pub async fn magic_static_routes_update_many_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes");
    client.put(&url).send().await?.json().await
}

pub async fn magic_static_routes_delete_many_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/routes");
    client.delete(&url).send().await?.json().await
}

