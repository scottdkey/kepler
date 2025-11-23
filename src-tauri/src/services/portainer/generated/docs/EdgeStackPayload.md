# EdgeStackPayload

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**always_clone_git_repo_for_relative_path** | Option<**bool**> | AlwaysCloneGitRepoForRelativePath is a flag indicating if the agent must always clone the git repository for relative path. This field is only valid when SupportRelativePath is true. Used only for EE | [optional]
**deployer_options_payload** | Option<[**models::EdgeDeployerOptionsPayload**](edge.DeployerOptionsPayload.md)> |  | [optional]
**dir_entries** | Option<[**Vec<models::FilesystemDirEntry>**](filesystem.DirEntry.md)> | Content of stack folder | [optional]
**edge_update_id** | Option<**i32**> | EdgeUpdateID is the ID of the edge update related to this stack. Used only for EE | [optional]
**entry_file_name** | Option<**String**> | Name of the stack entry file | [optional]
**env_vars** | Option<[**Vec<models::PortainerPair>**](portainer.Pair.md)> | Used only for EE EnvVars is a list of environment variables to inject into the stack | [optional]
**filesystem_path** | Option<**String**> | Mount point for relative path | [optional]
**id** | Option<**i32**> | ID of the stack | [optional]
**name** | Option<**String**> | Name of the stack | [optional]
**namespace** | Option<**String**> | Namespace to use for kubernetes stack. Keep empty to use the manifest namespace. | [optional]
**pre_pull_image** | Option<**bool**> | PrePullImage is a flag indicating if the agent must pull the image before deploying the stack. Used only for EE | [optional]
**re_pull_image** | Option<**bool**> | RePullImage is a flag indicating if the agent must pull the image if it is already present on the node. Used only for EE | [optional]
**ready_re_pull_image** | Option<**bool**> | Used only for EE async edge agent ReadyRePullImage is a flag to indicate whether the auto update is trigger to re-pull image | [optional]
**registry_credentials** | Option<[**Vec<models::EdgeRegistryCredentials>**](edge.RegistryCredentials.md)> | RegistryCredentials holds the credentials for a Docker registry. Used only for EE | [optional]
**retry_deploy** | Option<**bool**> | RetryDeploy is a flag indicating if the agent must retry to deploy the stack if it fails. Used only for EE | [optional]
**retry_period** | Option<**i32**> | RetryPeriod specifies the duration, in seconds, for which the agent should continue attempting to deploy the stack after a failure Used only for EE | [optional]
**rollback_to** | Option<**i32**> | RollbackTo specifies the stack file version to rollback to (only support to rollback to the last version currently) | [optional]
**stack_file_content** | Option<**String**> | Content of the stack file (for compatibility to agent version less than 2.19.0) | [optional]
**support_relative_path** | Option<**bool**> | Is relative path supported | [optional]
**version** | Option<**i32**> | Version of the stack file | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


