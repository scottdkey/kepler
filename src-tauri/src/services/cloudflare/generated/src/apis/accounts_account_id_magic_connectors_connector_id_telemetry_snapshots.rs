// API module for path: /accounts/{account_id}/magic/connectors/{connector_id}/telemetry/snapshots

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mconn_connector_telemetry_snapshots_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors/{connector_id}/telemetry/snapshots");
    client.get(&url).send().await?.json().await
}

