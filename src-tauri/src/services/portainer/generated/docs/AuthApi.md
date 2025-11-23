# \AuthApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**authenticate_user**](AuthApi.md#authenticate_user) | **POST** /auth | Authenticate
[**logout**](AuthApi.md#logout) | **POST** /auth/logout | Logout
[**validate_o_auth**](AuthApi.md#validate_o_auth) | **POST** /auth/oauth/validate | Authenticate with OAuth



## authenticate_user

> models::AuthAuthenticateResponse authenticate_user(auth_authenticate_payload)
Authenticate

**Access policy**: public Use this environment(endpoint) to authenticate against Portainer using a username and password.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**auth_authenticate_payload** | [**AuthAuthenticatePayload**](AuthAuthenticatePayload.md) | Credentials used for authentication | [required] |

### Return type

[**models::AuthAuthenticateResponse**](auth.authenticateResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## logout

> logout()
Logout

**Access policy**: public

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## validate_o_auth

> models::AuthAuthenticateResponse validate_o_auth(auth_oauth_payload)
Authenticate with OAuth

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**auth_oauth_payload** | [**AuthOauthPayload**](AuthOauthPayload.md) | OAuth Credentials used for authentication | [required] |

### Return type

[**models::AuthAuthenticateResponse**](auth.authenticateResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

