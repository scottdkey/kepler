# PortainerSettings

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**agent_secret** | Option<**String**> | Container environment parameter AGENT_SECRET | [optional]
**allow_bind_mounts_for_regular_users** | Option<**bool**> |  | [optional]
**allow_container_capabilities_for_regular_users** | Option<**bool**> |  | [optional]
**allow_device_mapping_for_regular_users** | Option<**bool**> |  | [optional]
**allow_host_namespace_for_regular_users** | Option<**bool**> |  | [optional]
**allow_privileged_mode_for_regular_users** | Option<**bool**> |  | [optional]
**allow_stack_management_for_regular_users** | Option<**bool**> |  | [optional]
**allow_volume_browser_for_regular_users** | Option<**bool**> |  | [optional]
**authentication_method** | Option<[**models::PortainerAuthenticationMethod**](portainer.AuthenticationMethod.md)> | Active authentication method for the Portainer instance. Valid values are: 1 for internal, 2 for LDAP, or 3 for oauth | [optional]
**black_listed_labels** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | A list of label name & value that will be used to hide containers when querying containers | [optional]
**display_donation_header** | Option<**bool**> | Deprecated fields | [optional]
**display_external_contributors** | Option<**bool**> |  | [optional]
**edge** | Option<[**models::PortainerEdge**](portainer.Edge.md)> |  | [optional]
**edge_agent_checkin_interval** | Option<**i32**> | The default check in interval for edge agent (in seconds) | [optional]
**edge_portainer_url** | Option<**String**> | EdgePortainerURL is the URL that is exposed to edge agents | [optional]
**enable_edge_compute_features** | Option<**bool**> | Whether edge compute features are enabled | [optional]
**enable_host_management_features** | Option<**bool**> | Deprecated fields v26 | [optional]
**enable_telemetry** | Option<**bool**> | Whether telemetry is enabled | [optional]
**enforce_edge_id** | Option<**bool**> | EnforceEdgeID makes Portainer store the Edge ID instead of accepting anyone | [optional]
**feature_flag_settings** | Option<**std::collections::HashMap<String, bool>**> |  | [optional]
**global_deployment_options** | Option<[**models::PortainerGlobalDeploymentOptions**](portainer.GlobalDeploymentOptions.md)> | Deployment options for encouraging git ops workflows | [optional]
**helm_repository_url** | Option<**String**> | Helm repository URL, defaults to \"https://charts.bitnami.com/bitnami\" | [optional]
**internal_auth_settings** | Option<[**models::PortainerInternalAuthSettings**](portainer.InternalAuthSettings.md)> |  | [optional]
**is_docker_desktop_extension** | Option<**bool**> |  | [optional]
**kubeconfig_expiry** | Option<**String**> | The expiry of a Kubeconfig | [optional]
**kubectl_shell_image** | Option<**String**> | KubectlImage, defaults to portainer/kubectl-shell | [optional]
**ldap_settings** | Option<[**models::PortainerLdapSettings**](portainer.LDAPSettings.md)> |  | [optional]
**logo_url** | Option<**String**> | URL to a logo that will be displayed on the login page as well as on top of the sidebar. Will use default Portainer logo when value is empty string | [optional]
**o_auth_settings** | Option<[**models::PortainerOAuthSettings**](portainer.OAuthSettings.md)> |  | [optional]
**snapshot_interval** | Option<**String**> | The interval in which environment(endpoint) snapshots are created | [optional]
**templates_url** | Option<**String**> | URL to the templates that will be displayed in the UI when navigating to App Templates | [optional]
**trust_on_first_connect** | Option<**bool**> | TrustOnFirstConnect makes Portainer accepting edge agent connection by default | [optional]
**user_session_timeout** | Option<**String**> | The duration of a user session | [optional]
**open_amt_configuration** | Option<[**models::PortainerOpenAmtConfiguration**](portainer.OpenAMTConfiguration.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


