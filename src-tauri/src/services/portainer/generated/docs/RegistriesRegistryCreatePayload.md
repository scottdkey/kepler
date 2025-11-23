# RegistriesRegistryCreatePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**authentication** | **bool** | Is authentication against this registry enabled | 
**base_url** | Option<**String**> | BaseURL required for ProGet registry | [optional]
**ecr** | Option<[**models::PortainerEcrData**](portainer.EcrData.md)> | ECR specific details, required when type = 7 | [optional]
**gitlab** | Option<[**models::PortainerGitlabRegistryData**](portainer.GitlabRegistryData.md)> | Gitlab specific details, required when type = 4 | [optional]
**name** | **String** | Name that will be used to identify this registry | 
**password** | Option<**String**> | Password used to authenticate against this registry. required when Authentication is true | [optional]
**quay** | Option<[**models::PortainerQuayRegistryData**](portainer.QuayRegistryData.md)> | Quay specific details, required when type = 1 | [optional]
**r#type** | [**models::PortainerRegistryType**](portainer.RegistryType.md) | Registry Type. Valid values are:  1 (Quay.io),  2 (Azure container registry),  3 (custom registry),  4 (Gitlab registry),  5 (ProGet registry),  6 (DockerHub)  7 (ECR) | 
**url** | **String** | URL or IP address of the Docker registry | 
**username** | Option<**String**> | Username used to authenticate against this registry. Required when Authentication is true | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


