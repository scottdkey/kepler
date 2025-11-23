# \RolesApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**role_list**](RolesApi.md#role_list) | **GET** /roles | List roles



## role_list

> Vec<models::PortainerRole> role_list()
List roles

List all roles available for use **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::PortainerRole>**](portainer.Role.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

