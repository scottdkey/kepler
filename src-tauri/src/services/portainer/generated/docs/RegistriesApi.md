# \RegistriesApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**registry_configure**](RegistriesApi.md#registry_configure) | **POST** /registries/{id}/configure | Configures a registry
[**registry_create**](RegistriesApi.md#registry_create) | **POST** /registries | Create a new registry
[**registry_delete**](RegistriesApi.md#registry_delete) | **DELETE** /registries/{id} | Remove a registry
[**registry_inspect**](RegistriesApi.md#registry_inspect) | **GET** /registries/{id} | Inspect a registry
[**registry_list**](RegistriesApi.md#registry_list) | **GET** /registries | List Registries
[**registry_update**](RegistriesApi.md#registry_update) | **PUT** /registries/{id} | Update a registry



## registry_configure

> registry_configure(id, registries_registry_configure_payload)
Configures a registry

Configures a registry. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Registry identifier | [required] |
**registries_registry_configure_payload** | [**RegistriesRegistryConfigurePayload**](RegistriesRegistryConfigurePayload.md) | Registry configuration | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## registry_create

> models::PortainerRegistry registry_create(registries_registry_create_payload)
Create a new registry

Create a new registry. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**registries_registry_create_payload** | [**RegistriesRegistryCreatePayload**](RegistriesRegistryCreatePayload.md) | Registry details | [required] |

### Return type

[**models::PortainerRegistry**](portainer.Registry.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## registry_delete

> registry_delete(id)
Remove a registry

Remove a registry **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Registry identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## registry_inspect

> models::PortainerRegistry registry_inspect(id)
Inspect a registry

Retrieve details about a registry. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Registry identifier | [required] |

### Return type

[**models::PortainerRegistry**](portainer.Registry.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## registry_list

> Vec<models::PortainerRegistry> registry_list()
List Registries

List all registries based on the current user authorizations. Will return all registries if using an administrator account otherwise it will only return authorized registries. **Access policy**: restricted

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerRegistry>**](portainer.Registry.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## registry_update

> models::PortainerRegistry registry_update(id, registries_registry_update_payload)
Update a registry

Update a registry **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Registry identifier | [required] |
**registries_registry_update_payload** | [**RegistriesRegistryUpdatePayload**](RegistriesRegistryUpdatePayload.md) | Registry details | [required] |

### Return type

[**models::PortainerRegistry**](portainer.Registry.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

