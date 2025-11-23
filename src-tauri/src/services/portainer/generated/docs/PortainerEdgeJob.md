# PortainerEdgeJob

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**created** | Option<**i32**> |  | [optional]
**cron_expression** | Option<**String**> |  | [optional]
**edge_groups** | Option<**Vec<i32>**> |  | [optional]
**endpoints** | Option<[**std::collections::HashMap<String, models::PortainerEdgeJobEndpointMeta>**](portainer.EdgeJobEndpointMeta.md)> |  | [optional]
**id** | Option<**i32**> | EdgeJob Identifier | [optional]
**name** | Option<**String**> |  | [optional]
**recurring** | Option<**bool**> |  | [optional]
**script_path** | Option<**String**> |  | [optional]
**version** | Option<**i32**> |  | [optional]
**group_logs_collection** | Option<[**std::collections::HashMap<String, models::PortainerEdgeJobEndpointMeta>**](portainer.EdgeJobEndpointMeta.md)> | Field used for log collection of Endpoints belonging to EdgeGroups | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


