# V2MetricStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**container_resource** | Option<[**models::V2ContainerResourceMetricStatus**](v2.ContainerResourceMetricStatus.md)> | container resource refers to a resource metric (such as those specified in requests and limits) known to Kubernetes describing a single container in each pod in the current scale target (e.g. CPU or memory). Such metrics are built in to Kubernetes, and have special scaling options on top of those available to normal per-pod metrics using the \"pods\" source. +optional | [optional]
**external** | Option<[**models::V2ExternalMetricStatus**](v2.ExternalMetricStatus.md)> | external refers to a global metric that is not associated with any Kubernetes object. It allows autoscaling based on information coming from components running outside of cluster (for example length of queue in cloud messaging service, or QPS from loadbalancer running outside of cluster). +optional | [optional]
**object** | Option<[**models::V2ObjectMetricStatus**](v2.ObjectMetricStatus.md)> | object refers to a metric describing a single kubernetes object (for example, hits-per-second on an Ingress object). +optional | [optional]
**pods** | Option<[**models::V2PodsMetricStatus**](v2.PodsMetricStatus.md)> | pods refers to a metric describing each pod in the current scale target (for example, transactions-processed-per-second).  The values will be averaged together before being compared to the target value. +optional | [optional]
**resource** | Option<[**models::V2ResourceMetricStatus**](v2.ResourceMetricStatus.md)> | resource refers to a resource metric (such as those specified in requests and limits) known to Kubernetes describing each pod in the current scale target (e.g. CPU or memory). Such metrics are built in to Kubernetes, and have special scaling options on top of those available to normal per-pod metrics using the \"pods\" source. +optional | [optional]
**r#type** | Option<[**models::V2MetricSourceType**](v2.MetricSourceType.md)> | type is the type of metric source.  It will be one of \"ContainerResource\", \"External\", \"Object\", \"Pods\" or \"Resource\", each corresponds to a matching field in the object. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


