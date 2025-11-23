# \SslApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**s_sl_inspect**](SslApi.md#s_sl_inspect) | **GET** /ssl | Inspect the ssl settings
[**s_sl_update**](SslApi.md#s_sl_update) | **PUT** /ssl | Update the ssl settings



## s_sl_inspect

> models::PortainerSslSettings s_sl_inspect()
Inspect the ssl settings

Retrieve the ssl settings. **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PortainerSslSettings**](portainer.SSLSettings.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## s_sl_update

> s_sl_update(ssl_ssl_update_payload)
Update the ssl settings

Update the ssl settings. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ssl_ssl_update_payload** | [**SslSslUpdatePayload**](SslSslUpdatePayload.md) | SSL Settings | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

