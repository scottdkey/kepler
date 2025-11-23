# StacksUpdateSwarmStackPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**env** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | A list of environment(endpoint) variables used during stack deployment | [optional]
**prune** | Option<**bool**> | Prune services that are no longer referenced (only available for Swarm stacks) | [optional]
**pull_image** | Option<**bool**> | Force a pulling to current image with the original tag though the image is already the latest | [optional]
**stack_file_content** | Option<**String**> | New content of the Stack file | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


