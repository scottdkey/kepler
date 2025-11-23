# V1ResourceQuotaStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**hard** | Option<[**std::collections::HashMap<String, models::ResourceQuantity>**](resource.Quantity.md)> | Hard is the set of enforced hard limits for each named resource. More info: https://kubernetes.io/docs/concepts/policy/resource-quotas/ +optional | [optional]
**used** | Option<[**std::collections::HashMap<String, models::ResourceQuantity>**](resource.Quantity.md)> | Used is the current observed total usage of the resource in the namespace. +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


