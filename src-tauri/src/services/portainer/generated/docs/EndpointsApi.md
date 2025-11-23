# \EndpointsApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**endpoint_association_delete**](EndpointsApi.md#endpoint_association_delete) | **PUT** /endpoints/{id}/association | De-association an edge environment(endpoint)
[**endpoint_create**](EndpointsApi.md#endpoint_create) | **POST** /endpoints | Create a new environment(endpoint)
[**endpoint_create_global_key**](EndpointsApi.md#endpoint_create_global_key) | **POST** /endpoints/global-key | Create or retrieve the endpoint for an EdgeID
[**endpoint_delete**](EndpointsApi.md#endpoint_delete) | **DELETE** /endpoints/{id} | Remove an environment
[**endpoint_delete_batch**](EndpointsApi.md#endpoint_delete_batch) | **POST** /endpoints/delete | Remove multiple environments
[**endpoint_delete_batch_deprecated**](EndpointsApi.md#endpoint_delete_batch_deprecated) | **DELETE** /endpoints | Remove multiple environments
[**endpoint_dockerhub_status**](EndpointsApi.md#endpoint_dockerhub_status) | **GET** /endpoints/{id}/dockerhub/{registryId} | fetch docker pull limits
[**endpoint_edge_status_inspect**](EndpointsApi.md#endpoint_edge_status_inspect) | **GET** /endpoints/{id}/edge/status | Get environment(endpoint) status
[**endpoint_force_update_service**](EndpointsApi.md#endpoint_force_update_service) | **PUT** /endpoints/{id}/forceupdateservice | force update a docker service
[**endpoint_inspect**](EndpointsApi.md#endpoint_inspect) | **GET** /endpoints/{id} | Inspect an environment(endpoint)
[**endpoint_list**](EndpointsApi.md#endpoint_list) | **GET** /endpoints | List environments(endpoints)
[**endpoint_registries_list**](EndpointsApi.md#endpoint_registries_list) | **GET** /endpoints/{id}/registries | List Registries on environment
[**endpoint_registry_access**](EndpointsApi.md#endpoint_registry_access) | **PUT** /endpoints/{id}/registries/{registryId} | update registry access for environment
[**endpoint_settings_update**](EndpointsApi.md#endpoint_settings_update) | **PUT** /endpoints/{id}/settings | Update settings for an environment(endpoint)
[**endpoint_snapshot**](EndpointsApi.md#endpoint_snapshot) | **POST** /endpoints/{id}/snapshot | Snapshots an environment(endpoint)
[**endpoint_snapshots**](EndpointsApi.md#endpoint_snapshots) | **POST** /endpoints/snapshot | Snapshot all environments(endpoints)
[**endpoint_update**](EndpointsApi.md#endpoint_update) | **PUT** /endpoints/{id} | Update an environment(endpoint)
[**endpoint_update_relations**](EndpointsApi.md#endpoint_update_relations) | **PUT** /endpoints/relations | Update relations for a list of environments
[**endpoints_id_docker_v2_browse_put_post**](EndpointsApi.md#endpoints_id_docker_v2_browse_put_post) | **POST** /endpoints/{id}/docker/v2/browse/put | Upload a file under a specific path on the file system of an environment (endpoint)
[**endpoints_id_edge_jobs_job_id_logs_post**](EndpointsApi.md#endpoints_id_edge_jobs_job_id_logs_post) | **POST** /endpoints/{id}/edge/jobs/{jobID}/logs | Inspect an EdgeJob Log
[**endpoints_id_edge_stacks_stack_id_get**](EndpointsApi.md#endpoints_id_edge_stacks_stack_id_get) | **GET** /endpoints/{id}/edge/stacks/{stackId} | Inspect an Edge Stack for an Environment(Endpoint)



## endpoint_association_delete

> endpoint_association_delete(id)
De-association an edge environment(endpoint)

De-association an edge environment(endpoint). **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_create

> models::PortainerEndpoint endpoint_create(name, endpoint_creation_type, edge_tunnel_server_address, container_engine, url, public_url, group_id, tls, tls_skip_verify, tls_skip_client_verify, tlsca_cert_file, tls_cert_file, tls_key_file, azure_application_id, azure_tenant_id, azure_authentication_key, tag_ids, edge_checkin_interval, gpus)
Create a new environment(endpoint)

Create a new environment(endpoint) that will be used to manage an environment(endpoint). **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name that will be used to identify this environment(endpoint) (example: my-environment) | [required] |
**endpoint_creation_type** | **i32** | Environment(Endpoint) type. Value must be one of: 1 (Local Docker environment), 2 (Agent environment), 3 (Azure environment), 4 (Edge agent environment) or 5 (Local Kubernetes Environment) | [required] |
**edge_tunnel_server_address** | **String** | URL or IP address that will be used to establish a reverse tunnel | [required] |
**container_engine** | Option<**String**> | Container engine used by the environment(endpoint). Value must be one of: 'docker' or 'podman' |  |
**url** | Option<**String**> | URL or IP address of a Docker host (example: docker.mydomain.tld:2375). Defaults to local if not specified (Linux: /var/run/docker.sock, Windows: //./pipe/docker_engine). Cannot be empty if EndpointCreationType is set to 4 (Edge agent environment) |  |
**public_url** | Option<**String**> | URL or IP address where exposed containers will be reachable. Defaults to URL if not specified (example: docker.mydomain.tld:2375) |  |
**group_id** | Option<**i32**> | Environment(Endpoint) group identifier. If not specified will default to 1 (unassigned). |  |
**tls** | Option<**bool**> | Require TLS to connect against this environment(endpoint). Must be true if EndpointCreationType is set to 2 (Agent environment) |  |
**tls_skip_verify** | Option<**bool**> | Skip server verification when using TLS. Must be true if EndpointCreationType is set to 2 (Agent environment) |  |
**tls_skip_client_verify** | Option<**bool**> | Skip client verification when using TLS. Must be true if EndpointCreationType is set to 2 (Agent environment) |  |
**tlsca_cert_file** | Option<**std::path::PathBuf**> | TLS CA certificate file |  |
**tls_cert_file** | Option<**std::path::PathBuf**> | TLS client certificate file |  |
**tls_key_file** | Option<**std::path::PathBuf**> | TLS client key file |  |
**azure_application_id** | Option<**String**> | Azure application ID. Required if environment(endpoint) type is set to 3 |  |
**azure_tenant_id** | Option<**String**> | Azure tenant ID. Required if environment(endpoint) type is set to 3 |  |
**azure_authentication_key** | Option<**String**> | Azure authentication key. Required if environment(endpoint) type is set to 3 |  |
**tag_ids** | Option<[**Vec<i32>**](i32.md)> | List of tag identifiers to which this environment(endpoint) is associated |  |
**edge_checkin_interval** | Option<**i32**> | The check in interval for edge agent (in seconds) |  |
**gpus** | Option<**String**> | List of GPUs - json stringified array of {name, value} structs |  |

### Return type

[**models::PortainerEndpoint**](portainer.Endpoint.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_create_global_key

> models::EndpointsEndpointCreateGlobalKeyResponse endpoint_create_global_key()
Create or retrieve the endpoint for an EdgeID

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::EndpointsEndpointCreateGlobalKeyResponse**](endpoints.endpointCreateGlobalKeyResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_delete

> endpoint_delete(id)
Remove an environment

Remove the environment associated to the specified identifier and optionally clean-up associated resources. **Access policy**: Administrator only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_delete_batch

> endpoint_delete_batch(endpoints_endpoint_delete_batch_payload)
Remove multiple environments

Remove multiple environments and optionally clean-up associated resources. **Access policy**: Administrator only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoints_endpoint_delete_batch_payload** | [**EndpointsEndpointDeleteBatchPayload**](EndpointsEndpointDeleteBatchPayload.md) | List of environments to delete, with optional deleteCluster flag to clean-up associated resources (cloud environments only) | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_delete_batch_deprecated

> endpoint_delete_batch_deprecated(endpoints_endpoint_delete_batch_payload)
Remove multiple environments

Deprecated: use the `POST` endpoint instead. Remove multiple environments and optionally clean-up associated resources. **Access policy**: Administrator only.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoints_endpoint_delete_batch_payload** | [**EndpointsEndpointDeleteBatchPayload**](EndpointsEndpointDeleteBatchPayload.md) | List of environments to delete, with optional deleteCluster flag to clean-up associated resources (cloud environments only) | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_dockerhub_status

> models::EndpointsDockerhubStatusResponse endpoint_dockerhub_status(id, registry_id)
fetch docker pull limits

get docker pull limits for a docker hub registry in the environment **Access policy**:

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | endpoint ID | [required] |
**registry_id** | **i32** | registry ID | [required] |

### Return type

[**models::EndpointsDockerhubStatusResponse**](endpoints.dockerhubStatusResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_edge_status_inspect

> models::EndpointedgeEndpointEdgeStatusInspectResponse endpoint_edge_status_inspect(id)
Get environment(endpoint) status

environment(endpoint) for edge agent to check status of environment(endpoint) **Access policy**: restricted only to Edge environments(endpoints)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

[**models::EndpointedgeEndpointEdgeStatusInspectResponse**](endpointedge.endpointEdgeStatusInspectResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_force_update_service

> models::SwarmServiceUpdateResponse endpoint_force_update_service(id, endpoints_force_update_service_payload)
force update a docker service

force update a docker service **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | endpoint identifier | [required] |
**endpoints_force_update_service_payload** | [**EndpointsForceUpdateServicePayload**](EndpointsForceUpdateServicePayload.md) | details | [required] |

### Return type

[**models::SwarmServiceUpdateResponse**](swarm.ServiceUpdateResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_inspect

> models::PortainerEndpoint endpoint_inspect(id, exclude_snapshot, exclude_snapshot_raw)
Inspect an environment(endpoint)

Retrieve details about an environment(endpoint). **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**exclude_snapshot** | Option<**bool**> | if true, the snapshot data won't be retrieved |  |
**exclude_snapshot_raw** | Option<**bool**> | if true, the SnapshotRaw field won't be retrieved |  |

### Return type

[**models::PortainerEndpoint**](portainer.Endpoint.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_list

> Vec<models::PortainerEndpoint> endpoint_list(start, limit, sort, order, search, group_ids, status, types, tag_ids, tags_partial_match, endpoint_ids, exclude_ids, provisioned, agent_versions, edge_async, edge_device_untrusted, edge_check_in_passed_seconds, exclude_snapshots, exclude_snapshot_raw, name, edge_stack_status, edge_group_ids, exclude_edge_group_ids)
List environments(endpoints)

List all environments(endpoints) based on the current user authorizations. Will return all environments(endpoints) if using an administrator or team leader account otherwise it will only return authorized environments(endpoints). **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**start** | Option<**i32**> | Start searching from |  |
**limit** | Option<**i32**> | Limit results to this value |  |
**sort** | Option<**String**> | Sort results by this value |  |
**order** | Option<**i32**> | Order sorted results by desc/asc |  |
**search** | Option<**String**> | Search query |  |
**group_ids** | Option<[**Vec<i32>**](i32.md)> | List environments(endpoints) of these groups |  |
**status** | Option<[**Vec<i32>**](i32.md)> | List environments(endpoints) by this status |  |
**types** | Option<[**Vec<i32>**](i32.md)> | List environments(endpoints) of this type |  |
**tag_ids** | Option<[**Vec<i32>**](i32.md)> | search environments(endpoints) with these tags (depends on tagsPartialMatch) |  |
**tags_partial_match** | Option<**bool**> | If true, will return environment(endpoint) which has one of tagIds, if false (or missing) will return only environments(endpoints) that has all the tags |  |
**endpoint_ids** | Option<[**Vec<i32>**](i32.md)> | will return only these environments(endpoints) |  |
**exclude_ids** | Option<[**Vec<i32>**](i32.md)> | will exclude these environments(endpoints) |  |
**provisioned** | Option<**bool**> | If true, will return environment(endpoint) that were provisioned |  |
**agent_versions** | Option<[**Vec<String>**](String.md)> | will return only environments with on of these agent versions |  |
**edge_async** | Option<**bool**> | if exists true show only edge async agents, false show only standard edge agents. if missing, will show both types (relevant only for edge agents) |  |
**edge_device_untrusted** | Option<**bool**> | if true, show only untrusted edge agents, if false show only trusted edge agents (relevant only for edge agents) |  |
**edge_check_in_passed_seconds** | Option<**f64**> | if bigger then zero, show only edge agents that checked-in in the last provided seconds (relevant only for edge agents) |  |
**exclude_snapshots** | Option<**bool**> | if true, the snapshot data won't be retrieved |  |
**exclude_snapshot_raw** | Option<**bool**> | if true, the SnapshotRaw field won't be retrieved |  |
**name** | Option<**String**> | will return only environments(endpoints) with this name |  |
**edge_stack_status** | Option<**String**> | only applied when edgeStackId exists. Filter the returned environments based on their deployment status in the stack (not the environment status!) |  |
**edge_group_ids** | Option<[**Vec<i32>**](i32.md)> | List environments(endpoints) of these edge groups |  |
**exclude_edge_group_ids** | Option<[**Vec<i32>**](i32.md)> | Exclude environments(endpoints) of these edge groups |  |

### Return type

[**Vec<models::PortainerEndpoint>**](portainer.Endpoint.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_registries_list

> Vec<models::PortainerRegistry> endpoint_registries_list(id, namespace)
List Registries on environment

List all registries based on the current user authorizations in current environment. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**namespace** | Option<**String**> | required if kubernetes environment, will show registries by namespace |  |

### Return type

[**Vec<models::PortainerRegistry>**](portainer.Registry.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_registry_access

> endpoint_registry_access(id, registry_id, endpoints_registry_access_payload)
update registry access for environment

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**registry_id** | **i32** | Registry identifier | [required] |
**endpoints_registry_access_payload** | [**EndpointsRegistryAccessPayload**](EndpointsRegistryAccessPayload.md) | details | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_settings_update

> models::PortainerEndpoint endpoint_settings_update(id, endpoints_endpoint_settings_update_payload)
Update settings for an environment(endpoint)

Update settings for an environment(endpoint). **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**endpoints_endpoint_settings_update_payload** | [**EndpointsEndpointSettingsUpdatePayload**](EndpointsEndpointSettingsUpdatePayload.md) | Environment(Endpoint) details | [required] |

### Return type

[**models::PortainerEndpoint**](portainer.Endpoint.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_snapshot

> endpoint_snapshot(id)
Snapshots an environment(endpoint)

Snapshots an environment(endpoint) **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_snapshots

> endpoint_snapshots()
Snapshot all environments(endpoints)

Snapshot all environments(endpoints) **Access policy**: administrator

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_update

> models::PortainerEndpoint endpoint_update(id, endpoints_endpoint_update_payload)
Update an environment(endpoint)

Update an environment(endpoint). **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**endpoints_endpoint_update_payload** | [**EndpointsEndpointUpdatePayload**](EndpointsEndpointUpdatePayload.md) | Environment(Endpoint) details | [required] |

### Return type

[**models::PortainerEndpoint**](portainer.Endpoint.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoint_update_relations

> endpoint_update_relations(endpoints_endpoint_update_relations_payload)
Update relations for a list of environments

Update relations for a list of environments Edge groups, tags and environment group can be updated.  **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoints_endpoint_update_relations_payload** | [**EndpointsEndpointUpdateRelationsPayload**](EndpointsEndpointUpdateRelationsPayload.md) | Environment relations data | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoints_id_docker_v2_browse_put_post

> endpoints_id_docker_v2_browse_put_post(id, path, file, volume_id)
Upload a file under a specific path on the file system of an environment (endpoint)

Use this environment(endpoint) to upload TLS files. **Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**path** | **String** | The destination path to upload the file to | [required] |
**file** | **std::path::PathBuf** | The file to upload | [required] |
**volume_id** | Option<**String**> | Optional volume identifier to upload the file |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoints_id_edge_jobs_job_id_logs_post

> endpoints_id_edge_jobs_job_id_logs_post(id, job_id)
Inspect an EdgeJob Log

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | environment(endpoint) Id | [required] |
**job_id** | **i32** | Job Id | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## endpoints_id_edge_stacks_stack_id_get

> models::EdgeStackPayload endpoints_id_edge_stacks_stack_id_get(id, stack_id)
Inspect an Edge Stack for an Environment(Endpoint)

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | environment(endpoint) Id | [required] |
**stack_id** | **i32** | EdgeStack Id | [required] |

### Return type

[**models::EdgeStackPayload**](edge.StackPayload.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

