# V1ContainerResizePolicy

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resource_name** | Option<[**models::V1ResourceName**](v1.ResourceName.md)> | Name of the resource to which this resource resize policy applies. Supported values: cpu, memory. | [optional]
**restart_policy** | Option<[**models::V1ResourceResizeRestartPolicy**](v1.ResourceResizeRestartPolicy.md)> | Restart policy to apply when specified resource is resized. If not specified, it defaults to NotRequired. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


