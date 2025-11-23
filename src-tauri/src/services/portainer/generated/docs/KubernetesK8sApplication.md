# KubernetesK8sApplication

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**annotations** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**application_owner** | Option<**String**> |  | [optional]
**application_type** | Option<**String**> |  | [optional]
**configurations** | Option<[**Vec<models::KubernetesConfiguration>**](kubernetes.Configuration.md)> |  | [optional]
**containers** | Option<[**Vec<serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**creation_date** | Option<**String**> |  | [optional]
**custom_resource_metadata** | Option<[**models::KubernetesCustomResourceMetadata**](kubernetes.CustomResourceMetadata.md)> |  | [optional]
**deployment_type** | Option<**String**> |  | [optional]
**horizontal_pod_autoscaler** | Option<[**models::V2HorizontalPodAutoscaler**](v2.HorizontalPodAutoscaler.md)> |  | [optional]
**id** | Option<**String**> |  | [optional]
**image** | Option<**String**> |  | [optional]
**kind** | Option<**String**> |  | [optional]
**labels** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**load_balancer_ip_address** | Option<**String**> |  | [optional]
**match_labels** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**metadata** | Option<[**models::KubernetesMetadata**](kubernetes.Metadata.md)> |  | [optional]
**name** | Option<**String**> |  | [optional]
**namespace** | Option<**String**> |  | [optional]
**pods** | Option<[**Vec<models::KubernetesPod>**](kubernetes.Pod.md)> |  | [optional]
**published_ports** | Option<[**Vec<models::KubernetesPublishedPort>**](kubernetes.PublishedPort.md)> |  | [optional]
**resource** | Option<[**models::KubernetesK8sApplicationResource**](kubernetes.K8sApplicationResource.md)> |  | [optional]
**resource_pool** | Option<**String**> |  | [optional]
**running_pods_count** | Option<**i32**> |  | [optional]
**service_id** | Option<**String**> |  | [optional]
**service_name** | Option<**String**> |  | [optional]
**service_type** | Option<**String**> |  | [optional]
**services** | Option<[**Vec<models::V1Service>**](v1.Service.md)> |  | [optional]
**stack_id** | Option<**String**> |  | [optional]
**stack_name** | Option<**String**> |  | [optional]
**status** | Option<**String**> |  | [optional]
**total_pods_count** | Option<**i32**> |  | [optional]
**uid** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


