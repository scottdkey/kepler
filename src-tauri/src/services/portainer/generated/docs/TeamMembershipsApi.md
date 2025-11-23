# \TeamMembershipsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**team_membership_create**](TeamMembershipsApi.md#team_membership_create) | **POST** /team_memberships | Create a new team membership
[**team_membership_delete**](TeamMembershipsApi.md#team_membership_delete) | **DELETE** /team_memberships/{id} | Remove a team membership
[**team_membership_list**](TeamMembershipsApi.md#team_membership_list) | **GET** /team_memberships | List team memberships
[**team_membership_update**](TeamMembershipsApi.md#team_membership_update) | **PUT** /team_memberships/{id} | Update a team membership
[**team_memberships**](TeamMembershipsApi.md#team_memberships) | **GET** /teams/{id}/memberships | List team memberships



## team_membership_create

> models::PortainerTeamMembership team_membership_create(teammemberships_team_membership_create_payload)
Create a new team membership

Create a new team memberships. Access is only available to administrators leaders of the associated team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**teammemberships_team_membership_create_payload** | [**TeammembershipsTeamMembershipCreatePayload**](TeammembershipsTeamMembershipCreatePayload.md) | Team membership details | [required] |

### Return type

[**models::PortainerTeamMembership**](portainer.TeamMembership.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_membership_delete

> team_membership_delete(id)
Remove a team membership

Remove a team membership. Access is only available to administrators leaders of the associated team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | TeamMembership identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_membership_list

> Vec<models::PortainerTeamMembership> team_membership_list()
List team memberships

List team memberships. Access is only available to administrators and team leaders. **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerTeamMembership>**](portainer.TeamMembership.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_membership_update

> models::PortainerTeamMembership team_membership_update(id, teammemberships_team_membership_update_payload)
Update a team membership

Update a team membership. Access is only available to administrators or leaders of the associated team. **Access policy**: administrator or leaders of the associated team

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Team membership identifier | [required] |
**teammemberships_team_membership_update_payload** | [**TeammembershipsTeamMembershipUpdatePayload**](TeammembershipsTeamMembershipUpdatePayload.md) | Team membership details | [required] |

### Return type

[**models::PortainerTeamMembership**](portainer.TeamMembership.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_memberships

> Vec<models::PortainerTeamMembership> team_memberships(id)
List team memberships

List team memberships. Access is only available to administrators and team leaders. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Team Id | [required] |

### Return type

[**Vec<models::PortainerTeamMembership>**](portainer.TeamMembership.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

