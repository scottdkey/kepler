# \EdgeStacksApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**edge_stack_create_file**](EdgeStacksApi.md#edge_stack_create_file) | **POST** /edge_stacks/create/file | Create an EdgeStack from file
[**edge_stack_create_repository**](EdgeStacksApi.md#edge_stack_create_repository) | **POST** /edge_stacks/create/repository | Create an EdgeStack from a git repository
[**edge_stack_create_string**](EdgeStacksApi.md#edge_stack_create_string) | **POST** /edge_stacks/create/string | Create an EdgeStack from a text
[**edge_stack_delete**](EdgeStacksApi.md#edge_stack_delete) | **DELETE** /edge_stacks/{id} | Delete an EdgeStack
[**edge_stack_file**](EdgeStacksApi.md#edge_stack_file) | **GET** /edge_stacks/{id}/file | Fetches the stack file for an EdgeStack
[**edge_stack_inspect**](EdgeStacksApi.md#edge_stack_inspect) | **GET** /edge_stacks/{id} | Inspect an EdgeStack
[**edge_stack_list**](EdgeStacksApi.md#edge_stack_list) | **GET** /edge_stacks | Fetches the list of EdgeStacks
[**edge_stack_status_update**](EdgeStacksApi.md#edge_stack_status_update) | **PUT** /edge_stacks/{id}/status | Update an EdgeStack status
[**edge_stack_update**](EdgeStacksApi.md#edge_stack_update) | **PUT** /edge_stacks/{id} | Update an EdgeStack
[**endpoints_id_edge_stacks_stack_id_get**](EdgeStacksApi.md#endpoints_id_edge_stacks_stack_id_get) | **GET** /endpoints/{id}/edge/stacks/{stackId} | Inspect an Edge Stack for an Environment(Endpoint)



## edge_stack_create_file

> models::PortainerEdgeStack edge_stack_create_file(name, file, edge_groups, deployment_type, dryrun, registries, use_manifest_namespaces, pre_pull_image, retry_deploy)
Create an EdgeStack from file

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the stack. it must only consist of lowercase alphanumeric characters, hyphens, or underscores as well as start with a letter or number | [required] |
**file** | **std::path::PathBuf** | Content of the Stack file | [required] |
**edge_groups** | **String** | JSON stringified array of Edge Groups ids | [required] |
**deployment_type** | **i32** | deploy type 0 - 'compose', 1 - 'kubernetes' | [required] |
**dryrun** | Option<**String**> | if true, will not create an edge stack, but just will check the settings and return a non-persisted edge stack object |  |
**registries** | Option<**String**> | JSON stringified array of Registry ids to use for this stack |  |
**use_manifest_namespaces** | Option<**bool**> | Uses the manifest's namespaces instead of the default one, relevant only for kube environments |  |
**pre_pull_image** | Option<**bool**> | Pre Pull image |  |
**retry_deploy** | Option<**bool**> | Retry deploy |  |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_create_repository

> models::PortainerEdgeStack edge_stack_create_repository(edgestacks_edge_stack_from_git_repository_payload, dryrun)
Create an EdgeStack from a git repository

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**edgestacks_edge_stack_from_git_repository_payload** | [**EdgestacksEdgeStackFromGitRepositoryPayload**](EdgestacksEdgeStackFromGitRepositoryPayload.md) | stack config | [required] |
**dryrun** | Option<**String**> | if true, will not create an edge stack, but just will check the settings and return a non-persisted edge stack object |  |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_create_string

> models::PortainerEdgeStack edge_stack_create_string(edgestacks_edge_stack_from_string_payload, dryrun)
Create an EdgeStack from a text

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**edgestacks_edge_stack_from_string_payload** | [**EdgestacksEdgeStackFromStringPayload**](EdgestacksEdgeStackFromStringPayload.md) | stack config | [required] |
**dryrun** | Option<**String**> | if true, will not create an edge stack, but just will check the settings and return a non-persisted edge stack object |  |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_delete

> edge_stack_delete(id)
Delete an EdgeStack

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeStack Id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_file

> models::EdgestacksStackFileResponse edge_stack_file(id)
Fetches the stack file for an EdgeStack

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeStack Id | [required] |

### Return type

[**models::EdgestacksStackFileResponse**](edgestacks.stackFileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_inspect

> models::PortainerEdgeStack edge_stack_inspect(id)
Inspect an EdgeStack

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeStack Id | [required] |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_list

> Vec<models::PortainerEdgeStack> edge_stack_list(summarize_statuses)
Fetches the list of EdgeStacks

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**summarize_statuses** | Option<**bool**> | will summarize the statuses |  |

### Return type

[**Vec<models::PortainerEdgeStack>**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_status_update

> models::PortainerEdgeStack edge_stack_status_update(id, edgestacks_update_status_payload)
Update an EdgeStack status

Authorized only if the request is done by an Edge Environment(Endpoint)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeStack Id | [required] |
**edgestacks_update_status_payload** | [**EdgestacksUpdateStatusPayload**](EdgestacksUpdateStatusPayload.md) | EdgeStack status payload | [required] |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edge_stack_update

> models::PortainerEdgeStack edge_stack_update(id, edgestacks_update_edge_stack_payload)
Update an EdgeStack

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | EdgeStack Id | [required] |
**edgestacks_update_edge_stack_payload** | [**EdgestacksUpdateEdgeStackPayload**](EdgestacksUpdateEdgeStackPayload.md) | EdgeStack data | [required] |

### Return type

[**models::PortainerEdgeStack**](portainer.EdgeStack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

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

