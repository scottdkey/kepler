# RegistriesRegistryUpdatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**authentication** | **bool** | Is authentication against this registry enabled | 
**base_url** | Option<**String**> | BaseURL is used for quay registry | [optional]
**ecr** | Option<[**models::PortainerEcrData**](portainer.EcrData.md)> | ECR data | [optional]
**name** | **String** | Name that will be used to identify this registry | 
**password** | Option<**String**> | Password used to authenticate against this registry. required when Authentication is true | [optional]
**quay** | Option<[**models::PortainerQuayRegistryData**](portainer.QuayRegistryData.md)> | Quay data | [optional]
**registry_accesses** | Option<[**std::collections::HashMap<String, models::PortainerRegistryAccessPolicies>**](portainer.RegistryAccessPolicies.md)> | Registry access control | [optional]
**url** | **String** | URL or IP address of the Docker registry | 
**username** | Option<**String**> | Username used to authenticate against this registry. Required when Authentication is true | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


