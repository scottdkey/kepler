# \DockerApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**docker_container_gpus_inspect**](DockerApi.md#docker_container_gpus_inspect) | **GET** /docker/{environmentId}/containers/{containerId}/gpus | Fetch container gpus data
[**docker_dashboard**](DockerApi.md#docker_dashboard) | **GET** /docker/{environmentId}/dashboard | Get counters for the dashboard
[**docker_images_list**](DockerApi.md#docker_images_list) | **GET** /docker/{environmentId}/images | Fetch images



## docker_container_gpus_inspect

> models::ContainersContainerGpusResponse docker_container_gpus_inspect(environment_id, container_id)
Fetch container gpus data

**Access policy**:

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**environment_id** | **i32** | Environment identifier | [required] |
**container_id** | **i32** | Container identifier | [required] |

### Return type

[**models::ContainersContainerGpusResponse**](containers.containerGpusResponse.md)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## docker_dashboard

> models::DockerDashboardResponse docker_dashboard(environment_id)
Get counters for the dashboard

**Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**environment_id** | **i32** | Environment identifier | [required] |

### Return type

[**models::DockerDashboardResponse**](docker.dashboardResponse.md)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## docker_images_list

> Vec<models::ImagesImageResponse> docker_images_list(environment_id, with_usage)
Fetch images

**Access policy**:

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**environment_id** | **i32** | Environment identifier | [required] |
**with_usage** | Option<**bool**> | Include image usage information |  |

### Return type

[**Vec<models::ImagesImageResponse>**](images.ImageResponse.md)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

