# PortainerTemplate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**administrator_only** | Option<**bool**> | Whether the template should be available to administrators only | [optional]
**categories** | Option<**Vec<String>**> | A list of categories associated to the template | [optional]
**command** | Option<**String**> | The command that will be executed in a container template | [optional]
**description** | Option<**String**> | Description of the template | [optional]
**env** | Option<[**Vec<models::PortainerTemplateEnv>**](portainer.TemplateEnv.md)> | A list of environment(endpoint) variables used during the template deployment | [optional]
**hostname** | Option<**String**> | Container hostname | [optional]
**id** | Option<**i32**> | Mandatory container/stack fields Template Identifier | [optional]
**image** | Option<**String**> | Mandatory container fields Image associated to a container template. Mandatory for a container template | [optional]
**interactive** | Option<**bool**> | Whether the container should be started in interactive mode (-i -t equivalent on the CLI) | [optional]
**labels** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | Container labels | [optional]
**logo** | Option<**String**> | URL of the template's logo | [optional]
**name** | Option<**String**> | Optional stack/container fields Default name for the stack/container to be used on deployment | [optional]
**network** | Option<**String**> | Name of a network that will be used on container deployment if it exists inside the environment(endpoint) | [optional]
**note** | Option<**String**> | A note that will be displayed in the UI. Supports HTML content | [optional]
**platform** | Option<**String**> | Platform associated to the template. Valid values are: 'linux', 'windows' or leave empty for multi-platform | [optional]
**ports** | Option<**Vec<String>**> | A list of ports exposed by the container | [optional]
**privileged** | Option<**bool**> | Whether the container should be started in privileged mode | [optional]
**registry** | Option<**String**> | Optional container fields The URL of a registry associated to the image for a container template | [optional]
**repository** | Option<[**models::PortainerTemplateRepository**](portainer.TemplateRepository.md)> | Mandatory stack fields | [optional]
**restart_policy** | Option<**String**> | Container restart policy | [optional]
**stack_file** | Option<**String**> | Mandatory Edge stack fields Stack file used for this template | [optional]
**title** | Option<**String**> | Title of the template | [optional]
**r#type** | Option<[**models::PortainerTemplateType**](portainer.TemplateType.md)> | Template type. Valid values are: 1 (container), 2 (Swarm stack), 3 (Compose stack), 4 (Compose edge stack) | [optional]
**volumes** | Option<[**Vec<models::PortainerTemplateVolume>**](portainer.TemplateVolume.md)> | A list of volumes used during the container template deployment | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


