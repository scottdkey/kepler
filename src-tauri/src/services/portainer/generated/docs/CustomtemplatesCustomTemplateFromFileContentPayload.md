# CustomtemplatesCustomTemplateFromFileContentPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**description** | **String** | Description of the template | 
**edge_template** | Option<**bool**> | EdgeTemplate indicates if this template purpose for Edge Stack | [optional]
**file_content** | **String** | Content of stack file | 
**logo** | Option<**String**> | URL of the template's logo | [optional]
**note** | Option<**String**> | A note that will be displayed in the UI. Supports HTML content | [optional]
**platform** | Option<[**models::PortainerCustomTemplatePlatform**](portainer.CustomTemplatePlatform.md)> | Platform associated to the template. Valid values are: 1 - 'linux', 2 - 'windows' Required for Docker stacks | [optional]
**title** | **String** | Title of the template | 
**r#type** | [**models::PortainerStackType**](portainer.StackType.md) | Type of created stack: * 1 - swarm * 2 - compose * 3 - kubernetes | 
**variables** | Option<[**Vec<models::PortainerCustomTemplateVariableDefinition>**](portainer.CustomTemplateVariableDefinition.md)> | Definitions of variables in the stack file | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


