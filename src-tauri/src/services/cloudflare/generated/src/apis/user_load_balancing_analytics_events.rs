// API module for path: /user/load_balancing_analytics/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_healthcheck_events_list_healthcheck_events(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/load_balancing_analytics/events");
    client.get(&url).send().await?.json().await
}

