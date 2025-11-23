# KubernetesK8sPersistentVolume

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_modes** | Option<[**Vec<models::V1PersistentVolumeAccessMode>**](v1.PersistentVolumeAccessMode.md)> |  | [optional]
**annotations** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**capacity** | Option<[**std::collections::HashMap<String, models::ResourceQuantity>**](resource.Quantity.md)> |  | [optional]
**claim_ref** | Option<[**models::V1ObjectReference**](v1.ObjectReference.md)> |  | [optional]
**csi** | Option<[**models::V1CsiPersistentVolumeSource**](v1.CSIPersistentVolumeSource.md)> |  | [optional]
**name** | Option<**String**> |  | [optional]
**persistent_volume_reclaim_policy** | Option<[**models::V1PersistentVolumeReclaimPolicy**](v1.PersistentVolumeReclaimPolicy.md)> |  | [optional]
**storage_class_name** | Option<**String**> |  | [optional]
**volume_mode** | Option<[**models::V1PersistentVolumeMode**](v1.PersistentVolumeMode.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


