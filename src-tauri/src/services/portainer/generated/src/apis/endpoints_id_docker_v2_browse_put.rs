// API module for path: /endpoints/{id}/docker/v2/browse/put

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_endpoints_id_docker_v2_browse_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/docker/v2/browse/put");
    client.post(&url).send().await?.json().await
}

