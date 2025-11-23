# \CustomTemplatesApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**custom_template_create_file**](CustomTemplatesApi.md#custom_template_create_file) | **POST** /custom_templates/create/file | Create a custom template
[**custom_template_create_repository**](CustomTemplatesApi.md#custom_template_create_repository) | **POST** /custom_templates/create/repository | Create a custom template
[**custom_template_create_string**](CustomTemplatesApi.md#custom_template_create_string) | **POST** /custom_templates/create/string | Create a custom template
[**custom_template_delete**](CustomTemplatesApi.md#custom_template_delete) | **DELETE** /custom_templates/{id} | Remove a template
[**custom_template_file**](CustomTemplatesApi.md#custom_template_file) | **GET** /custom_templates/{id}/file | Get Template stack file content.
[**custom_template_git_fetch**](CustomTemplatesApi.md#custom_template_git_fetch) | **PUT** /custom_templates/{id}/git_fetch | Fetch the latest config file content based on custom template's git repository configuration
[**custom_template_inspect**](CustomTemplatesApi.md#custom_template_inspect) | **GET** /custom_templates/{id} | Inspect a custom template
[**custom_template_list**](CustomTemplatesApi.md#custom_template_list) | **GET** /custom_templates | List available custom templates
[**custom_template_update**](CustomTemplatesApi.md#custom_template_update) | **PUT** /custom_templates/{id} | Update a template



## custom_template_create_file

> models::PortainerCustomTemplate custom_template_create_file(title, description, note, platform, r#type, file, logo, variables)
Create a custom template

Create a custom template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**title** | **String** | Title of the template | [required] |
**description** | **String** | Description of the template | [required] |
**note** | **String** | A note that will be displayed in the UI. Supports HTML content | [required] |
**platform** | **i32** | Platform associated to the template (1 - 'linux', 2 - 'windows') | [required] |
**r#type** | **i32** | Type of created stack (1 - swarm, 2 - compose, 3 - kubernetes) | [required] |
**file** | **std::path::PathBuf** | File | [required] |
**logo** | Option<**String**> | URL of the template's logo |  |
**variables** | Option<**String**> | A json array of variables definitions |  |

### Return type

[**models::PortainerCustomTemplate**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_create_repository

> models::PortainerCustomTemplate custom_template_create_repository(customtemplates_custom_template_from_git_repository_payload)
Create a custom template

Create a custom template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**customtemplates_custom_template_from_git_repository_payload** | [**CustomtemplatesCustomTemplateFromGitRepositoryPayload**](CustomtemplatesCustomTemplateFromGitRepositoryPayload.md) | Required when using method=repository | [required] |

### Return type

[**models::PortainerCustomTemplate**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_create_string

> models::PortainerCustomTemplate custom_template_create_string(customtemplates_custom_template_from_file_content_payload)
Create a custom template

Create a custom template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**customtemplates_custom_template_from_file_content_payload** | [**CustomtemplatesCustomTemplateFromFileContentPayload**](CustomtemplatesCustomTemplateFromFileContentPayload.md) | body | [required] |

### Return type

[**models::PortainerCustomTemplate**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_delete

> custom_template_delete(id)
Remove a template

Remove a template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_file

> models::CustomtemplatesFileResponse custom_template_file(id)
Get Template stack file content.

Retrieve the content of the Stack file for the specified custom template **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |

### Return type

[**models::CustomtemplatesFileResponse**](customtemplates.fileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_git_fetch

> models::CustomtemplatesFileResponse custom_template_git_fetch(id)
Fetch the latest config file content based on custom template's git repository configuration

Retrieve details about a template created from git repository method. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |

### Return type

[**models::CustomtemplatesFileResponse**](customtemplates.fileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_inspect

> models::PortainerCustomTemplate custom_template_inspect(id)
Inspect a custom template

Retrieve details about a template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |

### Return type

[**models::PortainerCustomTemplate**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_list

> Vec<models::PortainerCustomTemplate> custom_template_list(r#type, edge)
List available custom templates

List available custom templates. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**r#type** | [**Vec<i32>**](i32.md) | Template types | [required] |
**edge** | Option<**bool**> | Filter by edge templates |  |

### Return type

[**Vec<models::PortainerCustomTemplate>**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## custom_template_update

> models::PortainerCustomTemplate custom_template_update(id, customtemplates_custom_template_update_payload)
Update a template

Update a template. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Template identifier | [required] |
**customtemplates_custom_template_update_payload** | [**CustomtemplatesCustomTemplateUpdatePayload**](CustomtemplatesCustomTemplateUpdatePayload.md) | Template details | [required] |

### Return type

[**models::PortainerCustomTemplate**](portainer.CustomTemplate.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

