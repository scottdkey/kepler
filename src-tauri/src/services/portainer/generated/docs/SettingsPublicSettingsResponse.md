# SettingsPublicSettingsResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**authentication_method** | Option<[**models::PortainerAuthenticationMethod**](portainer.AuthenticationMethod.md)> | Active authentication method for the Portainer instance. Valid values are: 1 for internal, 2 for LDAP, or 3 for oauth | [optional]
**enable_edge_compute_features** | Option<**bool**> | Whether edge compute features are enabled | [optional]
**enable_telemetry** | Option<**bool**> | Whether telemetry is enabled | [optional]
**features** | Option<**std::collections::HashMap<String, bool>**> | Supported feature flags | [optional]
**global_deployment_options** | Option<[**models::PortainerGlobalDeploymentOptions**](portainer.GlobalDeploymentOptions.md)> | Deployment options for encouraging deployment as code | [optional]
**is_docker_desktop_extension** | Option<**bool**> |  | [optional]
**logo_url** | Option<**String**> | URL to a logo that will be displayed on the login page as well as on top of the sidebar. Will use default Portainer logo when value is empty string | [optional]
**o_auth_login_uri** | Option<**String**> | The URL used for oauth login | [optional]
**o_auth_logout_uri** | Option<**String**> | The URL used for oauth logout | [optional]
**required_password_length** | Option<**i32**> | The minimum required length for a password of any user when using internal auth mode | [optional]
**team_sync** | Option<**bool**> | Whether team sync is enabled | [optional]
**edge** | Option<[**models::SettingsPublicSettingsResponseEdge**](settings_publicSettingsResponse_edge.md)> |  | [optional]
**is_amt_enabled** | Option<**bool**> | Whether AMT is enabled | [optional]
**kubeconfig_expiry** | Option<**String**> | The expiry of a Kubeconfig | [optional][default to 0]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


