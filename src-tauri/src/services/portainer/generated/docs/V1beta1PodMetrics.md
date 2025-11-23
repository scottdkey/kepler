# V1beta1PodMetrics

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_version** | Option<**String**> | APIVersion defines the versioned schema of this representation of an object. Servers should convert recognized schemas to the latest internal value, and may reject unrecognized values. More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#resources +optional | [optional]
**containers** | Option<[**Vec<models::V1beta1ContainerMetrics>**](v1beta1.ContainerMetrics.md)> | Metrics for all containers are collected within the same time window. +listType=atomic | [optional]
**kind** | Option<**String**> | Kind is a string value representing the REST resource this object represents. Servers may infer this from the endpoint the client submits requests to. Cannot be updated. In CamelCase. More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#types-kinds +optional | [optional]
**metadata** | Option<[**models::V1ObjectMeta**](v1.ObjectMeta.md)> | Standard object's metadata. More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#metadata +optional | [optional]
**timestamp** | Option<**String**> | The following fields define time interval from which metrics were collected from the interval [Timestamp-Window, Timestamp]. | [optional]
**window** | Option<[**models::V1Duration**](v1.Duration.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


