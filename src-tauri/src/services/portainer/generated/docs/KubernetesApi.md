# \KubernetesApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_kubernetes_ingress**](KubernetesApi.md#create_kubernetes_ingress) | **POST** /kubernetes/{id}/namespaces/{namespace}/ingresses | Create an Ingress
[**create_kubernetes_namespace**](KubernetesApi.md#create_kubernetes_namespace) | **POST** /kubernetes/{id}/namespaces | Create a namespace
[**create_kubernetes_service**](KubernetesApi.md#create_kubernetes_service) | **POST** /kubernetes/{id}/namespaces/{namespace}/services | Create a service
[**delete_cluster_role_bindings**](KubernetesApi.md#delete_cluster_role_bindings) | **POST** /kubernetes/{id}/cluster_role_bindings/delete | Delete cluster role bindings
[**delete_cluster_roles**](KubernetesApi.md#delete_cluster_roles) | **POST** /kubernetes/{id}/cluster_roles/delete | Delete cluster roles
[**delete_cron_jobs**](KubernetesApi.md#delete_cron_jobs) | **POST** /kubernetes/{id}/cron_jobs/delete | Delete Cron Jobs
[**delete_jobs**](KubernetesApi.md#delete_jobs) | **POST** /kubernetes/{id}/jobs/delete | Delete Jobs
[**delete_kubernetes_ingresses**](KubernetesApi.md#delete_kubernetes_ingresses) | **POST** /kubernetes/{id}/ingresses/delete | Delete one or more Ingresses
[**delete_kubernetes_namespace**](KubernetesApi.md#delete_kubernetes_namespace) | **DELETE** /kubernetes/{id}/namespaces | Delete a kubernetes namespace
[**delete_kubernetes_services**](KubernetesApi.md#delete_kubernetes_services) | **POST** /kubernetes/{id}/services/delete | Delete services
[**delete_role_bindings**](KubernetesApi.md#delete_role_bindings) | **POST** /kubernetes/{id}/role_bindings/delete | Delete role bindings
[**delete_roles**](KubernetesApi.md#delete_roles) | **POST** /kubernetes/{id}/roles/delete | Delete roles
[**delete_service_accounts**](KubernetesApi.md#delete_service_accounts) | **POST** /kubernetes/{id}/service_accounts/delete | Delete service accounts
[**describe_resource**](KubernetesApi.md#describe_resource) | **GET** /kubernetes/{id}/describe | Get a description of a kubernetes resource
[**get_all_kubernetes_applications**](KubernetesApi.md#get_all_kubernetes_applications) | **GET** /kubernetes/{id}/applications | Get a list of applications across all namespaces in the cluster. If the nodeName is provided, it will return the applications running on that node.
[**get_all_kubernetes_applications_count**](KubernetesApi.md#get_all_kubernetes_applications_count) | **GET** /kubernetes/{id}/applications/count | Get Applications count
[**get_all_kubernetes_cluster_ingresses**](KubernetesApi.md#get_all_kubernetes_cluster_ingresses) | **GET** /kubernetes/{id}/ingresses | Get kubernetes ingresses at the cluster level
[**get_all_kubernetes_cluster_ingresses_count**](KubernetesApi.md#get_all_kubernetes_cluster_ingresses_count) | **GET** /kubernetes/{id}/ingresses/count | Get Ingresses count
[**get_all_kubernetes_cluster_role_bindings**](KubernetesApi.md#get_all_kubernetes_cluster_role_bindings) | **GET** /kubernetes/{id}/clusterrolebindings | Get a list of kubernetes cluster role bindings
[**get_all_kubernetes_cluster_roles**](KubernetesApi.md#get_all_kubernetes_cluster_roles) | **GET** /kubernetes/{id}/clusterroles | Get a list of kubernetes cluster roles
[**get_all_kubernetes_config_maps**](KubernetesApi.md#get_all_kubernetes_config_maps) | **GET** /kubernetes/{id}/configmaps | Get a list of ConfigMaps
[**get_all_kubernetes_config_maps_count**](KubernetesApi.md#get_all_kubernetes_config_maps_count) | **GET** /kubernetes/{id}/configmaps/count | Get ConfigMaps count
[**get_all_kubernetes_events**](KubernetesApi.md#get_all_kubernetes_events) | **GET** /kubernetes/{id}/events | Gets kubernetes events
[**get_all_kubernetes_ingress_controllers**](KubernetesApi.md#get_all_kubernetes_ingress_controllers) | **GET** /kubernetes/{id}/ingresscontrollers | Get a list of ingress controllers
[**get_all_kubernetes_ingresses**](KubernetesApi.md#get_all_kubernetes_ingresses) | **GET** /kubernetes/{id}/namespaces/{namespace}/ingresses | Get a list of Ingresses
[**get_all_kubernetes_services_count**](KubernetesApi.md#get_all_kubernetes_services_count) | **GET** /kubernetes/{id}/services/count | Get services count
[**get_all_kubernetes_volumes**](KubernetesApi.md#get_all_kubernetes_volumes) | **GET** /kubernetes/{id}/volumes | Get Kubernetes volumes within the given Portainer environment
[**get_all_kubernetes_volumes_count**](KubernetesApi.md#get_all_kubernetes_volumes_count) | **GET** /kubernetes/{id}/volumes/count | Get the total number of kubernetes volumes within the given Portainer environment.
[**get_applications_resources**](KubernetesApi.md#get_applications_resources) | **GET** /kubernetes/{id}/metrics/applications_resources | Get the total resource requests and limits of all applications
[**get_kubernetes_config**](KubernetesApi.md#get_kubernetes_config) | **GET** /kubernetes/config | Generate a kubeconfig file
[**get_kubernetes_config_map**](KubernetesApi.md#get_kubernetes_config_map) | **GET** /kubernetes/{id}/namespaces/{namespace}/configmaps/{configmap} | Get a ConfigMap
[**get_kubernetes_cron_jobs**](KubernetesApi.md#get_kubernetes_cron_jobs) | **GET** /kubernetes/{id}/cron_jobs | Get a list of kubernetes Cron Jobs
[**get_kubernetes_dashboard**](KubernetesApi.md#get_kubernetes_dashboard) | **GET** /kubernetes/{id}/dashboard | Get the dashboard summary data
[**get_kubernetes_events_for_namespace**](KubernetesApi.md#get_kubernetes_events_for_namespace) | **GET** /kubernetes/{id}/namespaces/{namespace}/events | Gets kubernetes events for namespace
[**get_kubernetes_ingress**](KubernetesApi.md#get_kubernetes_ingress) | **GET** /kubernetes/{id}/namespaces/{namespace}/ingresses/{ingress} | Get an Ingress by name
[**get_kubernetes_ingress_controllers_by_namespace**](KubernetesApi.md#get_kubernetes_ingress_controllers_by_namespace) | **GET** /kubernetes/{id}/namespaces/{namespace}/ingresscontrollers | Get a list ingress controllers by namespace
[**get_kubernetes_jobs**](KubernetesApi.md#get_kubernetes_jobs) | **GET** /kubernetes/{id}/jobs | Get a list of kubernetes Jobs
[**get_kubernetes_max_resource_limits**](KubernetesApi.md#get_kubernetes_max_resource_limits) | **GET** /kubernetes/{id}/max_resource_limits | Get max CPU and memory limits of all nodes within k8s cluster
[**get_kubernetes_metrics_for_all_nodes**](KubernetesApi.md#get_kubernetes_metrics_for_all_nodes) | **GET** /kubernetes/{id}/metrics/nodes | Get a list of nodes with their live metrics
[**get_kubernetes_metrics_for_all_pods**](KubernetesApi.md#get_kubernetes_metrics_for_all_pods) | **GET** /kubernetes/{id}/metrics/pods/{namespace} | Get a list of pods with their live metrics
[**get_kubernetes_metrics_for_node**](KubernetesApi.md#get_kubernetes_metrics_for_node) | **GET** /kubernetes/{id}/metrics/nodes/{name} | Get live metrics for a node
[**get_kubernetes_metrics_for_pod**](KubernetesApi.md#get_kubernetes_metrics_for_pod) | **GET** /kubernetes/{id}/metrics/pods/{namespace}/{name} | Get live metrics for a pod
[**get_kubernetes_namespace**](KubernetesApi.md#get_kubernetes_namespace) | **GET** /kubernetes/{id}/namespaces/{namespace} | Get namespace details
[**get_kubernetes_namespaces**](KubernetesApi.md#get_kubernetes_namespaces) | **GET** /kubernetes/{id}/namespaces | Get a list of namespaces
[**get_kubernetes_namespaces_count**](KubernetesApi.md#get_kubernetes_namespaces_count) | **GET** /kubernetes/{id}/namespaces/count | Get the total number of kubernetes namespaces within the given Portainer environment.
[**get_kubernetes_nodes_limits**](KubernetesApi.md#get_kubernetes_nodes_limits) | **GET** /kubernetes/{id}/nodes_limits | Get CPU and memory limits of all nodes within k8s cluster
[**get_kubernetes_rbac_status**](KubernetesApi.md#get_kubernetes_rbac_status) | **GET** /kubernetes/{id}/rbac_enabled | Check if RBAC is enabled
[**get_kubernetes_role_bindings**](KubernetesApi.md#get_kubernetes_role_bindings) | **GET** /kubernetes/{id}/rolebindings | Get a list of kubernetes role bindings
[**get_kubernetes_roles**](KubernetesApi.md#get_kubernetes_roles) | **GET** /kubernetes/{id}/roles | Get a list of kubernetes roles
[**get_kubernetes_secret**](KubernetesApi.md#get_kubernetes_secret) | **GET** /kubernetes/{id}/namespaces/{namespace}/secrets/{secret} | Get a Secret
[**get_kubernetes_secrets**](KubernetesApi.md#get_kubernetes_secrets) | **GET** /kubernetes/{id}/secrets | Get a list of Secrets
[**get_kubernetes_secrets_count**](KubernetesApi.md#get_kubernetes_secrets_count) | **GET** /kubernetes/{id}/secrets/count | Get Secrets count
[**get_kubernetes_service_accounts**](KubernetesApi.md#get_kubernetes_service_accounts) | **GET** /kubernetes/{id}/serviceaccounts | Get a list of kubernetes service accounts
[**get_kubernetes_services**](KubernetesApi.md#get_kubernetes_services) | **GET** /kubernetes/{id}/services | Get a list of services
[**get_kubernetes_services_by_namespace**](KubernetesApi.md#get_kubernetes_services_by_namespace) | **GET** /kubernetes/{id}/namespaces/{namespace}/services | Get a list of services for a given namespace
[**get_kubernetes_volume**](KubernetesApi.md#get_kubernetes_volume) | **GET** /kubernetes/{id}/volumes/{namespace}/{volume} | Get a Kubernetes volume within the given Portainer environment
[**get_kubernetes_volumes_in_namespace**](KubernetesApi.md#get_kubernetes_volumes_in_namespace) | **GET** /kubernetes/{id}/namespaces/{namespace}/volumes | Get Kubernetes volumes within a namespace in the given Portainer environment
[**kubernetes_namespaces_toggle_system**](KubernetesApi.md#kubernetes_namespaces_toggle_system) | **PUT** /kubernetes/{id}/namespaces/{namespace}/system | Toggle the system state for a namespace
[**update_kubernetes_ingress**](KubernetesApi.md#update_kubernetes_ingress) | **PUT** /kubernetes/{id}/namespaces/{namespace}/ingresses | Update an Ingress
[**update_kubernetes_ingress_controllers**](KubernetesApi.md#update_kubernetes_ingress_controllers) | **PUT** /kubernetes/{id}/ingresscontrollers | Update (block/unblock) ingress controllers
[**update_kubernetes_ingress_controllers_by_namespace**](KubernetesApi.md#update_kubernetes_ingress_controllers_by_namespace) | **PUT** /kubernetes/{id}/namespaces/{namespace}/ingresscontrollers | Update (block/unblock) ingress controllers by namespace
[**update_kubernetes_namespace**](KubernetesApi.md#update_kubernetes_namespace) | **PUT** /kubernetes/{id}/namespaces/{namespace} | Update a namespace
[**update_kubernetes_namespace_deprecated**](KubernetesApi.md#update_kubernetes_namespace_deprecated) | **PUT** /kubernetes/{id}/namespaces | Update a namespace
[**update_kubernetes_service**](KubernetesApi.md#update_kubernetes_service) | **PUT** /kubernetes/{id}/namespaces/{namespace}/services | Update a service



## create_kubernetes_ingress

> create_kubernetes_ingress(id, namespace, kubernetes_k8s_ingress_info)
Create an Ingress

Create an Ingress for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_k8s_ingress_info** | [**KubernetesK8sIngressInfo**](KubernetesK8sIngressInfo.md) | Ingress details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_kubernetes_namespace

> models::PortainerK8sNamespaceInfo create_kubernetes_namespace(id, kubernetes_k8s_namespace_details)
Create a namespace

Create a namespace within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**kubernetes_k8s_namespace_details** | [**KubernetesK8sNamespaceDetails**](KubernetesK8sNamespaceDetails.md) | Namespace configuration details | [required] |

### Return type

[**models::PortainerK8sNamespaceInfo**](portainer.K8sNamespaceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_kubernetes_service

> create_kubernetes_service(id, namespace, kubernetes_k8s_service_info)
Create a service

Create a service within a given namespace **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_k8s_service_info** | [**KubernetesK8sServiceInfo**](KubernetesK8sServiceInfo.md) | Service definition | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_cluster_role_bindings

> delete_cluster_role_bindings(id, request_body)
Delete cluster role bindings

Delete the provided list of cluster role bindings. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**Vec<String>**](String.md) | A list of cluster role bindings to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_cluster_roles

> delete_cluster_roles(id, request_body)
Delete cluster roles

Delete the provided list of cluster roles. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**Vec<String>**](String.md) | A list of cluster roles to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_cron_jobs

> delete_cron_jobs(id, request_body)
Delete Cron Jobs

Delete the provided list of Cron Jobs. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of Cron Jobs to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_jobs

> delete_jobs(id, request_body)
Delete Jobs

Delete the provided list of Jobs. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of Jobs to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_kubernetes_ingresses

> delete_kubernetes_ingresses(id, request_body)
Delete one or more Ingresses

Delete one or more Ingresses in the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | Ingress details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_kubernetes_namespace

> String delete_kubernetes_namespace(id)
Delete a kubernetes namespace

Delete a kubernetes namespace within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**String**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_kubernetes_services

> delete_kubernetes_services(id, request_body)
Delete services

Delete the provided list of services. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of services to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_role_bindings

> delete_role_bindings(id, request_body)
Delete role bindings

Delete the provided list of role bindings. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of role bindings to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_roles

> delete_roles(id, request_body)
Delete roles

Delete the provided list of roles. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of roles to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_service_accounts

> delete_service_accounts(id, request_body)
Delete service accounts

Delete the provided list of service accounts. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**request_body** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | A map where the key is the namespace and the value is an array of service accounts to delete | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## describe_resource

> models::KubernetesDescribeResourceResponse describe_resource(id, name, kind, namespace)
Get a description of a kubernetes resource

Get a description of a kubernetes resource. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**name** | **String** | Resource name | [required] |
**kind** | **String** | Resource kind | [required] |
**namespace** | Option<**String**> | Namespace |  |

### Return type

[**models::KubernetesDescribeResourceResponse**](kubernetes.describeResourceResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_applications

> Vec<models::KubernetesK8sApplication> get_all_kubernetes_applications(id, namespace, node_name)
Get a list of applications across all namespaces in the cluster. If the nodeName is provided, it will return the applications running on that node.

Get a list of applications across all namespaces in the cluster. If the nodeName is provided, it will return the applications running on that node. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**node_name** | **String** | Node name | [required] |

### Return type

[**Vec<models::KubernetesK8sApplication>**](kubernetes.K8sApplication.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_applications_count

> i32 get_all_kubernetes_applications_count(id)
Get Applications count

Get the count of Applications across all namespaces in the cluster. If the nodeName is provided, it will return the count of applications running on that node. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_cluster_ingresses

> Vec<models::KubernetesK8sIngressInfo> get_all_kubernetes_cluster_ingresses(id, with_services)
Get kubernetes ingresses at the cluster level

Get kubernetes ingresses at the cluster level for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**with_services** | Option<**bool**> | Lookup services associated with each ingress |  |

### Return type

[**Vec<models::KubernetesK8sIngressInfo>**](kubernetes.K8sIngressInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_cluster_ingresses_count

> i32 get_all_kubernetes_cluster_ingresses_count(id)
Get Ingresses count

Get the number of kubernetes ingresses within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_cluster_role_bindings

> Vec<models::KubernetesK8sClusterRoleBinding> get_all_kubernetes_cluster_role_bindings(id)
Get a list of kubernetes cluster role bindings

Get a list of kubernetes cluster role bindings within the given environment at the cluster level. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sClusterRoleBinding>**](kubernetes.K8sClusterRoleBinding.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_cluster_roles

> Vec<models::KubernetesK8sClusterRole> get_all_kubernetes_cluster_roles(id)
Get a list of kubernetes cluster roles

Get a list of kubernetes cluster roles within the given environment at the cluster level. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sClusterRole>**](kubernetes.K8sClusterRole.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_config_maps

> Vec<models::KubernetesK8sConfigMap> get_all_kubernetes_config_maps(id, is_used)
Get a list of ConfigMaps

Get a list of ConfigMaps across all namespaces in the cluster. For non-admin users, it will only return ConfigMaps based on the namespaces that they have access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**is_used** | **bool** | Set to true to include information about applications that use the ConfigMaps in the response | [required] |

### Return type

[**Vec<models::KubernetesK8sConfigMap>**](kubernetes.K8sConfigMap.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_config_maps_count

> i32 get_all_kubernetes_config_maps_count(id)
Get ConfigMaps count

Get the count of ConfigMaps across all namespaces in the cluster. For non-admin users, it will only return the count of ConfigMaps based on the namespaces that they have access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_events

> Vec<models::KubernetesK8sEvent> get_all_kubernetes_events(id, resource_id)
Gets kubernetes events

Get events by query param resourceId **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**resource_id** | Option<**String**> | The resource id of the involved kubernetes object |  |

### Return type

[**Vec<models::KubernetesK8sEvent>**](kubernetes.K8sEvent.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_ingress_controllers

> Vec<models::KubernetesK8sIngressController> get_all_kubernetes_ingress_controllers(id, allowed_only)
Get a list of ingress controllers

Get a list of ingress controllers for the given environment. If the allowedOnly query parameter is set, only ingress controllers that are allowed by the environment's ingress configuration will be returned. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**allowed_only** | Option<**bool**> | Only return allowed ingress controllers |  |

### Return type

[**Vec<models::KubernetesK8sIngressController>**](kubernetes.K8sIngressController.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_ingresses

> Vec<models::KubernetesK8sIngressInfo> get_all_kubernetes_ingresses(id, namespace)
Get a list of Ingresses

Get a list of Ingresses. If namespace is provided, it will return the list of Ingresses in that namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |

### Return type

[**Vec<models::KubernetesK8sIngressInfo>**](kubernetes.K8sIngressInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_services_count

> i32 get_all_kubernetes_services_count(id)
Get services count

Get the count of services that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_volumes

> std::collections::HashMap<String, models::KubernetesK8sVolumeInfo> get_all_kubernetes_volumes(id, with_applications)
Get Kubernetes volumes within the given Portainer environment

Get a list of all kubernetes volumes within the given environment (Endpoint). The Endpoint ID must be a valid Portainer environment identifier. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**with_applications** | Option<**bool**> | When set to True, include the applications that are using the volumes. It is set to false by default |  |

### Return type

[**std::collections::HashMap<String, models::KubernetesK8sVolumeInfo>**](kubernetes.K8sVolumeInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_kubernetes_volumes_count

> i32 get_all_kubernetes_volumes_count(id)
Get the total number of kubernetes volumes within the given Portainer environment.

Get the total number of kubernetes volumes within the given environment (Endpoint). The total count depends on the user's role and permissions. The Endpoint ID must be a valid Portainer environment identifier. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_applications_resources

> models::KubernetesK8sApplicationResource get_applications_resources(id, node)
Get the total resource requests and limits of all applications

Get the total CPU (cores) and memory (bytes) requests and limits of all applications across all namespaces. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**node** | **String** | Node name | [required] |

### Return type

[**models::KubernetesK8sApplicationResource**](kubernetes.K8sApplicationResource.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_config

> serde_json::Value get_kubernetes_config(ids, exclude_ids)
Generate a kubeconfig file

Generate a kubeconfig file that allows a client to communicate with the Kubernetes API server **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ids** | Option<[**Vec<i32>**](i32.md)> | will include only these environments(endpoints) |  |
**exclude_ids** | Option<[**Vec<i32>**](i32.md)> | will exclude these environments(endpoints) |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json,  application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_config_map

> models::KubernetesK8sConfigMap get_kubernetes_config_map(id, namespace, configmap)
Get a ConfigMap

Get a ConfigMap by name for a given namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | The namespace name where the configmap is located | [required] |
**configmap** | **String** | The configmap name to get details for | [required] |

### Return type

[**models::KubernetesK8sConfigMap**](kubernetes.K8sConfigMap.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_cron_jobs

> Vec<models::KubernetesK8sCronJob> get_kubernetes_cron_jobs(id)
Get a list of kubernetes Cron Jobs

Get a list of kubernetes Cron Jobs that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sCronJob>**](kubernetes.K8sCronJob.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_dashboard

> Vec<models::KubernetesK8sDashboard> get_kubernetes_dashboard(id)
Get the dashboard summary data

Get the dashboard summary data which is simply a count of a range of different commonly used kubernetes resources. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment (Endpoint) identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sDashboard>**](kubernetes.K8sDashboard.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_events_for_namespace

> Vec<models::KubernetesK8sEvent> get_kubernetes_events_for_namespace(id, namespace, resource_id)
Gets kubernetes events for namespace

Get events by optional query param resourceId for a given namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | The namespace name the events are associated to | [required] |
**resource_id** | Option<**String**> | The resource id of the involved kubernetes object |  |

### Return type

[**Vec<models::KubernetesK8sEvent>**](kubernetes.K8sEvent.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_ingress

> models::KubernetesK8sIngressInfo get_kubernetes_ingress(id, namespace, ingress)
Get an Ingress by name

Get an Ingress by name for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**ingress** | **String** | Ingress name | [required] |

### Return type

[**models::KubernetesK8sIngressInfo**](kubernetes.K8sIngressInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_ingress_controllers_by_namespace

> Vec<models::KubernetesK8sIngressController> get_kubernetes_ingress_controllers_by_namespace(id, namespace)
Get a list ingress controllers by namespace

Get a list of ingress controllers for the given environment in the provided namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace | [required] |

### Return type

[**Vec<models::KubernetesK8sIngressController>**](kubernetes.K8sIngressController.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_jobs

> Vec<models::KubernetesK8sJob> get_kubernetes_jobs(id, include_cron_job_children)
Get a list of kubernetes Jobs

Get a list of kubernetes Jobs that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**include_cron_job_children** | Option<**bool**> | Whether to include Jobs that have a cronjob owner |  |

### Return type

[**Vec<models::KubernetesK8sJob>**](kubernetes.K8sJob.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_max_resource_limits

> std::collections::HashMap<String, models::PortainerK8sNodeLimits> get_kubernetes_max_resource_limits(id)
Get max CPU and memory limits of all nodes within k8s cluster

Get max CPU and memory limits (unused resources) of all nodes within k8s cluster. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

[**std::collections::HashMap<String, models::PortainerK8sNodeLimits>**](portainer.K8sNodeLimits.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_metrics_for_all_nodes

> models::V1beta1NodeMetricsList get_kubernetes_metrics_for_all_nodes(id)
Get a list of nodes with their live metrics

Get a list of metrics associated with all nodes of a cluster. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**models::V1beta1NodeMetricsList**](v1beta1.NodeMetricsList.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_metrics_for_all_pods

> models::V1beta1PodMetricsList get_kubernetes_metrics_for_all_pods(id, namespace)
Get a list of pods with their live metrics

Get a list of pods with their live metrics for the specified namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace | [required] |

### Return type

[**models::V1beta1PodMetricsList**](v1beta1.PodMetricsList.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_metrics_for_node

> models::V1beta1NodeMetrics get_kubernetes_metrics_for_node(id, name)
Get live metrics for a node

Get live metrics for the specified node. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**name** | **String** | Node identifier | [required] |

### Return type

[**models::V1beta1NodeMetrics**](v1beta1.NodeMetrics.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_metrics_for_pod

> models::V1beta1PodMetrics get_kubernetes_metrics_for_pod(id, namespace, name)
Get live metrics for a pod

Get live metrics for the specified pod. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace | [required] |
**name** | **String** | Pod identifier | [required] |

### Return type

[**models::V1beta1PodMetrics**](v1beta1.PodMetrics.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_namespace

> models::PortainerK8sNamespaceInfo get_kubernetes_namespace(id, namespace, with_resource_quota)
Get namespace details

Get namespace details for the provided namespace within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | The namespace name to get details for | [required] |
**with_resource_quota** | **bool** | When set to true, include the resource quota information as part of the Namespace information. Default is false | [required] |

### Return type

[**models::PortainerK8sNamespaceInfo**](portainer.K8sNamespaceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_namespaces

> Vec<models::PortainerK8sNamespaceInfo> get_kubernetes_namespaces(id, with_resource_quota, with_unhealthy_events)
Get a list of namespaces

Get a list of all namespaces within the given environment based on the user role and permissions. If the user is an admin, they can access all namespaces. If the user is not an admin, they can only access namespaces that they have access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**with_resource_quota** | **bool** | When set to true, include the resource quota information as part of the Namespace information. Default is false | [required] |
**with_unhealthy_events** | **bool** | When set to true, include the unhealthy events information as part of the Namespace information. Default is false | [required] |

### Return type

[**Vec<models::PortainerK8sNamespaceInfo>**](portainer.K8sNamespaceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_namespaces_count

> i32 get_kubernetes_namespaces_count(id)
Get the total number of kubernetes namespaces within the given Portainer environment.

Get the total number of kubernetes namespaces within the given environment, including the system namespaces. The total count depends on the user's role and permissions. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_nodes_limits

> std::collections::HashMap<String, models::PortainerK8sNodeLimits> get_kubernetes_nodes_limits(id)
Get CPU and memory limits of all nodes within k8s cluster

Get CPU and memory limits of all nodes within k8s cluster. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

[**std::collections::HashMap<String, models::PortainerK8sNodeLimits>**](portainer.K8sNodeLimits.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_rbac_status

> bool get_kubernetes_rbac_status(id)
Check if RBAC is enabled

Check if RBAC is enabled in the specified Kubernetes cluster. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

**bool**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_role_bindings

> Vec<models::KubernetesK8sRoleBinding> get_kubernetes_role_bindings(id)
Get a list of kubernetes role bindings

Get a list of kubernetes role bindings that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sRoleBinding>**](kubernetes.K8sRoleBinding.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_roles

> Vec<models::KubernetesK8sRole> get_kubernetes_roles(id)
Get a list of kubernetes roles

Get a list of kubernetes roles that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sRole>**](kubernetes.K8sRole.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_secret

> models::KubernetesK8sSecret get_kubernetes_secret(id, namespace, secret)
Get a Secret

Get a Secret by name for a given namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | The namespace name where the secret is located | [required] |
**secret** | **String** | The secret name to get details for | [required] |

### Return type

[**models::KubernetesK8sSecret**](kubernetes.K8sSecret.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_secrets

> Vec<models::KubernetesK8sSecret> get_kubernetes_secrets(id, is_used)
Get a list of Secrets

Get a list of Secrets for a given namespace. If isUsed is set to true, information about the applications that use the secrets is also returned. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**is_used** | **bool** | When set to true, associate the Secrets with the applications that use them | [required] |

### Return type

[**Vec<models::KubernetesK8sSecret>**](kubernetes.K8sSecret.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_secrets_count

> i32 get_kubernetes_secrets_count(id)
Get Secrets count

Get the count of Secrets across all namespaces that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

**i32**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_service_accounts

> Vec<models::KubernetesK8sServiceAccount> get_kubernetes_service_accounts(id)
Get a list of kubernetes service accounts

Get a list of kubernetes service accounts that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |

### Return type

[**Vec<models::KubernetesK8sServiceAccount>**](kubernetes.K8sServiceAccount.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_services

> Vec<models::KubernetesK8sServiceInfo> get_kubernetes_services(id, with_applications)
Get a list of services

Get a list of services that the user has access to. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**with_applications** | Option<**bool**> | Lookup applications associated with each service |  |

### Return type

[**Vec<models::KubernetesK8sServiceInfo>**](kubernetes.K8sServiceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_services_by_namespace

> Vec<models::KubernetesK8sServiceInfo> get_kubernetes_services_by_namespace(id, namespace)
Get a list of services for a given namespace

Get a list of services for a given namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |

### Return type

[**Vec<models::KubernetesK8sServiceInfo>**](kubernetes.K8sServiceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_volume

> models::KubernetesK8sVolumeInfo get_kubernetes_volume(id, namespace, volume)
Get a Kubernetes volume within the given Portainer environment

Get a Kubernetes volume within the given environment (Endpoint). The Endpoint ID must be a valid Portainer environment identifier. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace identifier | [required] |
**volume** | **String** | Volume name | [required] |

### Return type

[**models::KubernetesK8sVolumeInfo**](kubernetes.K8sVolumeInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_kubernetes_volumes_in_namespace

> std::collections::HashMap<String, models::KubernetesK8sVolumeInfo> get_kubernetes_volumes_in_namespace(id, namespace, with_applications)
Get Kubernetes volumes within a namespace in the given Portainer environment

Get a list of kubernetes volumes within the specified namespace in the given environment (Endpoint). The Endpoint ID must be a valid Portainer environment identifier. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace identifier | [required] |
**with_applications** | Option<**bool**> | When set to True, include the applications that are using the volumes. It is set to false by default |  |

### Return type

[**std::collections::HashMap<String, models::KubernetesK8sVolumeInfo>**](kubernetes.K8sVolumeInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kubernetes_namespaces_toggle_system

> kubernetes_namespaces_toggle_system(id, namespace, kubernetes_namespaces_toggle_system_payload)
Toggle the system state for a namespace

Toggle the system state for a namespace **Access policy**: Administrator or environment administrator.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_namespaces_toggle_system_payload** | [**KubernetesNamespacesToggleSystemPayload**](KubernetesNamespacesToggleSystemPayload.md) | Update details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_ingress

> update_kubernetes_ingress(id, namespace, kubernetes_k8s_ingress_info)
Update an Ingress

Update an Ingress for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_k8s_ingress_info** | [**KubernetesK8sIngressInfo**](KubernetesK8sIngressInfo.md) | Ingress details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_ingress_controllers

> update_kubernetes_ingress_controllers(id, kubernetes_k8s_ingress_controller)
Update (block/unblock) ingress controllers

Update (block/unblock) ingress controllers for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**kubernetes_k8s_ingress_controller** | [**Vec<models::KubernetesK8sIngressController>**](kubernetes.K8sIngressController.md) | Ingress controllers | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_ingress_controllers_by_namespace

> update_kubernetes_ingress_controllers_by_namespace(id, namespace, kubernetes_k8s_ingress_controller)
Update (block/unblock) ingress controllers by namespace

Update (block/unblock) ingress controllers by namespace for the provided environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_k8s_ingress_controller** | [**Vec<models::KubernetesK8sIngressController>**](kubernetes.K8sIngressController.md) | Ingress controllers | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_namespace

> models::PortainerK8sNamespaceInfo update_kubernetes_namespace(id, namespace, kubernetes_k8s_namespace_details)
Update a namespace

Update a namespace within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace | [required] |
**kubernetes_k8s_namespace_details** | [**KubernetesK8sNamespaceDetails**](KubernetesK8sNamespaceDetails.md) | Namespace details | [required] |

### Return type

[**models::PortainerK8sNamespaceInfo**](portainer.K8sNamespaceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_namespace_deprecated

> models::PortainerK8sNamespaceInfo update_kubernetes_namespace_deprecated(id, namespace, kubernetes_k8s_namespace_details)
Update a namespace

Update a namespace within the given environment. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace | [required] |
**kubernetes_k8s_namespace_details** | [**KubernetesK8sNamespaceDetails**](KubernetesK8sNamespaceDetails.md) | Namespace details | [required] |

### Return type

[**models::PortainerK8sNamespaceInfo**](portainer.K8sNamespaceInfo.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_kubernetes_service

> update_kubernetes_service(id, namespace, kubernetes_k8s_service_info)
Update a service

Update a service within a given namespace. **Access policy**: Authenticated user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment identifier | [required] |
**namespace** | **String** | Namespace name | [required] |
**kubernetes_k8s_service_info** | [**KubernetesK8sServiceInfo**](KubernetesK8sServiceInfo.md) | Service definition | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

