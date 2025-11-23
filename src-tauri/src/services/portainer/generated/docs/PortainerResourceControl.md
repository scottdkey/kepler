# PortainerResourceControl

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_level** | Option<[**models::PortainerResourceAccessLevel**](portainer.ResourceAccessLevel.md)> |  | [optional]
**administrators_only** | Option<**bool**> | Permit access to resource only to admins | [optional]
**id** | Option<**i32**> | ResourceControl Identifier | [optional]
**owner_id** | Option<**i32**> | Deprecated fields Deprecated in DBVersion == 2 | [optional]
**public** | Option<**bool**> | Permit access to the associated resource to any user | [optional]
**resource_id** | Option<**String**> | Docker resource identifier on which access control will be applied.\\ In the case of a resource control applied to a stack, use the stack name as identifier | [optional]
**sub_resource_ids** | Option<**Vec<String>**> | List of Docker resources that will inherit this access control | [optional]
**system** | Option<**bool**> |  | [optional]
**team_accesses** | Option<[**Vec<models::PortainerTeamResourceAccess>**](portainer.TeamResourceAccess.md)> |  | [optional]
**r#type** | Option<[**models::PortainerResourceControlType**](portainer.ResourceControlType.md)> | Type of Docker resource. Valid values are: 1- container, 2 -service 3 - volume, 4 - secret, 5 - stack, 6 - config or 7 - custom template | [optional]
**user_accesses** | Option<[**Vec<models::PortainerUserResourceAccess>**](portainer.UserResourceAccess.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


