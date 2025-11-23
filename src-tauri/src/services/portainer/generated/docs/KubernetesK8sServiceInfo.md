# KubernetesK8sServiceInfo

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allocate_load_balancer_node_ports** | Option<**bool**> |  | [optional]
**annotations** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**applications** | Option<[**Vec<models::KubernetesK8sApplication>**](kubernetes.K8sApplication.md)> | serviceList screen | [optional]
**cluster_ips** | Option<**Vec<String>**> |  | [optional]
**creation_date** | Option<**String**> |  | [optional]
**external_ips** | Option<**Vec<String>**> |  | [optional]
**external_name** | Option<**String**> |  | [optional]
**ingress_status** | Option<[**Vec<models::KubernetesK8sServiceIngress>**](kubernetes.K8sServiceIngress.md)> |  | [optional]
**labels** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**namespace** | Option<**String**> |  | [optional]
**ports** | Option<[**Vec<models::KubernetesK8sServicePort>**](kubernetes.K8sServicePort.md)> |  | [optional]
**selector** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**r#type** | Option<**String**> |  | [optional]
**uid** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


