# \SettingsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**settings_inspect**](SettingsApi.md#settings_inspect) | **GET** /settings | Retrieve Portainer settings
[**settings_public**](SettingsApi.md#settings_public) | **GET** /settings/public | Retrieve Portainer public settings
[**settings_update**](SettingsApi.md#settings_update) | **PUT** /settings | Update Portainer settings



## settings_inspect

> models::PortainerSettings settings_inspect()
Retrieve Portainer settings

Retrieve Portainer settings. **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PortainerSettings**](portainer.Settings.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## settings_public

> models::SettingsPublicSettingsResponse settings_public()
Retrieve Portainer public settings

Retrieve public settings. Returns a small set of settings that are not reserved to administrators only. **Access policy**: public

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::SettingsPublicSettingsResponse**](settings.publicSettingsResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## settings_update

> models::PortainerSettings settings_update(settings_settings_update_payload)
Update Portainer settings

Update Portainer settings. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**settings_settings_update_payload** | [**SettingsSettingsUpdatePayload**](SettingsSettingsUpdatePayload.md) | New settings | [required] |

### Return type

[**models::PortainerSettings**](portainer.Settings.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

