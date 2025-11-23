# \GitopsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**git_operation_repo_file_preview**](GitopsApi.md#git_operation_repo_file_preview) | **POST** /gitops/repo/file/preview | preview the content of target file in the git repository



## git_operation_repo_file_preview

> models::GitopsFileResponse git_operation_repo_file_preview(gitops_repository_file_preview_payload)
preview the content of target file in the git repository

Retrieve the compose file content based on git repository configuration **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**gitops_repository_file_preview_payload** | [**GitopsRepositoryFilePreviewPayload**](GitopsRepositoryFilePreviewPayload.md) | Template details | [required] |

### Return type

[**models::GitopsFileResponse**](gitops.fileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

