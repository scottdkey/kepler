# V1EnvFromSource

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config_map_ref** | Option<[**models::V1ConfigMapEnvSource**](v1.ConfigMapEnvSource.md)> | The ConfigMap to select from +optional | [optional]
**prefix** | Option<**String**> | Optional text to prepend to the name of each environment variable. Must be a C_IDENTIFIER. +optional | [optional]
**secret_ref** | Option<[**models::V1SecretEnvSource**](v1.SecretEnvSource.md)> | The Secret to select from +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


