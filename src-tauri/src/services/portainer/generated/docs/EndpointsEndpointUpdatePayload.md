# EndpointsEndpointUpdatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**azure_application_id** | Option<**String**> | Azure application ID | [optional]
**azure_authentication_key** | Option<**String**> | Azure authentication key | [optional]
**azure_tenant_id** | Option<**String**> | Azure tenant ID | [optional]
**edge_checkin_interval** | Option<**i32**> | The check in interval for edge agent (in seconds) | [optional]
**gpus** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | GPUs information | [optional]
**group_id** | Option<**i32**> | Group identifier | [optional]
**kubernetes** | Option<[**models::PortainerKubernetesData**](portainer.KubernetesData.md)> | Associated Kubernetes data | [optional]
**name** | Option<**String**> | Name that will be used to identify this environment(endpoint) | [optional]
**public_url** | Option<**String**> | URL or IP address where exposed containers will be reachable.\\ Defaults to URL if not specified | [optional]
**status** | Option<**i32**> | The status of the environment(endpoint) (1 - up, 2 - down) | [optional]
**tag_ids** | Option<**Vec<i32>**> | List of tag identifiers to which this environment(endpoint) is associated | [optional]
**team_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> |  | [optional]
**tls** | Option<**bool**> | Require TLS to connect against this environment(endpoint) | [optional]
**tlsskip_client_verify** | Option<**bool**> | Skip client verification when using TLS | [optional]
**tlsskip_verify** | Option<**bool**> | Skip server verification when using TLS | [optional]
**url** | Option<**String**> | URL or IP address of a Docker host | [optional]
**user_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


