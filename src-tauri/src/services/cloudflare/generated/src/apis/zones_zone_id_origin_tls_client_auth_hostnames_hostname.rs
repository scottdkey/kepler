// API module for path: /zones/{zone_id}/origin_tls_client_auth/hostnames/{hostname}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn per_hostname_authenticated_origin_pull_get_the_hostname_status_for_client_authentication(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/hostnames/{hostname}");
    client.get(&url).send().await?.json().await
}

