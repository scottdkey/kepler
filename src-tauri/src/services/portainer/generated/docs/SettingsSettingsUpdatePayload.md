# SettingsSettingsUpdatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**edge_portainer_url** | Option<**String**> | EdgePortainerURL is the URL that is exposed to edge agents | [optional]
**authentication_method** | Option<**i32**> | Active authentication method for the Portainer instance. Valid values are: 1 for internal, 2 for LDAP, or 3 for oauth | [optional]
**black_listed_labels** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | A list of label name & value that will be used to hide containers when querying containers | [optional]
**edge_agent_checkin_interval** | Option<**i32**> |  | [optional]
**enable_edge_compute_features** | Option<**bool**> | Whether edge compute features are enabled | [optional]
**enable_telemetry** | Option<**bool**> | Whether telemetry is enabled | [optional]
**enforce_edge_id** | Option<**bool**> | EnforceEdgeID makes Portainer store the Edge ID instead of accepting anyone | [optional]
**global_deployment_options** | Option<[**models::PortainerGlobalDeploymentOptions**](portainer.GlobalDeploymentOptions.md)> | Deployment options for encouraging deployment as code | [optional]
**helm_repository_url** | Option<**String**> | Helm repository URL | [optional]
**internal_auth_settings** | Option<[**models::PortainerInternalAuthSettings**](portainer.InternalAuthSettings.md)> |  | [optional]
**kubeconfig_expiry** | Option<**String**> | The expiry of a Kubeconfig | [optional][default to 0]
**kubectl_shell_image** | Option<**String**> | Kubectl Shell Image | [optional]
**ldapsettings** | Option<[**models::PortainerLdapSettings**](portainer.LDAPSettings.md)> |  | [optional]
**logo_url** | Option<**String**> | URL to a logo that will be displayed on the login page as well as on top of the sidebar. Will use default Portainer logo when value is empty string | [optional]
**oauth_settings** | Option<[**models::PortainerOAuthSettings**](portainer.OAuthSettings.md)> |  | [optional]
**snapshot_interval** | Option<**String**> | The interval in which environment(endpoint) snapshots are created | [optional]
**templates_url** | Option<**String**> | URL to the templates that will be displayed in the UI when navigating to App Templates | [optional]
**trust_on_first_connect** | Option<**bool**> | TrustOnFirstConnect makes Portainer accepting edge agent connection by default | [optional]
**user_session_timeout** | Option<**String**> | The duration of a user session | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


