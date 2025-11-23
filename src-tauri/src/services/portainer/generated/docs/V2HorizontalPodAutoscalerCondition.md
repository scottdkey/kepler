# V2HorizontalPodAutoscalerCondition

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**last_transition_time** | Option<**String**> | lastTransitionTime is the last time the condition transitioned from one status to another +optional | [optional]
**message** | Option<**String**> | message is a human-readable explanation containing details about the transition +optional | [optional]
**reason** | Option<**String**> | reason is the reason for the condition's last transition. +optional | [optional]
**status** | Option<[**models::K8sIoApiCoreV1ConditionStatus**](k8s_io_api_core_v1.ConditionStatus.md)> | status is the status of the condition (True, False, Unknown) | [optional]
**r#type** | Option<[**models::V2HorizontalPodAutoscalerConditionType**](v2.HorizontalPodAutoscalerConditionType.md)> | type describes the current condition | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


