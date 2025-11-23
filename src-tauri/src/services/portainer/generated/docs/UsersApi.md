# \UsersApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**current_user_inspect**](UsersApi.md#current_user_inspect) | **GET** /users/me | Inspect the current user user
[**user_admin_check**](UsersApi.md#user_admin_check) | **GET** /users/admin/check | Check administrator account existence
[**user_admin_init**](UsersApi.md#user_admin_init) | **POST** /users/admin/init | Initialize administrator account
[**user_create**](UsersApi.md#user_create) | **POST** /users | Create a new user
[**user_delete**](UsersApi.md#user_delete) | **DELETE** /users/{id} | Remove a user
[**user_generate_api_key**](UsersApi.md#user_generate_api_key) | **POST** /users/{id}/tokens | Generate an API key for a user
[**user_get_api_keys**](UsersApi.md#user_get_api_keys) | **GET** /users/{id}/tokens | Get all API keys for a user
[**user_inspect**](UsersApi.md#user_inspect) | **GET** /users/{id} | Inspect a user
[**user_list**](UsersApi.md#user_list) | **GET** /users | List users
[**user_memberships_inspect**](UsersApi.md#user_memberships_inspect) | **GET** /users/{id}/memberships | Inspect a user memberships
[**user_remove_api_key**](UsersApi.md#user_remove_api_key) | **DELETE** /users/{id}/tokens/{keyID} | Remove an api-key associated to a user
[**user_update**](UsersApi.md#user_update) | **PUT** /users/{id} | Update a user
[**user_update_password**](UsersApi.md#user_update_password) | **PUT** /users/{id}/passwd | Update password for a user



## current_user_inspect

> models::PortainerUser current_user_inspect()
Inspect the current user user

Retrieve details about the current  user. User passwords are filtered out, and should never be accessible. **Access policy**: authenticated

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::PortainerUser**](portainer.User.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_admin_check

> user_admin_check()
Check administrator account existence

Check if an administrator account exists in the database. **Access policy**: public

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_admin_init

> models::PortainerUser user_admin_init(users_admin_init_payload)
Initialize administrator account

Initialize the 'admin' user account. **Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**users_admin_init_payload** | [**UsersAdminInitPayload**](UsersAdminInitPayload.md) | User details | [required] |

### Return type

[**models::PortainerUser**](portainer.User.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_create

> models::PortainerUser user_create(users_user_create_payload)
Create a new user

Create a new Portainer user. Only administrators can create users. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**users_user_create_payload** | [**UsersUserCreatePayload**](UsersUserCreatePayload.md) | User details | [required] |

### Return type

[**models::PortainerUser**](portainer.User.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_delete

> user_delete(id)
Remove a user

Remove a user. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_generate_api_key

> models::UsersAccessTokenResponse user_generate_api_key(id, users_user_access_token_create_payload)
Generate an API key for a user

Generates an API key for a user. Only the calling user can generate a token for themselves. Password is required only for internal authentication. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |
**users_user_access_token_create_payload** | [**UsersUserAccessTokenCreatePayload**](UsersUserAccessTokenCreatePayload.md) | details | [required] |

### Return type

[**models::UsersAccessTokenResponse**](users.accessTokenResponse.md)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_get_api_keys

> Vec<models::PortainerApiKey> user_get_api_keys(id)
Get all API keys for a user

Gets all API keys for a user. Only the calling user or admin can retrieve api-keys. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |

### Return type

[**Vec<models::PortainerApiKey>**](portainer.APIKey.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_inspect

> models::PortainerUser user_inspect(id)
Inspect a user

Retrieve details about a user. User passwords are filtered out, and should never be accessible. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |

### Return type

[**models::PortainerUser**](portainer.User.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_list

> Vec<models::PortainerUser> user_list(environment_id)
List users

List Portainer users. Non-administrator users will only be able to list other non-administrator user accounts. User passwords are filtered out, and should never be accessible. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**environment_id** | Option<**i32**> | Identifier of the environment(endpoint) that will be used to filter the authorized users |  |

### Return type

[**Vec<models::PortainerUser>**](portainer.User.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_memberships_inspect

> models::PortainerTeamMembership user_memberships_inspect(id)
Inspect a user memberships

Inspect a user memberships. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |

### Return type

[**models::PortainerTeamMembership**](portainer.TeamMembership.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_remove_api_key

> user_remove_api_key(id, key_id)
Remove an api-key associated to a user

Remove an api-key associated to a user.. Only the calling user or admin can remove api-key. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |
**key_id** | **i32** | Api Key identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_update

> models::PortainerUser user_update(id, users_user_update_payload)
Update a user

Update user details. A regular user account can only update his details. A regular user account cannot change their username or role. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |
**users_user_update_payload** | [**UsersUserUpdatePayload**](UsersUserUpdatePayload.md) | User details | [required] |

### Return type

[**models::PortainerUser**](portainer.User.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_update_password

> user_update_password(id, users_user_update_password_payload)
Update password for a user

Update password for the specified user. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | identifier | [required] |
**users_user_update_password_payload** | [**UsersUserUpdatePasswordPayload**](UsersUserUpdatePasswordPayload.md) | details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

