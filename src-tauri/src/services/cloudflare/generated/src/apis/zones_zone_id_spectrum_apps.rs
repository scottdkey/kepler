// API module for path: /zones/{zone_id}/spectrum/apps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn spectrum_applications_list_spectrum_applications(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/apps");
    client.get(&url).send().await?.json().await
}

pub async fn spectrum_applications_create_spectrum_application_using_a_name_for_the_origin(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/apps");
    client.post(&url).send().await?.json().await
}

