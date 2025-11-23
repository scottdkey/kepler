# V1LifecycleHandler

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**exec** | Option<[**models::V1ExecAction**](v1.ExecAction.md)> | Exec specifies a command to execute in the container. +optional | [optional]
**http_get** | Option<[**models::V1HttpGetAction**](v1.HTTPGetAction.md)> | HTTPGet specifies an HTTP GET request to perform. +optional | [optional]
**sleep** | Option<[**models::V1SleepAction**](v1.SleepAction.md)> | Sleep represents a duration that the container should sleep. +featureGate=PodLifecycleSleepAction +optional | [optional]
**tcp_socket** | Option<[**models::V1TcpSocketAction**](v1.TCPSocketAction.md)> | Deprecated. TCPSocket is NOT supported as a LifecycleHandler and kept for backward compatibility. There is no validation of this field and lifecycle hooks will fail at runtime when it is specified. +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


