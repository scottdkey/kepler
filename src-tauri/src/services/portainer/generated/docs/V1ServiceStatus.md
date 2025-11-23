# V1ServiceStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**conditions** | Option<[**Vec<models::V1Condition>**](v1.Condition.md)> | Current service state +optional +patchMergeKey=type +patchStrategy=merge +listType=map +listMapKey=type | [optional]
**load_balancer** | Option<[**models::V1LoadBalancerStatus**](v1.LoadBalancerStatus.md)> | LoadBalancer contains the current status of the load-balancer, if one is present. +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


