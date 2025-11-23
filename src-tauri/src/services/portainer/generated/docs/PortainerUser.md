# PortainerUser

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**i32**> | User Identifier | [optional]
**role** | Option<[**models::PortainerUserRole**](portainer.UserRole.md)> | User role (1 for administrator account and 2 for regular account) | [optional]
**theme_settings** | Option<[**models::PortainerUserThemeSettings**](portainer.UserThemeSettings.md)> |  | [optional]
**token_issue_at** | Option<**i32**> |  | [optional]
**use_cache** | Option<**bool**> |  | [optional]
**user_theme** | Option<**String**> | Deprecated | [optional]
**username** | Option<**String**> |  | [optional]
**endpoint_authorizations** | Option<[**std::collections::HashMap<String, std::collections::HashMap<String, bool>>**](std::collections::HashMap.md)> | Deprecated in DBVersion == 25 | [optional]
**portainer_authorizations** | Option<**std::collections::HashMap<String, bool>**> | Deprecated in DBVersion == 25 | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


