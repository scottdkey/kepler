// API module for path: /endpoints/{id}/edge/stacks/{stackId}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_endpoints_id_edge_stacks_stackid(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/edge/stacks/{stackId}");
    client.get(&url).send().await?.json().await
}

