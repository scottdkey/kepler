# \StatusApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**status_inspect**](StatusApi.md#status_inspect) | **GET** /status | Check Portainer status



## status_inspect

> models::SystemStatus status_inspect()
Check Portainer status

Deprecated: use the `/system/status` endpoint instead. Retrieve Portainer status **Access policy**: public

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

