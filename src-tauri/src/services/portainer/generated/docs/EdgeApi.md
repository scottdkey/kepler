# \EdgeApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**endpoints_id_edge_jobs_job_id_logs_post**](EdgeApi.md#endpoints_id_edge_jobs_job_id_logs_post) | **POST** /endpoints/{id}/edge/jobs/{jobID}/logs | Inspect an EdgeJob Log
[**endpoints_id_edge_stacks_stack_id_get**](EdgeApi.md#endpoints_id_edge_stacks_stack_id_get) | **GET** /endpoints/{id}/edge/stacks/{stackId} | Inspect an Edge Stack for an Environment(Endpoint)



## endpoints_id_edge_jobs_job_id_logs_post

> endpoints_id_edge_jobs_job_id_logs_post(id, job_id)
Inspect an EdgeJob Log

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | environment(endpoint) Id | [required] |
**job_id** | **i32** | Job Id | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoints_id_edge_stacks_stack_id_get

> models::EdgeStackPayload endpoints_id_edge_stacks_stack_id_get(id, stack_id)
Inspect an Edge Stack for an Environment(Endpoint)

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | environment(endpoint) Id | [required] |
**stack_id** | **i32** | EdgeStack Id | [required] |

### Return type

[**models::EdgeStackPayload**](edge.StackPayload.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

