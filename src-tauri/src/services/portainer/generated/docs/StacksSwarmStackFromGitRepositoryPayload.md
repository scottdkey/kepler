# StacksSwarmStackFromGitRepositoryPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**additional_files** | Option<**Vec<String>**> | Applicable when deploying with multiple stack files | [optional]
**auto_update** | Option<[**models::PortainerAutoUpdateSettings**](portainer.AutoUpdateSettings.md)> | Optional GitOps update configuration | [optional]
**compose_file** | Option<**String**> | Path to the Stack file inside the Git repository | [optional][default to docker-compose.yml]
**env** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | A list of environment variables used during stack deployment | [optional]
**from_app_template** | Option<**bool**> | Whether the stack is from a app template | [optional]
**name** | **String** | Name of the stack | 
**repository_authentication** | Option<**bool**> | Use basic authentication to clone the Git repository | [optional]
**repository_password** | Option<**String**> | Password used in basic authentication. Required when RepositoryAuthentication is true. | [optional]
**repository_reference_name** | Option<**String**> | Reference name of a Git repository hosting the Stack file | [optional]
**repository_url** | **String** | URL of a Git repository hosting the Stack file | 
**repository_username** | Option<**String**> | Username used in basic authentication. Required when RepositoryAuthentication is true. | [optional]
**swarm_id** | **String** | Swarm cluster identifier | 
**tlsskip_verify** | Option<**bool**> | TLSSkipVerify skips SSL verification when cloning the Git repository | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


