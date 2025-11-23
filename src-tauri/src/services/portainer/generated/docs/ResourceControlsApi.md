# \ResourceControlsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**resource_control_create**](ResourceControlsApi.md#resource_control_create) | **POST** /resource_controls | Create a new resource control
[**resource_control_delete**](ResourceControlsApi.md#resource_control_delete) | **DELETE** /resource_controls/{id} | Remove a resource control
[**resource_control_update**](ResourceControlsApi.md#resource_control_update) | **PUT** /resource_controls/{id} | Update a resource control



## resource_control_create

> models::PortainerResourceControl resource_control_create(resourcecontrols_resource_control_create_payload)
Create a new resource control

Create a new resource control to restrict access to a Docker resource. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**resourcecontrols_resource_control_create_payload** | [**ResourcecontrolsResourceControlCreatePayload**](ResourcecontrolsResourceControlCreatePayload.md) | Resource control details | [required] |

### Return type

[**models::PortainerResourceControl**](portainer.ResourceControl.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## resource_control_delete

> resource_control_delete(id)
Remove a resource control

Remove a resource control. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Resource control identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## resource_control_update

> models::PortainerResourceControl resource_control_update(id, resourcecontrols_resource_control_update_payload)
Update a resource control

Update a resource control **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Resource control identifier | [required] |
**resourcecontrols_resource_control_update_payload** | [**ResourcecontrolsResourceControlUpdatePayload**](ResourcecontrolsResourceControlUpdatePayload.md) | Resource control details | [required] |

### Return type

[**models::PortainerResourceControl**](portainer.ResourceControl.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

