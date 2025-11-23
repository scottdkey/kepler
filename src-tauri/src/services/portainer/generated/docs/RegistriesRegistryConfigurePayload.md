# RegistriesRegistryConfigurePayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**authentication** | **bool** | Is authentication against this registry enabled | 
**password** | Option<**String**> | Password used to authenticate against this registry. required when Authentication is true | [optional]
**region** | Option<**String**> | ECR region | [optional]
**tls** | Option<**bool**> | Use TLS | [optional]
**tlscacert_file** | Option<**Vec<i32>**> | The TLS CA certificate file | [optional]
**tlscert_file** | Option<**Vec<i32>**> | The TLS client certificate file | [optional]
**tlskey_file** | Option<**Vec<i32>**> | The TLS client key file | [optional]
**tlsskip_verify** | Option<**bool**> | Skip the verification of the server TLS certificate | [optional]
**username** | Option<**String**> | Username used to authenticate against this registry. Required when Authentication is true | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


