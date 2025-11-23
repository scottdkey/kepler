# \IntelApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**device_action**](IntelApi.md#device_action) | **POST** /open_amt/{id}/devices/{deviceId}/action | Execute out of band action on an AMT managed device
[**device_features**](IntelApi.md#device_features) | **POST** /open_amt/{id}/devices_features/{deviceId} | Enable features on an AMT managed device
[**open_amt_activate**](IntelApi.md#open_amt_activate) | **POST** /open_amt/{id}/activate | Activate OpenAMT device and associate to agent endpoint
[**open_amt_configure**](IntelApi.md#open_amt_configure) | **POST** /open_amt | Enable Portainer's OpenAMT capabilities
[**open_amt_devices**](IntelApi.md#open_amt_devices) | **GET** /open_amt/{id}/devices | Fetch OpenAMT managed devices information for endpoint
[**open_amt_host_info**](IntelApi.md#open_amt_host_info) | **GET** /open_amt/{id}/info | Request OpenAMT info from a node



## device_action

> device_action(id, device_id, openamt_device_action_payload)
Execute out of band action on an AMT managed device

Execute out of band action on an AMT managed device **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**device_id** | **i32** | Device identifier | [required] |
**openamt_device_action_payload** | [**OpenamtDeviceActionPayload**](OpenamtDeviceActionPayload.md) | Device Action | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## device_features

> device_features(id, device_id, openamt_device_features_payload)
Enable features on an AMT managed device

Enable features on an AMT managed device **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**device_id** | **i32** | Device identifier | [required] |
**openamt_device_features_payload** | [**OpenamtDeviceFeaturesPayload**](OpenamtDeviceFeaturesPayload.md) | Device Features | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## open_amt_activate

> open_amt_activate(id)
Activate OpenAMT device and associate to agent endpoint

Activate OpenAMT device and associate to agent endpoint **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## open_amt_configure

> open_amt_configure(openamt_open_amt_configure_payload)
Enable Portainer's OpenAMT capabilities

Enable Portainer's OpenAMT capabilities **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**openamt_open_amt_configure_payload** | [**OpenamtOpenAmtConfigurePayload**](OpenamtOpenAmtConfigurePayload.md) | OpenAMT Settings | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## open_amt_devices

> open_amt_devices(id)
Fetch OpenAMT managed devices information for endpoint

Fetch OpenAMT managed devices information for endpoint **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## open_amt_host_info

> open_amt_host_info(id)
Request OpenAMT info from a node

Request OpenAMT info from a node **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

