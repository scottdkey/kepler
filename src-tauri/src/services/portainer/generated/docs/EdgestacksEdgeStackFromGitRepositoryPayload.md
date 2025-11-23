# EdgestacksEdgeStackFromGitRepositoryPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**deployment_type** | Option<[**models::PortainerEdgeStackDeploymentType**](portainer.EdgeStackDeploymentType.md)> | Deployment type to deploy this stack Valid values are: 0 - 'compose', 1 - 'kubernetes' compose is enabled only for docker environments kubernetes is enabled only for kubernetes environments | [optional]
**edge_groups** | **Vec<i32>** | List of identifiers of EdgeGroups | 
**file_path_in_repository** | Option<**String**> | Path to the Stack file inside the Git repository | [optional][default to docker-compose.yml]
**name** | **String** | Name of the stack Max length: 255 Name must only contains lowercase characters, numbers, hyphens, or underscores Name must start with a lowercase character or number Example: stack-name or stack_123 or stackName | 
**registries** | Option<**Vec<i32>**> | List of Registries to use for this stack | [optional]
**repository_authentication** | Option<**bool**> | Use basic authentication to clone the Git repository | [optional]
**repository_authorization_type** | Option<[**models::GittypesGitCredentialAuthType**](gittypes.GitCredentialAuthType.md)> | RepositoryAuthorizationType is the authorization type to use | [optional]
**repository_password** | Option<**String**> | Password used in basic authentication. Required when RepositoryAuthentication is true. | [optional]
**repository_reference_name** | Option<**String**> | Reference name of a Git repository hosting the Stack file | [optional]
**repository_url** | **String** | URL of a Git repository hosting the Stack file | 
**repository_username** | Option<**String**> | Username used in basic authentication. Required when RepositoryAuthentication is true. | [optional]
**tlsskip_verify** | Option<**bool**> | TLSSkipVerify skips SSL verification when cloning the Git repository | [optional]
**use_manifest_namespaces** | Option<**bool**> | Uses the manifest's namespaces instead of the default one | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


