# \EdgeJobsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**edge_job_create_file**](EdgeJobsApi.md#edge_job_create_file) | **POST** /edge_jobs/create/file | Create an EdgeJob from a file
[**edge_job_create_string**](EdgeJobsApi.md#edge_job_create_string) | **POST** /edge_jobs/create/string | Create an EdgeJob from a text
[**edge_job_delete**](EdgeJobsApi.md#edge_job_delete) | **DELETE** /edge_jobs/{id} | Delete an EdgeJob
[**edge_job_file**](EdgeJobsApi.md#edge_job_file) | **GET** /edge_jobs/{id}/file | Fetch a file of an EdgeJob
[**edge_job_inspect**](EdgeJobsApi.md#edge_job_inspect) | **GET** /edge_jobs/{id} | Inspect an EdgeJob
[**edge_job_list**](EdgeJobsApi.md#edge_job_list) | **GET** /edge_jobs | Fetch EdgeJobs list
[**edge_job_task_logs_inspect**](EdgeJobsApi.md#edge_job_task_logs_inspect) | **GET** /edge_jobs/{id}/tasks/{taskID}/logs | Fetch the log for a specifc task on an EdgeJob
[**edge_job_tasks_clear**](EdgeJobsApi.md#edge_job_tasks_clear) | **DELETE** /edge_jobs/{id}/tasks/{taskID}/logs | Clear the log for a specifc task on an EdgeJob
[**edge_job_tasks_collect**](EdgeJobsApi.md#edge_job_tasks_collect) | **POST** /edge_jobs/{id}/tasks/{taskID}/logs | Collect the log for a specifc task on an EdgeJob
[**edge_job_tasks_list**](EdgeJobsApi.md#edge_job_tasks_list) | **GET** /edge_jobs/{id}/tasks | Fetch the list of tasks on an EdgeJob
[**edge_job_update**](EdgeJobsApi.md#edge_job_update) | **PUT** /edge_jobs/{id} | Update an EdgeJob



## edge_job_create_file

> models::PortainerEdgeGroup edge_job_create_file(file, name, cron_expression, edge_groups, endpoints, recurring)
Create an EdgeJob from a file

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**file** | **std::path::PathBuf** | Content of the Stack file | [required] |
**name** | **String** | Name of the stack | [required] |
**cron_expression** | **String** | A cron expression to schedule this job | [required] |
**edge_groups** | **String** | JSON stringified array of Edge Groups ids | [required] |
**endpoints** | **String** | JSON stringified array of Environment ids | [required] |
**recurring** | Option<**bool**> | If recurring |  |

### Return type

[**models::PortainerEdgeGroup**](portainer.EdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_create_string

> models::PortainerEdgeGroup edge_job_create_string(edgejobs_edge_job_create_from_file_content_payload)
Create an EdgeJob from a text

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**edgejobs_edge_job_create_from_file_content_payload** | [**EdgejobsEdgeJobCreateFromFileContentPayload**](EdgejobsEdgeJobCreateFromFileContentPayload.md) | EdgeGroup data when method is string | [required] |

### Return type

[**models::PortainerEdgeGroup**](portainer.EdgeGroup.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_delete

> edge_job_delete(id)
Delete an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_file

> models::EdgejobsEdgeJobFileResponse edge_job_file(id)
Fetch a file of an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |

### Return type

[**models::EdgejobsEdgeJobFileResponse**](edgejobs.edgeJobFileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_inspect

> models::PortainerEdgeJob edge_job_inspect(id)
Inspect an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |

### Return type

[**models::PortainerEdgeJob**](portainer.EdgeJob.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_list

> Vec<models::PortainerEdgeJob> edge_job_list()
Fetch EdgeJobs list

**Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerEdgeJob>**](portainer.EdgeJob.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_task_logs_inspect

> models::EdgejobsFileResponse edge_job_task_logs_inspect(id, task_id)
Fetch the log for a specifc task on an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |
**task_id** | **i32** | Task Id | [required] |

### Return type

[**models::EdgejobsFileResponse**](edgejobs.fileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_tasks_clear

> edge_job_tasks_clear(id, task_id)
Clear the log for a specifc task on an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |
**task_id** | **i32** | Task Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_tasks_collect

> edge_job_tasks_collect(id, task_id)
Collect the log for a specifc task on an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |
**task_id** | **i32** | Task Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_tasks_list

> Vec<models::EdgejobsTaskContainer> edge_job_tasks_list(id)
Fetch the list of tasks on an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |

### Return type

[**Vec<models::EdgejobsTaskContainer>**](edgejobs.taskContainer.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_job_update

> models::PortainerEdgeJob edge_job_update(id, edgejobs_edge_job_update_payload)
Update an EdgeJob

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeJob Id | [required] |
**edgejobs_edge_job_update_payload** | [**EdgejobsEdgeJobUpdatePayload**](EdgejobsEdgeJobUpdatePayload.md) | EdgeGroup data | [required] |

### Return type

[**models::PortainerEdgeJob**](portainer.EdgeJob.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

