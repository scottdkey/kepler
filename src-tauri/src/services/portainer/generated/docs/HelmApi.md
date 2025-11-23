# \HelmApi

All URIs are relative to */api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**helm_delete**](HelmApi.md#helm_delete) | **DELETE** /endpoints/{id}/kubernetes/helm/{release} | Delete Helm Release
[**helm_get**](HelmApi.md#helm_get) | **GET** /endpoints/{id}/kubernetes/helm/{name} | Get a helm release
[**helm_get_history**](HelmApi.md#helm_get_history) | **GET** /endpoints/{id}/kubernetes/helm/{release}/history | Get a historical list of releases
[**helm_install**](HelmApi.md#helm_install) | **POST** /endpoints/{id}/kubernetes/helm | Install Helm Chart
[**helm_list**](HelmApi.md#helm_list) | **GET** /endpoints/{id}/kubernetes/helm | List Helm Releases
[**helm_repo_search**](HelmApi.md#helm_repo_search) | **GET** /templates/helm | Search Helm Charts
[**helm_rollback**](HelmApi.md#helm_rollback) | **POST** /endpoints/{id}/kubernetes/helm/{release}/rollback | Rollback a helm release
[**helm_show**](HelmApi.md#helm_show) | **GET** /templates/helm/{command} | Show Helm Chart Information
[**helm_user_repositories_list**](HelmApi.md#helm_user_repositories_list) | **GET** /users/{id}/helm/repositories | List a users helm repositories
[**helm_user_repository_create**](HelmApi.md#helm_user_repository_create) | **POST** /users/{id}/helm/repositories | Create a user helm repository
[**helm_user_repository_delete**](HelmApi.md#helm_user_repository_delete) | **DELETE** /users/{id}/helm/repositories/{repositoryID} | Delete a users helm repositoryies



## helm_delete

> helm_delete(id, release, namespace)
Delete Helm Release

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**release** | **String** | The name of the release/application to uninstall | [required] |
**namespace** | Option<**String**> | An optional namespace |  |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_get

> models::GithubComPortainerPortainerPkgLibhelmReleaseRelease helm_get(id, name, namespace, show_resources, revision)
Get a helm release

Get details of a helm release by release name **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**name** | **String** | Helm release name | [required] |
**namespace** | Option<**String**> | specify an optional namespace |  |
**show_resources** | Option<**bool**> | show resources of the release |  |
**revision** | Option<**i32**> | specify an optional revision |  |

### Return type

[**models::GithubComPortainerPortainerPkgLibhelmReleaseRelease**](github_com_portainer_portainer_pkg_libhelm_release.Release.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_get_history

> Vec<models::GithubComPortainerPortainerPkgLibhelmReleaseRelease> helm_get_history(id, name, namespace)
Get a historical list of releases

Get a historical list of releases by release name **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**name** | **String** | Helm release name | [required] |
**namespace** | Option<**String**> | specify an optional namespace |  |

### Return type

[**Vec<models::GithubComPortainerPortainerPkgLibhelmReleaseRelease>**](github_com_portainer_portainer_pkg_libhelm_release.Release.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_install

> models::GithubComPortainerPortainerPkgLibhelmReleaseRelease helm_install(id, helm_install_chart_payload, dry_run)
Install Helm Chart

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**helm_install_chart_payload** | [**HelmInstallChartPayload**](HelmInstallChartPayload.md) | Chart details | [required] |
**dry_run** | Option<**bool**> | Dry run |  |

### Return type

[**models::GithubComPortainerPortainerPkgLibhelmReleaseRelease**](github_com_portainer_portainer_pkg_libhelm_release.Release.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_list

> Vec<models::ReleaseReleaseElement> helm_list(id, namespace, filter, selector)
List Helm Releases

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**namespace** | Option<**String**> | specify an optional namespace |  |
**filter** | Option<**String**> | specify an optional filter |  |
**selector** | Option<**String**> | specify an optional selector |  |

### Return type

[**Vec<models::ReleaseReleaseElement>**](release.ReleaseElement.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_repo_search

> String helm_repo_search(repo, chart, use_cache)
Search Helm Charts

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**repo** | **String** | Helm repository URL | [required] |
**chart** | Option<**String**> | Helm chart name |  |
**use_cache** | Option<**String**> | If true will use cache to search |  |

### Return type

**String**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_rollback

> models::GithubComPortainerPortainerPkgLibhelmReleaseRelease helm_rollback(id, release, namespace, revision, wait, wait_for_jobs, recreate, force, timeout)
Rollback a helm release

Rollback a helm release to a previous revision **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | Environment(Endpoint) identifier | [required] |
**release** | **String** | Helm release name | [required] |
**namespace** | Option<**String**> | specify an optional namespace |  |
**revision** | Option<**i32**> | specify the revision to rollback to (defaults to previous revision if not specified) |  |
**wait** | Option<**bool**> | wait for resources to be ready (default: false) |  |
**wait_for_jobs** | Option<**bool**> | wait for jobs to complete before marking the release as successful (default: false) |  |
**recreate** | Option<**bool**> | performs pods restart for the resource if applicable (default: true) |  |
**force** | Option<**bool**> | force resource update through delete/recreate if needed (default: false) |  |
**timeout** | Option<**i32**> | time to wait for any individual Kubernetes operation in seconds (default: 300) |  |

### Return type

[**models::GithubComPortainerPortainerPkgLibhelmReleaseRelease**](github_com_portainer_portainer_pkg_libhelm_release.Release.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_show

> String helm_show(repo, chart, version, command)
Show Helm Chart Information

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**repo** | **String** | Helm repository URL | [required] |
**chart** | **String** | Chart name | [required] |
**version** | **String** | Chart version | [required] |
**command** | **String** | chart/values/readme | [required] |

### Return type

**String**

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_user_repositories_list

> models::UsersHelmUserRepositoryResponse helm_user_repositories_list(id)
List a users helm repositories

Inspect a user helm repositories. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |

### Return type

[**models::UsersHelmUserRepositoryResponse**](users.helmUserRepositoryResponse.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_user_repository_create

> models::PortainerHelmUserRepository helm_user_repository_create(id, users_add_helm_repo_url_payload)
Create a user helm repository

Create a user helm repository. **Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |
**users_add_helm_repo_url_payload** | [**UsersAddHelmRepoUrlPayload**](UsersAddHelmRepoUrlPayload.md) | Helm Repository | [required] |

### Return type

[**models::PortainerHelmUserRepository**](portainer.HelmUserRepository.md)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## helm_user_repository_delete

> helm_user_repository_delete(id, repository_id)
Delete a users helm repositoryies

**Access policy**: authenticated

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i32** | User identifier | [required] |
**repository_id** | **i32** | Repository identifier | [required] |

### Return type

 (empty response body)

### Authorization

[jwt](../README.md#jwt), [ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

