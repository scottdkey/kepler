// API module for path: /accounts/{account_id}/load_balancers/regions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_regions_list_regions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/regions");
    client.get(&url).send().await?.json().await
}

