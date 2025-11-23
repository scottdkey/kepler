# \TeamsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**team_create**](TeamsApi.md#team_create) | **POST** /teams | Create a new team
[**team_delete**](TeamsApi.md#team_delete) | **DELETE** /teams/{id} | Remove a team
[**team_inspect**](TeamsApi.md#team_inspect) | **GET** /teams/{id} | Inspect a team
[**team_list**](TeamsApi.md#team_list) | **GET** /teams | List teams
[**team_update**](TeamsApi.md#team_update) | **PUT** /teams/{id} | Update a team



## team_create

> models::PortainerTeam team_create(teams_team_create_payload)
Create a new team

Create a new team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**teams_team_create_payload** | [**TeamsTeamCreatePayload**](TeamsTeamCreatePayload.md) | details | [required] |

### Return type

[**models::PortainerTeam**](portainer.Team.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_delete

> team_delete(id)
Remove a team

Remove a team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Team Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_inspect

> models::PortainerTeam team_inspect(id)
Inspect a team

Retrieve details about a team. Access is only available for administrator and leaders of that team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Team identifier | [required] |

### Return type

[**models::PortainerTeam**](portainer.Team.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_list

> Vec<models::PortainerTeam> team_list(only_led_teams, environment_id)
List teams

List teams. For non-administrator users, will only list the teams they are member of. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**only_led_teams** | Option<**bool**> | Only list teams that the user is leader of |  |
**environment_id** | Option<**i32**> | Identifier of the environment(endpoint) that will be used to filter the authorized teams |  |

### Return type

[**Vec<models::PortainerTeam>**](portainer.Team.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## team_update

> models::PortainerTeam team_update(id, teams_team_update_payload)
Update a team

Update a team. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Team identifier | [required] |
**teams_team_update_payload** | [**TeamsTeamUpdatePayload**](TeamsTeamUpdatePayload.md) | Team details | [required] |

### Return type

[**models::PortainerTeam**](portainer.Team.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

