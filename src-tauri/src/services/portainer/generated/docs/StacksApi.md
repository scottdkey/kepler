# \StacksApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**stack_associate**](StacksApi.md#stack_associate) | **PUT** /stacks/{id}/associate | Associate an orphaned stack to a new environment(endpoint)
[**stack_create_docker_standalone_file**](StacksApi.md#stack_create_docker_standalone_file) | **POST** /stacks/create/standalone/file | Deploy a new compose stack from a file
[**stack_create_docker_standalone_repository**](StacksApi.md#stack_create_docker_standalone_repository) | **POST** /stacks/create/standalone/repository | Deploy a new compose stack from repository
[**stack_create_docker_standalone_string**](StacksApi.md#stack_create_docker_standalone_string) | **POST** /stacks/create/standalone/string | Deploy a new compose stack from a text
[**stack_create_docker_swarm_file**](StacksApi.md#stack_create_docker_swarm_file) | **POST** /stacks/create/swarm/file | Deploy a new swarm stack from a file
[**stack_create_docker_swarm_repository**](StacksApi.md#stack_create_docker_swarm_repository) | **POST** /stacks/create/swarm/repository | Deploy a new swarm stack from a git repository
[**stack_create_docker_swarm_string**](StacksApi.md#stack_create_docker_swarm_string) | **POST** /stacks/create/swarm/string | Deploy a new swarm stack from a text
[**stack_create_kubernetes_file**](StacksApi.md#stack_create_kubernetes_file) | **POST** /stacks/create/kubernetes/string | Deploy a new kubernetes stack from a file
[**stack_create_kubernetes_git**](StacksApi.md#stack_create_kubernetes_git) | **POST** /stacks/create/kubernetes/repository | Deploy a new kubernetes stack from a git repository
[**stack_create_kubernetes_url**](StacksApi.md#stack_create_kubernetes_url) | **POST** /stacks/create/kubernetes/url | Deploy a new kubernetes stack from a url
[**stack_delete**](StacksApi.md#stack_delete) | **DELETE** /stacks/{id} | Remove a stack
[**stack_delete_kubernetes_by_name**](StacksApi.md#stack_delete_kubernetes_by_name) | **DELETE** /stacks/name/{name} | Remove Kubernetes stacks by name
[**stack_file_inspect**](StacksApi.md#stack_file_inspect) | **GET** /stacks/{id}/file | Retrieve the content of the Stack file for the specified stack
[**stack_git_redeploy**](StacksApi.md#stack_git_redeploy) | **PUT** /stacks/{id}/git/redeploy | Redeploy a stack
[**stack_inspect**](StacksApi.md#stack_inspect) | **GET** /stacks/{id} | Inspect a stack
[**stack_list**](StacksApi.md#stack_list) | **GET** /stacks | List stacks
[**stack_migrate**](StacksApi.md#stack_migrate) | **POST** /stacks/{id}/migrate | Migrate a stack to another environment(endpoint)
[**stack_start**](StacksApi.md#stack_start) | **POST** /stacks/{id}/start | Starts a stopped Stack
[**stack_stop**](StacksApi.md#stack_stop) | **POST** /stacks/{id}/stop | Stops a stopped Stack
[**stack_update**](StacksApi.md#stack_update) | **PUT** /stacks/{id} | Update a stack
[**stack_update_git**](StacksApi.md#stack_update_git) | **POST** /stacks/{id}/git | Update a stack's Git configs
[**webhook_invoke**](StacksApi.md#webhook_invoke) | **POST** /stacks/webhooks/{webhookID} | Webhook for triggering stack updates from git



## stack_associate

> models::PortainerStack stack_associate(id, endpoint_id, swarm_id, orphaned_running)
Associate an orphaned stack to a new environment(endpoint)

**Access policy**: administrator

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |
**swarm_id** | **i32** | Swarm identifier | [required] |
**orphaned_running** | **bool** | Indicates whether the stack is orphaned | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_standalone_file

> models::PortainerStack stack_create_docker_standalone_file(endpoint_id, name, env, file)
Deploy a new compose stack from a file

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**name** | **String** | Name of the stack | [required] |
**env** | Option<**String**> | Environment variables passed during deployment, represented as a JSON array [{'name': 'name', 'value': 'value'}]. |  |
**file** | Option<**std::path::PathBuf**> | Stack file |  |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_standalone_repository

> models::PortainerStack stack_create_docker_standalone_repository(endpoint_id, stacks_compose_stack_from_git_repository_payload)
Deploy a new compose stack from repository

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_compose_stack_from_git_repository_payload** | [**StacksComposeStackFromGitRepositoryPayload**](StacksComposeStackFromGitRepositoryPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_standalone_string

> models::PortainerStack stack_create_docker_standalone_string(endpoint_id, stacks_compose_stack_from_file_content_payload)
Deploy a new compose stack from a text

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_compose_stack_from_file_content_payload** | [**StacksComposeStackFromFileContentPayload**](StacksComposeStackFromFileContentPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_swarm_file

> models::PortainerStack stack_create_docker_swarm_file(endpoint_id, name, swarm_id, env, file)
Deploy a new swarm stack from a file

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**name** | Option<**String**> | Name of the stack |  |
**swarm_id** | Option<**String**> | Swarm cluster identifier. |  |
**env** | Option<**String**> | Environment variables passed during deployment, represented as a JSON array [{'name': 'name', 'value': 'value'}]. Optional |  |
**file** | Option<**std::path::PathBuf**> | Stack file |  |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_swarm_repository

> models::PortainerStack stack_create_docker_swarm_repository(endpoint_id, stacks_swarm_stack_from_git_repository_payload)
Deploy a new swarm stack from a git repository

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_swarm_stack_from_git_repository_payload** | [**StacksSwarmStackFromGitRepositoryPayload**](StacksSwarmStackFromGitRepositoryPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_docker_swarm_string

> models::PortainerStack stack_create_docker_swarm_string(endpoint_id, stacks_swarm_stack_from_file_content_payload)
Deploy a new swarm stack from a text

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_swarm_stack_from_file_content_payload** | [**StacksSwarmStackFromFileContentPayload**](StacksSwarmStackFromFileContentPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_kubernetes_file

> models::PortainerStack stack_create_kubernetes_file(endpoint_id, stacks_kubernetes_string_deployment_payload)
Deploy a new kubernetes stack from a file

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_kubernetes_string_deployment_payload** | [**StacksKubernetesStringDeploymentPayload**](StacksKubernetesStringDeploymentPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_kubernetes_git

> models::PortainerStack stack_create_kubernetes_git(endpoint_id, stacks_kubernetes_git_deployment_payload)
Deploy a new kubernetes stack from a git repository

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_kubernetes_git_deployment_payload** | [**StacksKubernetesGitDeploymentPayload**](StacksKubernetesGitDeploymentPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_create_kubernetes_url

> models::PortainerStack stack_create_kubernetes_url(endpoint_id, stacks_kubernetes_manifest_url_deployment_payload)
Deploy a new kubernetes stack from a url

Deploy a new stack into a Docker environment specified via the environment identifier. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**endpoint_id** | **i32** | Identifier of the environment that will be used to deploy the stack | [required] |
**stacks_kubernetes_manifest_url_deployment_payload** | [**StacksKubernetesManifestUrlDeploymentPayload**](StacksKubernetesManifestUrlDeploymentPayload.md) | stack config | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_delete

> stack_delete(id, endpoint_id, external)
Remove a stack

Remove a stack. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |
**external** | Option<**bool**> | Set to true to delete an external stack. Only external Swarm stacks are supported |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_delete_kubernetes_by_name

> stack_delete_kubernetes_by_name(name, endpoint_id, external)
Remove Kubernetes stacks by name

Remove a stack. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Stack name | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |
**external** | Option<**bool**> | Set to true to delete an external stack. Only external Swarm stacks are supported |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_file_inspect

> models::StacksStackFileResponse stack_file_inspect(id)
Retrieve the content of the Stack file for the specified stack

Get Stack file content. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |

### Return type

[**models::StacksStackFileResponse**](stacks.stackFileResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_git_redeploy

> models::PortainerStack stack_git_redeploy(id, stacks_stack_git_redploy_payload, endpoint_id)
Redeploy a stack

Pull and redeploy a stack via Git **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**stacks_stack_git_redploy_payload** | [**StacksStackGitRedployPayload**](StacksStackGitRedployPayload.md) | Git configs for pull and redeploy of a stack. **StackName** may only be populated for Kuberenetes stacks, and if specified with a blank string, it will be set to blank | [required] |
**endpoint_id** | Option<**i32**> | Stacks created before version 1.18.0 might not have an associated environment(endpoint) identifier. Use this optional parameter to set the environment(endpoint) identifier used by the stack. |  |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_inspect

> models::PortainerStack stack_inspect(id)
Inspect a stack

Retrieve details about a stack. **Access policy**: restricted

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_list

> Vec<models::PortainerStack> stack_list(filters)
List stacks

List all stacks based on the current user authorizations. Will return all stacks if using an administrator account otherwise it will only return the list of stacks the user have access to. Limited stacks will not be returned by this endpoint. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**filters** | Option<**String**> | Filters to process on the stack list. Encoded as JSON (a map[string]string). For example, {'SwarmID': 'jpofkc0i9uo9wtx1zesuk649w'} will only return stacks that are part of the specified Swarm cluster. Available filters: EndpointID, SwarmID. |  |

### Return type

[**Vec<models::PortainerStack>**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_migrate

> models::PortainerStack stack_migrate(id, stacks_stack_migrate_payload, endpoint_id)
Migrate a stack to another environment(endpoint)

Migrate a stack from an environment(endpoint) to another environment(endpoint). It will re-create the stack inside the target environment(endpoint) before removing the original stack. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**stacks_stack_migrate_payload** | [**StacksStackMigratePayload**](StacksStackMigratePayload.md) | Stack migration details | [required] |
**endpoint_id** | Option<**i32**> | Stacks created before version 1.18.0 might not have an associated environment(endpoint) identifier. Use this optional parameter to set the environment(endpoint) identifier used by the stack. |  |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_start

> models::PortainerStack stack_start(id, endpoint_id)
Starts a stopped Stack

Starts a stopped Stack. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_stop

> models::PortainerStack stack_stop(id, endpoint_id)
Stops a stopped Stack

Stops a stopped Stack. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_update

> models::PortainerStack stack_update(id, endpoint_id, stacks_update_swarm_stack_payload)
Update a stack

Update a stack, only for file based stacks. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**endpoint_id** | **i32** | Environment identifier | [required] |
**stacks_update_swarm_stack_payload** | [**StacksUpdateSwarmStackPayload**](StacksUpdateSwarmStackPayload.md) | Stack details | [required] |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stack_update_git

> models::PortainerStack stack_update_git(id, stacks_stack_git_update_payload, endpoint_id)
Update a stack's Git configs

Update the Git settings in a stack, e.g., RepositoryReferenceName and AutoUpdate **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Stack identifier | [required] |
**stacks_stack_git_update_payload** | [**StacksStackGitUpdatePayload**](StacksStackGitUpdatePayload.md) | Git configs for pull and redeploy a stack | [required] |
**endpoint_id** | Option<**i32**> | Stacks created before version 1.18.0 might not have an associated environment(endpoint) identifier. Use this optional parameter to set the environment(endpoint) identifier used by the stack. |  |

### Return type

[**models::PortainerStack**](portainer.Stack.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhook_invoke

> webhook_invoke(webhook_id)
Webhook for triggering stack updates from git

**Access policy**: public

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_id** | **String** | Stack identifier | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

