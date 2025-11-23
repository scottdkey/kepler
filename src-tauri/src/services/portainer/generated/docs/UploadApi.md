# \UploadApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**upload_tls**](UploadApi.md#upload_tls) | **POST** /upload/tls/{certificate} | Upload TLS files



## upload_tls

> upload_tls(certificate, folder, file)
Upload TLS files

Use this environment(endpoint) to upload TLS files. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**certificate** | **String** | TLS file type. Valid values are 'ca', 'cert' or 'key'. | [required] |
**folder** | **String** | Folder where the TLS file will be stored. Will be created if not existing | [required] |
**file** | **std::path::PathBuf** | The file to upload | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

