# ResourcecontrolsResourceControlCreatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**administrators_only** | Option<**bool**> | Permit access to resource only to admins | [optional]
**public** | Option<**bool**> | Permit access to the associated resource to any user | [optional]
**resource_id** | **String** |  | 
**sub_resource_ids** | Option<**Vec<String>**> | List of Docker resources that will inherit this access control | [optional]
**teams** | Option<**Vec<i32>**> | List of team identifiers with access to the associated resource | [optional]
**r#type** | [**models::PortainerResourceControlType**](portainer.ResourceControlType.md) | Type of Resource. Valid values are: 1 - container, 2 - service 3 - volume, 4 - network, 5 - secret, 6 - stack, 7 - config, 8 - custom template, 9 - azure-container-group | 
**users** | Option<**Vec<i32>**> | List of user identifiers with access to the associated resource | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


