# GithubComPortainerPortainerPkgLibhelmReleaseRelease

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**app_version** | Option<**String**> | AppVersion is the app version of the release. | [optional]
**chart** | Option<[**models::ReleaseChart**](release.Chart.md)> | Chart is the chart that was released. | [optional]
**chart_reference** | Option<[**models::ReleaseChartReference**](release.ChartReference.md)> | ChartReference are the labels that are used to identify the chart source. | [optional]
**config** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | Config is the set of extra Values added to the chart. These values override the default values inside of the chart. | [optional]
**hooks** | Option<[**Vec<models::GithubComPortainerPortainerPkgLibhelmReleaseHook>**](github_com_portainer_portainer_pkg_libhelm_release.Hook.md)> | Hooks are all of the hooks declared for this release. | [optional]
**info** | Option<[**models::GithubComPortainerPortainerPkgLibhelmReleaseInfo**](github_com_portainer_portainer_pkg_libhelm_release.Info.md)> | Info provides information about a release | [optional]
**manifest** | Option<**String**> | Manifest is the string representation of the rendered template. | [optional]
**name** | Option<**String**> | Name is the name of the release | [optional]
**namespace** | Option<**String**> | Namespace is the kubernetes namespace of the release. | [optional]
**values** | Option<[**models::ReleaseValues**](release.Values.md)> | Values are the values used to deploy the chart. | [optional]
**version** | Option<**i32**> | Version is an int which represents the revision of the release. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


