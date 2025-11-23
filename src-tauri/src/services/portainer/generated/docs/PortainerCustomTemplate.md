# PortainerCustomTemplate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created_by_user_id** | Option<**i32**> | User identifier who created this template | [optional]
**description** | Option<**String**> | Description of the template | [optional]
**entry_point** | Option<**String**> | Path to the Stack file | [optional]
**git_config** | Option<[**models::GittypesRepoConfig**](gittypes.RepoConfig.md)> |  | [optional]
**id** | Option<**i32**> | CustomTemplate Identifier | [optional]
**logo** | Option<**String**> | URL of the template's logo | [optional]
**note** | Option<**String**> | A note that will be displayed in the UI. Supports HTML content | [optional]
**platform** | Option<[**models::PortainerCustomTemplatePlatform**](portainer.CustomTemplatePlatform.md)> | Platform associated to the template. Valid values are: 1 - 'linux', 2 - 'windows' | [optional]
**project_path** | Option<**String**> | Path on disk to the repository hosting the Stack file | [optional]
**resource_control** | Option<[**models::PortainerResourceControl**](portainer.ResourceControl.md)> |  | [optional]
**title** | Option<**String**> | Title of the template | [optional]
**r#type** | Option<[**models::PortainerStackType**](portainer.StackType.md)> | Type of created stack: * 1 - swarm * 2 - compose * 3 - kubernetes | [optional]
**edge_template** | Option<**bool**> | EdgeTemplate indicates if this template purpose for Edge Stack | [optional]
**is_compose_format** | Option<**bool**> | IsComposeFormat indicates if the Kubernetes template is created from a Docker Compose file | [optional]
**variables** | Option<[**Vec<models::PortainerCustomTemplateVariableDefinition>**](portainer.CustomTemplateVariableDefinition.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


