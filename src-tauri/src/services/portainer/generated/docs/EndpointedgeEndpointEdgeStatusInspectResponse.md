# EndpointedgeEndpointEdgeStatusInspectResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checkin** | Option<**i32**> | The current value of CheckinInterval | [optional]
**credentials** | Option<**String**> |  | [optional]
**port** | Option<**i32**> | The tunnel port | [optional]
**schedules** | Option<[**Vec<models::EndpointedgeEdgeJobResponse>**](endpointedge.edgeJobResponse.md)> | List of requests for jobs to run on the environment(endpoint) | [optional]
**stacks** | Option<[**Vec<models::EndpointedgeStackStatusResponse>**](endpointedge.stackStatusResponse.md)> | List of stacks to be deployed on the environments(endpoints) | [optional]
**status** | Option<**String**> | Status represents the environment(endpoint) status | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


