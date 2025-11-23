// API module for path: /zones/{zone_id}/spectrum/apps/{app_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn spectrum_applications_get_spectrum_application_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/apps/{app_id}");
    client.get(&url).send().await?.json().await
}

pub async fn spectrum_applications_update_spectrum_application_configuration_using_a_name_for_the_origin(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/apps/{app_id}");
    client.put(&url).send().await?.json().await
}

pub async fn spectrum_applications_delete_spectrum_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/apps/{app_id}");
    client.delete(&url).send().await?.json().await
}

