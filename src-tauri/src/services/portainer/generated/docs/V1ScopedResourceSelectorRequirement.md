# V1ScopedResourceSelectorRequirement

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**operator** | Option<[**models::V1ScopeSelectorOperator**](v1.ScopeSelectorOperator.md)> | Represents a scope's relationship to a set of values. Valid operators are In, NotIn, Exists, DoesNotExist. | [optional]
**scope_name** | Option<[**models::V1ResourceQuotaScope**](v1.ResourceQuotaScope.md)> | The name of the scope that the selector applies to. | [optional]
**values** | Option<**Vec<String>**> | An array of string values. If the operator is In or NotIn, the values array must be non-empty. If the operator is Exists or DoesNotExist, the values array must be empty. This array is replaced during a strategic merge patch. +optional +listType=atomic | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


