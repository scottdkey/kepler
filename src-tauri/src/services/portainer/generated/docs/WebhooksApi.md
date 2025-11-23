# \WebhooksApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**webhooks_get**](WebhooksApi.md#webhooks_get) | **GET** /webhooks | List webhooks
[**webhooks_id_delete**](WebhooksApi.md#webhooks_id_delete) | **DELETE** /webhooks/{id} | Delete a webhook
[**webhooks_id_post**](WebhooksApi.md#webhooks_id_post) | **POST** /webhooks/{id} | Execute a webhook
[**webhooks_id_put**](WebhooksApi.md#webhooks_id_put) | **PUT** /webhooks/{id} | Update a webhook
[**webhooks_post**](WebhooksApi.md#webhooks_post) | **POST** /webhooks | Create a webhook



## webhooks_get

> Vec<models::PortainerWebhook> webhooks_get(filters)
List webhooks

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**filters** | Option<**String**> | Filters (json-string) |  |

### Return type

[**Vec<models::PortainerWebhook>**](portainer.Webhook.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_id_delete

> webhooks_id_delete(id)
Delete a webhook

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Webhook id | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_id_post

> webhooks_id_post(id)
Execute a webhook

Acts on a passed in token UUID to restart the docker service **Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Webhook token | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_id_put

> models::PortainerWebhook webhooks_id_put(id, webhooks_webhook_update_payload)
Update a webhook

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Webhook id | [required] |
**webhooks_webhook_update_payload** | [**WebhooksWebhookUpdatePayload**](WebhooksWebhookUpdatePayload.md) | Webhook data | [required] |

### Return type

[**models::PortainerWebhook**](portainer.Webhook.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_post

> models::PortainerWebhook webhooks_post(webhooks_webhook_create_payload)
Create a webhook

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhooks_webhook_create_payload** | [**WebhooksWebhookCreatePayload**](WebhooksWebhookCreatePayload.md) | Webhook data | [required] |

### Return type

[**models::PortainerWebhook**](portainer.Webhook.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

