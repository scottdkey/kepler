# V1EnvVarSource

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**config_map_key_ref** | Option<[**models::V1ConfigMapKeySelector**](v1.ConfigMapKeySelector.md)> | Selects a key of a ConfigMap. +optional | [optional]
**field_ref** | Option<[**models::V1ObjectFieldSelector**](v1.ObjectFieldSelector.md)> | Selects a field of the pod: supports metadata.name, metadata.namespace, `metadata.labels['<KEY>']`, `metadata.annotations['<KEY>']`, spec.nodeName, spec.serviceAccountName, status.hostIP, status.podIP, status.podIPs. +optional | [optional]
**resource_field_ref** | Option<[**models::V1ResourceFieldSelector**](v1.ResourceFieldSelector.md)> | Selects a resource of the container: only resources limits and requests (limits.cpu, limits.memory, limits.ephemeral-storage, requests.cpu, requests.memory and requests.ephemeral-storage) are currently supported. +optional | [optional]
**secret_key_ref** | Option<[**models::V1SecretKeySelector**](v1.SecretKeySelector.md)> | Selects a key of a secret in the pod's namespace +optional | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


