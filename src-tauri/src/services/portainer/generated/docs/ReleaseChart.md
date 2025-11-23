# ReleaseChart

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**files** | Option<[**Vec<models::ReleaseFile>**](release.File.md)> | Files are miscellaneous files in a chart archive, e.g. README, LICENSE, etc. | [optional]
**lock** | Option<[**models::ReleaseLock**](release.Lock.md)> | Lock is the contents of Chart.lock. | [optional]
**metadata** | Option<[**models::ReleaseMetadata**](release.Metadata.md)> | Metadata is the contents of the Chartfile. | [optional]
**schema** | Option<**Vec<i32>**> | Schema is an optional JSON schema for imposing structure on Values | [optional]
**templates** | Option<[**Vec<models::ReleaseFile>**](release.File.md)> | Templates for this chart. | [optional]
**values** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | Values are default config for this chart. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


