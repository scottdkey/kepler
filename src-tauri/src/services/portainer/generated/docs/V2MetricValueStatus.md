# V2MetricValueStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**average_utilization** | Option<**i32**> | currentAverageUtilization is the current value of the average of the resource metric across all relevant pods, represented as a percentage of the requested value of the resource for the pods. +optional | [optional]
**average_value** | Option<[**models::ResourceQuantity**](resource.Quantity.md)> | averageValue is the current value of the average of the metric across all relevant pods (as a quantity) +optional | [optional]
**value** | Option<[**models::ResourceQuantity**](resource.Quantity.md)> | value is the current value of the metric (as a quantity). +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


