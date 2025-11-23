# EdgeDeployerOptionsPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**prune** | Option<**bool**> | Prune is a flag indicating if the agent must prune the containers or not when creating/updating an edge stack This flag drives `docker compose up --remove-orphans` and `docker stack up --prune` options Used only for EE | [optional]
**remove_volumes** | Option<**bool**> | RemoveVolumes is a flag indicating if the agent must remove the named volumes declared in the compose file and anonymouse volumes attached to containers This flag drives `docker compose down --volumes` option Used only for EE | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


