# KubernetesK8sPersistentVolumeClaim

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_modes** | Option<[**Vec<models::V1PersistentVolumeAccessMode>**](v1.PersistentVolumeAccessMode.md)> |  | [optional]
**creation_date** | Option<**String**> |  | [optional]
**id** | Option<**String**> |  | [optional]
**labels** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**namespace** | Option<**String**> |  | [optional]
**owning_applications** | Option<[**Vec<models::KubernetesK8sApplication>**](kubernetes.K8sApplication.md)> |  | [optional]
**phase** | Option<[**models::V1PersistentVolumeClaimPhase**](v1.PersistentVolumeClaimPhase.md)> |  | [optional]
**resources_requests** | Option<[**std::collections::HashMap<String, models::ResourceQuantity>**](resource.Quantity.md)> |  | [optional]
**storage** | Option<**i32**> |  | [optional]
**storage_class** | Option<**String**> |  | [optional]
**volume_mode** | Option<[**models::V1PersistentVolumeMode**](v1.PersistentVolumeMode.md)> |  | [optional]
**volume_name** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


