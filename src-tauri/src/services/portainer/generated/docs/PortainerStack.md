# PortainerStack

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**additional_files** | Option<**Vec<String>**> | Only applies when deploying stack with multiple files | [optional]
**auto_update** | Option<[**models::PortainerAutoUpdateSettings**](portainer.AutoUpdateSettings.md)> | The GitOps update settings of a git stack | [optional]
**endpoint_id** | Option<**i32**> | Environment(Endpoint) identifier. Reference the environment(endpoint) that will be used for deployment | [optional]
**entry_point** | Option<**String**> | Path to the Stack file | [optional]
**env** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | A list of environment(endpoint) variables used during stack deployment | [optional]
**id** | Option<**i32**> | Stack Identifier | [optional]
**name** | Option<**String**> | Stack name | [optional]
**option** | Option<[**models::PortainerStackOption**](portainer.StackOption.md)> | The stack deployment option | [optional]
**resource_control** | Option<[**models::PortainerResourceControl**](portainer.ResourceControl.md)> |  | [optional]
**status** | Option<[**models::PortainerStackStatus**](portainer.StackStatus.md)> | Stack status (1 - active, 2 - inactive) | [optional]
**swarm_id** | Option<**String**> | Cluster identifier of the Swarm cluster where the stack is deployed | [optional]
**r#type** | Option<[**models::PortainerStackType**](portainer.StackType.md)> | Stack type. 1 for a Swarm stack, 2 for a Compose stack | [optional]
**created_by** | Option<**String**> | The username which created this stack | [optional]
**creation_date** | Option<**i32**> | The date in unix time when stack was created | [optional]
**from_app_template** | Option<**bool**> | Whether the stack is from a app template | [optional]
**git_config** | Option<[**models::GittypesRepoConfig**](gittypes.RepoConfig.md)> | The git config of this stack | [optional]
**namespace** | Option<**String**> | Kubernetes namespace if stack is a kube application | [optional]
**project_path** | Option<**String**> | Path on disk to the repository hosting the Stack file | [optional]
**update_date** | Option<**i32**> | The date in unix time when stack was last updated | [optional]
**updated_by** | Option<**String**> | The username which last updated this stack | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


