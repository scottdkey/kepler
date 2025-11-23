# CustomtemplatesCustomTemplateUpdatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**compose_file_path_in_repository** | Option<**String**> | Path to the Stack file inside the Git repository | [optional][default to docker-compose.yml]
**description** | **String** | Description of the template | 
**edge_template** | Option<**bool**> | EdgeTemplate indicates if this template purpose for Edge Stack | [optional]
**file_content** | **String** | Content of stack file | 
**is_compose_format** | Option<**bool**> | IsComposeFormat indicates if the Kubernetes template is created from a Docker Compose file | [optional]
**logo** | Option<**String**> | URL of the template's logo | [optional]
**note** | Option<**String**> | A note that will be displayed in the UI. Supports HTML content | [optional]
**platform** | Option<[**models::PortainerCustomTemplatePlatform**](portainer.CustomTemplatePlatform.md)> | Platform associated to the template. Valid values are: 1 - 'linux', 2 - 'windows' Required for Docker stacks | [optional]
**repository_authentication** | Option<**bool**> | Use authentication to clone the Git repository | [optional]
**repository_authorization_type** | Option<[**models::GittypesGitCredentialAuthType**](gittypes.GitCredentialAuthType.md)> | RepositoryAuthorizationType is the authorization type to use | [optional]
**repository_git_credential_id** | Option<**i32**> | GitCredentialID used to identify the bound git credential. Required when RepositoryAuthentication is true and RepositoryUsername/RepositoryPassword are not provided | [optional]
**repository_password** | Option<**String**> | Password used in basic authentication or token used in token authentication. Required when RepositoryAuthentication is true and RepositoryGitCredentialID is 0 | [optional]
**repository_reference_name** | Option<**String**> | Reference name of a Git repository hosting the Stack file | [optional]
**repository_url** | **String** | URL of a Git repository hosting the Stack file | 
**repository_username** | Option<**String**> | Username used in basic authentication. Required when RepositoryAuthentication is true and RepositoryGitCredentialID is 0. Ignored if RepositoryAuthType is token | [optional]
**title** | **String** | Title of the template | 
**tlsskip_verify** | Option<**bool**> | TLSSkipVerify skips SSL verification when cloning the Git repository | [optional]
**r#type** | [**models::PortainerStackType**](portainer.StackType.md) | Type of created stack (1 - swarm, 2 - compose, 3 - kubernetes) | 
**variables** | Option<[**Vec<models::PortainerCustomTemplateVariableDefinition>**](portainer.CustomTemplateVariableDefinition.md)> | Definitions of variables in the stack file | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


