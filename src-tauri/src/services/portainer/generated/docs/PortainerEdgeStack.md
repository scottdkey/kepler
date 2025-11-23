# PortainerEdgeStack

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**creation_date** | Option<**i32**> | StatusArray    map[EndpointID][]EdgeStackStatus `json:\"StatusArray\"` | [optional]
**deployment_type** | Option<[**models::PortainerEdgeStackDeploymentType**](portainer.EdgeStackDeploymentType.md)> |  | [optional]
**edge_groups** | Option<**Vec<i32>**> |  | [optional]
**entry_point** | Option<**String**> |  | [optional]
**id** | Option<**i32**> | EdgeStack Identifier | [optional]
**manifest_path** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**num_deployments** | Option<**i32**> |  | [optional]
**project_path** | Option<**String**> |  | [optional]
**status** | Option<[**std::collections::HashMap<String, models::PortainerEdgeStackStatus>**](portainer.EdgeStackStatus.md)> |  | [optional]
**version** | Option<**i32**> |  | [optional]
**use_manifest_namespaces** | Option<**bool**> | Uses the manifest's namespaces instead of the default one | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


