# \EdgeGroupsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**edge_group_create**](EdgeGroupsApi.md#edge_group_create) | **POST** /edge_groups | Create an EdgeGroup
[**edge_group_delete**](EdgeGroupsApi.md#edge_group_delete) | **DELETE** /edge_groups/{id} | Deletes an EdgeGroup
[**edge_group_inspect**](EdgeGroupsApi.md#edge_group_inspect) | **GET** /edge_groups/{id} | Inspects an EdgeGroup
[**edge_group_list**](EdgeGroupsApi.md#edge_group_list) | **GET** /edge_groups | list EdgeGroups
[**edge_group_update**](EdgeGroupsApi.md#edge_group_update) | **PUT** /edge_groups/{id} | Updates an EdgeGroup



## edge_group_create

> models::PortainerEdgeGroup edge_group_create(edgegroups_edge_group_create_payload)
Create an EdgeGroup

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**edgegroups_edge_group_create_payload** | [**EdgegroupsEdgeGroupCreatePayload**](EdgegroupsEdgeGroupCreatePayload.md) | EdgeGroup data | [required] |

### Return type

[**models::PortainerEdgeGroup**](portainer.EdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_group_delete

> edge_group_delete(id)
Deletes an EdgeGroup

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeGroup Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_group_inspect

> models::PortainerEdgeGroup edge_group_inspect(id)
Inspects an EdgeGroup

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeGroup Id | [required] |

### Return type

[**models::PortainerEdgeGroup**](portainer.EdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_group_list

> Vec<models::EdgegroupsDecoratedEdgeGroup> edge_group_list()
list EdgeGroups

**Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::EdgegroupsDecoratedEdgeGroup>**](edgegroups.decoratedEdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_group_update

> models::PortainerEdgeGroup edge_group_update(id, edgegroups_edge_group_update_payload)
Updates an EdgeGroup

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeGroup Id | [required] |
**edgegroups_edge_group_update_payload** | [**EdgegroupsEdgeGroupUpdatePayload**](EdgegroupsEdgeGroupUpdatePayload.md) | EdgeGroup data | [required] |

### Return type

[**models::PortainerEdgeGroup**](portainer.EdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

