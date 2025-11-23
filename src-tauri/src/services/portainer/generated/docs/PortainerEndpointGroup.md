# PortainerEndpointGroup

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**authorized_teams** | Option<**Vec<i32>**> |  | [optional]
**authorized_users** | Option<**Vec<i32>**> | Deprecated in DBVersion == 18 | [optional]
**description** | Option<**String**> | Description associated to the environment(endpoint) group | [optional]
**id** | Option<**i32**> | Environment(Endpoint) group Identifier | [optional]
**labels** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | Deprecated fields | [optional]
**name** | Option<**String**> | Environment(Endpoint) group name | [optional]
**tag_ids** | Option<**Vec<i32>**> | List of tags associated to this environment(endpoint) group | [optional]
**tags** | Option<**Vec<String>**> | Deprecated in DBVersion == 22 | [optional]
**team_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> |  | [optional]
**user_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


