# V1HttpGetAction

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**host** | Option<**String**> | Host name to connect to, defaults to the pod IP. You probably want to set \"Host\" in httpHeaders instead. +optional | [optional]
**http_headers** | Option<[**Vec<models::V1HttpHeader>**](v1.HTTPHeader.md)> | Custom headers to set in the request. HTTP allows repeated headers. +optional +listType=atomic | [optional]
**path** | Option<**String**> | Path to access on the HTTP server. +optional | [optional]
**port** | Option<[**models::IntstrIntOrString**](intstr.IntOrString.md)> | Name or number of the port to access on the container. Number must be in the range 1 to 65535. Name must be an IANA_SVC_NAME. | [optional]
**scheme** | Option<[**models::V1UriScheme**](v1.URIScheme.md)> | Scheme to use for connecting to the host. Defaults to HTTP. +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


