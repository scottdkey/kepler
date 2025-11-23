# \LdapApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**l_dap_check**](LdapApi.md#l_dap_check) | **POST** /ldap/check | Test LDAP connectivity



## l_dap_check

> l_dap_check(ldap_check_payload)
Test LDAP connectivity

Test LDAP connectivity using LDAP details **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ldap_check_payload** | [**LdapCheckPayload**](LdapCheckPayload.md) | details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

