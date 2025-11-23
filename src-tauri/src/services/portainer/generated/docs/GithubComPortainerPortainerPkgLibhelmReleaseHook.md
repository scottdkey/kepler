# GithubComPortainerPortainerPkgLibhelmReleaseHook

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**delete_policies** | Option<**Vec<String>**> | DeletePolicies are the policies that indicate when to delete the hook | [optional]
**events** | Option<**Vec<String>**> | Events are the events that this hook fires on. | [optional]
**kind** | Option<**String**> | Kind is the Kubernetes kind. | [optional]
**last_run** | Option<[**models::GithubComPortainerPortainerPkgLibhelmReleaseHookExecution**](github_com_portainer_portainer_pkg_libhelm_release.HookExecution.md)> | LastRun indicates the date/time this was last run. | [optional]
**manifest** | Option<**String**> | Manifest is the manifest contents. | [optional]
**name** | Option<**String**> |  | [optional]
**path** | Option<**String**> | Path is the chart-relative path to the template. | [optional]
**weight** | Option<**i32**> | Weight indicates the sort order for execution among similar Hook type | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


