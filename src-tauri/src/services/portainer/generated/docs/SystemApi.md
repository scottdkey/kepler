# \SystemApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**system_info**](SystemApi.md#system_info) | **GET** /system/info | Retrieve system info
[**system_nodes_count**](SystemApi.md#system_nodes_count) | **GET** /system/nodes | Retrieve the count of nodes
[**system_status**](SystemApi.md#system_status) | **GET** /system/status | Check Portainer status
[**system_upgrade**](SystemApi.md#system_upgrade) | **POST** /system/upgrade | Upgrade Portainer to BE
[**system_version**](SystemApi.md#system_version) | **GET** /system/version | Check for portainer updates



## system_info

> models::SystemSystemInfoResponse system_info()
Retrieve system info

**Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SystemSystemInfoResponse**](system.systemInfoResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## system_nodes_count

> models::SystemNodesCountResponse system_nodes_count()
Retrieve the count of nodes

**Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SystemNodesCountResponse**](system.nodesCountResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## system_status

> models::SystemStatus system_status()
Check Portainer status

Retrieve Portainer status **Access policy**: public

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SystemStatus**](system.status.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## system_upgrade

> models::SystemStatus system_upgrade()
Upgrade Portainer to BE

Upgrade Portainer to BE **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SystemStatus**](system.status.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## system_version

> models::SystemVersionResponse system_version()
Check for portainer updates

Check if portainer has an update available **Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SystemVersionResponse**](system.versionResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

