# EdgestacksEdgeStackFromStringPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**deployment_type** | Option<[**models::PortainerEdgeStackDeploymentType**](portainer.EdgeStackDeploymentType.md)> | Deployment type to deploy this stack Valid values are: 0 - 'compose', 1 - 'kubernetes' compose is enabled only for docker environments kubernetes is enabled only for kubernetes environments | [optional]
**edge_groups** | Option<**Vec<i32>**> | List of identifiers of EdgeGroups | [optional]
**name** | **String** | Name of the stack Max length: 255 Name must only contains lowercase characters, numbers, hyphens, or underscores Name must start with a lowercase character or number Example: stack-name or stack_123 or stackName | 
**registries** | Option<**Vec<i32>**> | List of Registries to use for this stack | [optional]
**stack_file_content** | **String** | Content of the Stack file | 
**use_manifest_namespaces** | Option<**bool**> | Uses the manifest's namespaces instead of the default one | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


