# \TagsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**tag_create**](TagsApi.md#tag_create) | **POST** /tags | Create a new tag
[**tag_delete**](TagsApi.md#tag_delete) | **DELETE** /tags/{id} | Remove a tag
[**tag_list**](TagsApi.md#tag_list) | **GET** /tags | List tags



## tag_create

> models::PortainerTag tag_create(tags_tag_create_payload)
Create a new tag

Create a new tag. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**tags_tag_create_payload** | [**TagsTagCreatePayload**](TagsTagCreatePayload.md) | Tag details | [required] |

### Return type

[**models::PortainerTag**](portainer.Tag.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## tag_delete

> tag_delete(id)
Remove a tag

Remove a tag. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Tag identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## tag_list

> Vec<models::PortainerTag> tag_list()
List tags

List tags. **Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerTag>**](portainer.Tag.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

