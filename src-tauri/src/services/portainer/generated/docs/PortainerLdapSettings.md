# PortainerLdapSettings

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**anonymous_mode** | Option<**bool**> | Enable this option if the server is configured for Anonymous access. When enabled, ReaderDN and Password will not be used | [optional]
**auto_create_users** | Option<**bool**> | Automatically provision users and assign them to matching LDAP group names | [optional]
**group_search_settings** | Option<[**Vec<models::PortainerLdapGroupSearchSettings>**](portainer.LDAPGroupSearchSettings.md)> |  | [optional]
**password** | Option<**String**> | Password of the account that will be used to search users | [optional]
**reader_dn** | Option<**String**> | Account that will be used to search for users | [optional]
**search_settings** | Option<[**Vec<models::PortainerLdapSearchSettings>**](portainer.LDAPSearchSettings.md)> |  | [optional]
**start_tls** | Option<**bool**> | Whether LDAP connection should use StartTLS | [optional]
**tls_config** | Option<[**models::PortainerTlsConfiguration**](portainer.TLSConfiguration.md)> |  | [optional]
**url** | Option<**String**> | URL or IP address of the LDAP server | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


