# V1CsiPersistentVolumeSource

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**controller_expand_secret_ref** | Option<[**models::V1SecretReference**](v1.SecretReference.md)> | controllerExpandSecretRef is a reference to the secret object containing sensitive information to pass to the CSI driver to complete the CSI ControllerExpandVolume call. This field is optional, and may be empty if no secret is required. If the secret object contains more than one secret, all secrets are passed. +optional | [optional]
**controller_publish_secret_ref** | Option<[**models::V1SecretReference**](v1.SecretReference.md)> | controllerPublishSecretRef is a reference to the secret object containing sensitive information to pass to the CSI driver to complete the CSI ControllerPublishVolume and ControllerUnpublishVolume calls. This field is optional, and may be empty if no secret is required. If the secret object contains more than one secret, all secrets are passed. +optional | [optional]
**driver** | Option<**String**> | driver is the name of the driver to use for this volume. Required. | [optional]
**fs_type** | Option<**String**> | fsType to mount. Must be a filesystem type supported by the host operating system. Ex. \"ext4\", \"xfs\", \"ntfs\". +optional | [optional]
**node_expand_secret_ref** | Option<[**models::V1SecretReference**](v1.SecretReference.md)> | nodeExpandSecretRef is a reference to the secret object containing sensitive information to pass to the CSI driver to complete the CSI NodeExpandVolume call. This field is optional, may be omitted if no secret is required. If the secret object contains more than one secret, all secrets are passed. +optional | [optional]
**node_publish_secret_ref** | Option<[**models::V1SecretReference**](v1.SecretReference.md)> | nodePublishSecretRef is a reference to the secret object containing sensitive information to pass to the CSI driver to complete the CSI NodePublishVolume and NodeUnpublishVolume calls. This field is optional, and may be empty if no secret is required. If the secret object contains more than one secret, all secrets are passed. +optional | [optional]
**node_stage_secret_ref** | Option<[**models::V1SecretReference**](v1.SecretReference.md)> | nodeStageSecretRef is a reference to the secret object containing sensitive information to pass to the CSI driver to complete the CSI NodeStageVolume and NodeStageVolume and NodeUnstageVolume calls. This field is optional, and may be empty if no secret is required. If the secret object contains more than one secret, all secrets are passed. +optional | [optional]
**read_only** | Option<**bool**> | readOnly value to pass to ControllerPublishVolumeRequest. Defaults to false (read/write). +optional | [optional]
**volume_attributes** | Option<**std::collections::HashMap<String, String>**> | volumeAttributes of the volume to publish. +optional | [optional]
**volume_handle** | Option<**String**> | volumeHandle is the unique volume name returned by the CSI volume plugin’s CreateVolume to refer to the volume on all subsequent calls. Required. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


