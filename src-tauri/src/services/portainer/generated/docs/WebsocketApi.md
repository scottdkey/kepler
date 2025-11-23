# \WebsocketApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**websocket_attach_get**](WebsocketApi.md#websocket_attach_get) | **GET** /websocket/attach | Attach a websocket
[**websocket_exec_get**](WebsocketApi.md#websocket_exec_get) | **GET** /websocket/exec | Execute a websocket
[**websocket_kubernetes_shell_get**](WebsocketApi.md#websocket_kubernetes_shell_get) | **GET** /websocket/kubernetes-shell | Execute a websocket on kubectl shell pod
[**websocket_pod_get**](WebsocketApi.md#websocket_pod_get) | **GET** /websocket/pod | Execute a websocket on pod



## websocket_attach_get

> websocket_attach_get(endpoint_id, token, node_name)
Attach a websocket

If the nodeName query parameter is present, the request will be proxied to the underlying agent environment(endpoint). If the nodeName query parameter is not specified, the request will be upgraded to the websocket protocol and an AttachStart operation HTTP request will be created and hijacked. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | environment(endpoint) ID of the environment(endpoint) where the resource is located | [required] |
**token** | **String** | JWT token used for authentication against this environment(endpoint) | [required] |
**node_name** | Option<**String**> | node name |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## websocket_exec_get

> websocket_exec_get(endpoint_id, token, node_name)
Execute a websocket

If the nodeName query parameter is present, the request will be proxied to the underlying agent environment(endpoint). If the nodeName query parameter is not specified, the request will be upgraded to the websocket protocol and an ExecStart operation HTTP request will be created and hijacked.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | environment(endpoint) ID of the environment(endpoint) where the resource is located | [required] |
**token** | **String** | JWT token used for authentication against this environment(endpoint) | [required] |
**node_name** | Option<**String**> | node name |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## websocket_kubernetes_shell_get

> websocket_kubernetes_shell_get(endpoint_id, token)
Execute a websocket on kubectl shell pod

The request will be upgraded to the websocket protocol. The request will proxy input from the client to the pod via long-lived websocket connection. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | environment(endpoint) ID of the environment(endpoint) where the resource is located | [required] |
**token** | **String** | JWT token used for authentication against this environment(endpoint) | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## websocket_pod_get

> websocket_pod_get(endpoint_id, namespace, pod_name, container_name, command, token)
Execute a websocket on pod

The request will be upgraded to the websocket protocol. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | environment(endpoint) ID of the environment(endpoint) where the resource is located | [required] |
**namespace** | **String** | namespace where the container is located | [required] |
**pod_name** | **String** | name of the pod containing the container | [required] |
**container_name** | **String** | name of the container | [required] |
**command** | **String** | command to execute in the container | [required] |
**token** | **String** | JWT token used for authentication against this environment(endpoint) | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

