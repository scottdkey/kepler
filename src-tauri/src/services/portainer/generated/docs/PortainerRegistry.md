# PortainerRegistry

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_token** | Option<**String**> | Stores temporary access token | [optional]
**access_token_expiry** | Option<**i32**> |  | [optional]
**authentication** | Option<**bool**> | Is authentication against this registry enabled | [optional]
**authorized_teams** | Option<**Vec<i32>**> | Deprecated in DBVersion == 18 | [optional]
**authorized_users** | Option<**Vec<i32>**> | Deprecated in DBVersion == 18 | [optional]
**base_url** | Option<**String**> | Base URL, introduced for ProGet registry | [optional]
**ecr** | Option<[**models::PortainerEcrData**](portainer.EcrData.md)> |  | [optional]
**github** | Option<[**models::PortainerGithubRegistryData**](portainer.GithubRegistryData.md)> |  | [optional]
**gitlab** | Option<[**models::PortainerGitlabRegistryData**](portainer.GitlabRegistryData.md)> |  | [optional]
**id** | Option<**i32**> | Registry Identifier | [optional]
**management_configuration** | Option<[**models::PortainerRegistryManagementConfiguration**](portainer.RegistryManagementConfiguration.md)> |  | [optional]
**name** | Option<**String**> | Registry Name | [optional]
**password** | Option<**String**> | Password or SecretAccessKey used to authenticate against this registry | [optional]
**quay** | Option<[**models::PortainerQuayRegistryData**](portainer.QuayRegistryData.md)> |  | [optional]
**registry_accesses** | Option<[**std::collections::HashMap<String, models::PortainerRegistryAccessPolicies>**](portainer.RegistryAccessPolicies.md)> |  | [optional]
**team_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> | Deprecated in DBVersion == 31 | [optional]
**r#type** | Option<[**models::PortainerRegistryType**](portainer.RegistryType.md)> | Registry Type (1 - Quay, 2 - Azure, 3 - Custom, 4 - Gitlab, 5 - ProGet, 6 - DockerHub, 7 - ECR) | [optional]
**url** | Option<**String**> | URL or IP address of the Docker registry | [optional]
**user_access_policies** | Option<[**std::collections::HashMap<String, models::PortainerAccessPolicy>**](portainer.AccessPolicy.md)> | Deprecated fields Deprecated in DBVersion == 31 | [optional]
**username** | Option<**String**> | Username or AccessKeyID used to authenticate against this registry | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


