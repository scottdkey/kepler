# \TemplatesApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**template_file**](TemplatesApi.md#template_file) | **POST** /templates/{id}/file | Get a template's file
[**template_list**](TemplatesApi.md#template_list) | **GET** /templates | List available templates



## template_file

> models::TemplatesFileResponse template_file(id)
Get a template's file

Get a template's file **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |

### Return type

[**models::TemplatesFileResponse**](templates.fileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## template_list

> models::TemplatesListResponse template_list()
List available templates

List available templates. **Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::TemplatesListResponse**](templates.listResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

