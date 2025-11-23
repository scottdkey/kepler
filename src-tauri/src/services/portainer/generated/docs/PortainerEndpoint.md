# PortainerEndpoint

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**amt_device_guid** | Option<**String**> | The identifier of the AMT Device associated with this environment(endpoint) | [optional]
**authorized_teams** | Option<**Vec<i32>**> |  | [optional]
**authorized_users** | Option<**Vec<i32>**> | Deprecated in DBVersion == 18 | [optional]
**azure_credentials** | Option<[**models::PortainerAzureCredentials**](portainer.AzureCredentials.md)> |  | [optional]
**compose_syntax_max_version** | Option<**String**> | Maximum version of docker-compose | [optional]
**container_engine** | Option<**String**> | ContainerEngine represents the container engine type. This can be 'docker' or 'podman' when interacting directly with these environmentes, otherwise '' for kubernetes environments. | [optional]
**edge_checkin_interval** | Option<**i32**> | The check in interval for edge agent (in seconds) | [optional]
**edge_id** | Option<**String**> | The identifier of the edge agent associated with this environment(endpoint) | [optional]
**edge_key** | Option<**String**> | The key which is used to map the agent to Portainer | [optional]
**enable_gpu_management** | Option<**bool**> |  | [optional]
**gpus** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> |  | [optional]
**group_id** | Option<**i32**> | Environment(Endpoint) group identifier | [optional]
**heartbeat** | Option<**bool**> | Heartbeat indicates the heartbeat status of an edge environment | [optional]
**id** | Option<**i32**> | Environment(Endpoint) Identifier | [optional]
**is_edge_device** | Option<**bool**> | Deprecated v2.18 | [optional]
**kubernetes** | Option<[**models::PortainerKubernetesData**](portainer.KubernetesData.md)> | Associated Kubernetes data | [optional]
**name** | Option<**String**> | Environment(Endpoint) name | [optional]
**post_init_migrations** | Option<[**models::PortainerEndpointPostInitMigrations**](portainer.EndpointPostInitMigrations.md)> | Whether we need to run any \"post init migrations\". | [optional]
**public_url** | Option<**String**> | URL or IP address where exposed containers will be reachable | [optional]
**snapshots** | Option<[**Vec<models::PortainerDockerSnapshot>**](portainer.DockerSnapshot.md)> | List of snapshots | [optional]
**status** | Option<[**models::PortainerEndpointStatus**](portainer.EndpointStatus.md)> | The status of the environment(endpoint) (1 - up, 2 - down) | [optional]
**tls** | Option<**bool**> | Deprecated fields Deprecated in DBVersion == 4 | [optional]
**tlsca_cert** | Option<**String**> |  | [optional]
**tls_cert** | Option<**String**> |  | [optional]
**tls_config** | Option<[**models::PortainerTlsConfiguration**](portainer.TLSConfiguration.md)> |  | [optional]
**tls_key** | Option<**String**> |  | [optional]
**tag_ids** | Option<**Vec<i32>**> | List of tag identifiers to which this environment(endpoint) is associated | [optional]
**tags** | Option<**Vec<String>**> | Deprecated in DBVersion == 22 | [optional]
**team_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> | List of team identifiers authorized to connect to this environment(endpoint) | [optional]
**r#type** | Option<[**models::PortainerEndpointType**](portainer.EndpointType.md)> | Environment(Endpoint) environment(endpoint) type. 1 for a Docker environment(endpoint), 2 for an agent on Docker environment(endpoint) or 3 for an Azure environment(endpoint). | [optional]
**url** | Option<**String**> | URL or IP address of the Docker host associated to this environment(endpoint) | [optional]
**user_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> | List of user identifiers authorized to connect to this environment(endpoint) | [optional]
**user_trusted** | Option<**bool**> | Whether the device has been trusted or not by the user | [optional]
**agent** | Option<[**models::PortainerEndpointAgent**](portainer_Endpoint_agent.md)> |  | [optional]
**edge** | Option<[**models::PortainerEnvironmentEdgeSettings**](portainer.EnvironmentEdgeSettings.md)> |  | [optional]
**last_check_in_date** | Option<**i32**> | LastCheckInDate mark last check-in date on checkin | [optional]
**query_date** | Option<**i32**> | QueryDate of each query with the endpoints list | [optional]
**security_settings** | Option<[**models::PortainerEndpointSecuritySettings**](portainer.EndpointSecuritySettings.md)> | Environment(Endpoint) specific security settings | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


