# \EndpointGroupsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**endpoint_group_add_endpoint**](EndpointGroupsApi.md#endpoint_group_add_endpoint) | **PUT** /endpoint_groups/{id}/endpoints/{endpointId} | Add an environment(endpoint) to an environment(endpoint) group
[**endpoint_group_delete**](EndpointGroupsApi.md#endpoint_group_delete) | **DELETE** /endpoint_groups/{id} | Remove an environment(endpoint) group
[**endpoint_group_delete_endpoint**](EndpointGroupsApi.md#endpoint_group_delete_endpoint) | **DELETE** /endpoint_groups/{id}/endpoints/{endpointId} | Removes environment(endpoint) from an environment(endpoint) group
[**endpoint_group_list**](EndpointGroupsApi.md#endpoint_group_list) | **GET** /endpoint_groups | List Environment(Endpoint) groups
[**endpoint_group_update**](EndpointGroupsApi.md#endpoint_group_update) | **PUT** /endpoint_groups/{id} | Update an environment(endpoint) group
[**endpoint_groups_id_get**](EndpointGroupsApi.md#endpoint_groups_id_get) | **GET** /endpoint_groups/{id} | Inspect an Environment(Endpoint) group
[**endpoint_groups_post**](EndpointGroupsApi.md#endpoint_groups_post) | **POST** /endpoint_groups | Create an Environment(Endpoint) Group



## endpoint_group_add_endpoint

> endpoint_group_add_endpoint(id, endpoint_id)
Add an environment(endpoint) to an environment(endpoint) group

Add an environment(endpoint) to an environment(endpoint) group **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EndpointGroup identifier | [required] |
**endpoint_id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_group_delete

> endpoint_group_delete(id)
Remove an environment(endpoint) group

Remove an environment(endpoint) group. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EndpointGroup identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_group_delete_endpoint

> endpoint_group_delete_endpoint(id, endpoint_id)
Removes environment(endpoint) from an environment(endpoint) group

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EndpointGroup identifier | [required] |
**endpoint_id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_group_list

> Vec<models::PortainerEndpointGroup> endpoint_group_list()
List Environment(Endpoint) groups

List all environment(endpoint) groups based on the current user authorizations. Will return all environment(endpoint) groups if using an administrator account otherwise it will only return authorized environment(endpoint) groups. **Access policy**: restricted

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerEndpointGroup>**](portainer.EndpointGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_group_update

> models::PortainerEndpointGroup endpoint_group_update(id, endpointgroups_endpoint_group_update_payload)
Update an environment(endpoint) group

Update an environment(endpoint) group. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EndpointGroup identifier | [required] |
**endpointgroups_endpoint_group_update_payload** | [**EndpointgroupsEndpointGroupUpdatePayload**](EndpointgroupsEndpointGroupUpdatePayload.md) | EndpointGroup details | [required] |

### Return type

[**models::PortainerEndpointGroup**](portainer.EndpointGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_groups_id_get

> models::PortainerEndpointGroup endpoint_groups_id_get(id)
Inspect an Environment(Endpoint) group

Retrieve details abont an environment(endpoint) group. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) group identifier | [required] |

### Return type

[**models::PortainerEndpointGroup**](portainer.EndpointGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_groups_post

> models::PortainerEndpointGroup endpoint_groups_post(endpointgroups_endpoint_group_create_payload)
Create an Environment(Endpoint) Group

Create a new environment(endpoint) group. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpointgroups_endpoint_group_create_payload** | [**EndpointgroupsEndpointGroupCreatePayload**](EndpointgroupsEndpointGroupCreatePayload.md) | Environment(Endpoint) Group details | [required] |

### Return type

[**models::PortainerEndpointGroup**](portainer.EndpointGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

