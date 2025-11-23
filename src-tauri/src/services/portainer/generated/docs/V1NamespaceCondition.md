# V1NamespaceCondition

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**last_transition_time** | Option<**String**> | Last time the condition transitioned from one status to another. +optional | [optional]
**message** | Option<**String**> | Human-readable message indicating details about last transition. +optional | [optional]
**reason** | Option<**String**> | Unique, one-word, CamelCase reason for the condition's last transition. +optional | [optional]
**status** | Option<[**models::K8sIoApiCoreV1ConditionStatus**](k8s_io_api_core_v1.ConditionStatus.md)> | Status of the condition, one of True, False, Unknown. | [optional]
**r#type** | Option<[**models::V1NamespaceConditionType**](v1.NamespaceConditionType.md)> | Type of namespace controller condition. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


