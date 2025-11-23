# ReleaseMetadata

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**annotations** | Option<**std::collections::HashMap<String, String>**> | Annotations are additional mappings uninterpreted by Helm, made available for inspection by other applications. | [optional]
**api_version** | Option<**String**> | The API Version of this chart. Required. | [optional]
**app_version** | Option<**String**> | The version of the application enclosed inside of this chart. | [optional]
**condition** | Option<**String**> | The condition to check to enable chart | [optional]
**dependencies** | Option<[**Vec<models::ReleaseDependency>**](release.Dependency.md)> | Dependencies are a list of dependencies for a chart. | [optional]
**deprecated** | Option<**bool**> | Whether or not this chart is deprecated | [optional]
**description** | Option<**String**> | A one-sentence description of the chart | [optional]
**home** | Option<**String**> | The URL to a relevant project page, git repo, or contact person | [optional]
**icon** | Option<**String**> | The URL to an icon file. | [optional]
**keywords** | Option<**Vec<String>**> | A list of string keywords | [optional]
**kube_version** | Option<**String**> | KubeVersion is a SemVer constraint specifying the version of Kubernetes required. | [optional]
**maintainers** | Option<[**Vec<models::ReleaseMaintainer>**](release.Maintainer.md)> | A list of name and URL/email address combinations for the maintainer(s) | [optional]
**name** | Option<**String**> | The name of the chart. Required. | [optional]
**sources** | Option<**Vec<String>**> | Source is the URL to the source code of this chart | [optional]
**tags** | Option<**String**> | The tags to check to enable chart | [optional]
**r#type** | Option<**String**> | Specifies the chart type: application or library | [optional]
**version** | Option<**String**> | A SemVer 2 conformant version string of the chart. Required. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


