# provider

[Package atlas](index.md) · [Source](../../src/lib.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `prepare_summary_request` | `compaction_summary::prepare_summary_request` | `pub` |
| `summary_artifact_arguments` | `compaction_summary::summary_artifact_arguments` | `pub` |
| `summary_completion_artifact` | `compaction_summary::summary_completion_artifact` | `pub` |
| `OAUTH_GRANT_KIND` | `oauth::OAUTH_GRANT_KIND` | `pub` |
| `OAuthExchangeError` | `oauth::OAuthExchangeError` | `pub` |
| `OAuthGrant` | `oauth::OAuthGrant` | `pub` |
| `OAuthTokenExchange` | `oauth::OAuthTokenExchange` | `pub` |
| `mint_oauth_grant` | `oauth::mint_oauth_grant` | `pub` |
| `revoke_oauth_grant` | `oauth::revoke_oauth_grant` | `pub` |
| `revoke_refresh_grant_remote` | `oauth::revoke_refresh_grant_remote` | `pub` |
| `rotate_oauth_grant` | `oauth::rotate_oauth_grant` | `pub` |
| `DeferredToolDefinition` | `native_deferred::DeferredToolDefinition` | `pub` |
| `DeferredToolReference` | `native_deferred::DeferredToolReference` | `pub` |
| `NativeDeferredTools` | `native_deferred::NativeDeferredTools` | `pub` |
| `EnvironmentSecretStore` | `environment_secrets::EnvironmentSecretStore` | `pub` |
| `BrokerDecision` | `credential::BrokerDecision` | `pub` |
| `BrokerError` | `credential::BrokerError` | `pub` |
| `CredentialBroker` | `credential::CredentialBroker` | `pub` |
| `CredentialBrokerControl` | `credential::CredentialBrokerControl` | `pub` |
| `CredentialClient` | `credential::CredentialClient` | `pub` |
| `CredentialClientError` | `credential::CredentialClientError` | `pub` |
| `CredentialControlError` | `credential::CredentialControlError` | `pub` |
| `CredentialDecoder` | `credential::CredentialDecoder` | `pub` |
| `CredentialError` | `credential::CredentialError` | `pub` |
| `CredentialFrameError` | `credential::CredentialFrameError` | `pub` |
| `CredentialGet` | `credential::CredentialGet` | `pub` |
| `CredentialMaterial` | `credential::CredentialMaterial` | `pub` |
| `CredentialMessage` | `credential::CredentialMessage` | `pub` |
| `CredentialScope` | `credential::CredentialScope` | `pub` |
| `RevokedCredentialScope` | `credential::RevokedCredentialScope` | `pub` |
| `credential_request_id` | `credential::credential_request_id` | `pub` |
| `decode_credential_frame` | `credential::decode_credential_frame` | `pub` |
| `encode_credential_frame` | `credential::encode_credential_frame` | `pub` |
| `serve_credential_channel` | `credential::serve_credential_channel` | `pub` |
| `start_credential_channel` | `credential::start_credential_channel` | `pub` |
| `DialectError` | `dialect::DialectError` | `pub` |
| `DialectId` | `dialect::DialectId` | `pub` |
| `NativeDeferredMode` | `dialect::NativeDeferredMode` | `pub` |
| `ProviderTarget` | `dialect::ProviderTarget` | `pub` |
| `ResolvedDialectProfile` | `dialect::ResolvedDialectProfile` | `pub` |
| `RouteEvidence` | `dialect::RouteEvidence` | `pub` |
| `SupportedDialect` | `dialect::SupportedDialect` | `pub` |
| `ThinkingWire` | `dialect::ThinkingWire` | `pub` |
| `epoch_profile` | `dialect::epoch_profile` | `pub` |
| `resolve_profile` | `dialect::resolve_profile` | `pub` |
| `supported_dialects` | `dialect::supported_dialects` | `pub` |
| `validate_epoch_target` | `dialect::validate_epoch_target` | `pub` |
| `validate_provider` | `dialect::validate_provider` | `pub` |
| `validate_target` | `dialect::validate_target` | `pub` |
| `HttpRuntime` | `http::HttpRuntime` | `pub` |
| `HttpRuntimeError` | `http::HttpRuntimeError` | `pub` |
| `HttpStatusClass` | `http::HttpStatusClass` | `pub` |
| `classify_status` | `http::classify_status` | `pub` |
| `ContentBlock` | `normalize::ContentBlock` | `pub` |
| `FinishReason` | `normalize::FinishReason` | `pub` |
| `INVALID_ARGUMENTS_KEY` | `normalize::INVALID_ARGUMENTS_KEY` | `pub` |
| `ProviderCompletion` | `normalize::ProviderCompletion` | `pub` |
| `ProviderFailure` | `normalize::ProviderFailure` | `pub` |
| `ProviderFrame` | `normalize::ProviderFrame` | `pub` |
| `ProviderStreamDecoder` | `normalize::ProviderStreamDecoder` | `pub` |
| `ProviderTerminal` | `normalize::ProviderTerminal` | `pub` |
| `ToolCall` | `normalize::ToolCall` | `pub` |
| `Usage` | `normalize::Usage` | `pub` |
| `invalid_arguments_detail` | `normalize::invalid_arguments_detail` | `pub` |
| `invalid_arguments_sentinel` | `normalize::invalid_arguments_sentinel` | `pub` |
| `normalize_dialect_response` | `normalize::normalize_dialect_response` | `pub` |
| `normalize_dialect_sse_stream` | `normalize::normalize_dialect_sse_stream` | `pub` |
| `normalize_response` | `normalize::normalize_response` | `pub` |
| `normalize_sse_stream` | `normalize::normalize_sse_stream` | `pub` |
| `partial_fragment_call_ids` | `normalize::partial_fragment_call_ids` | `pub` |
| `repair_tool_arguments` | `normalize::repair_tool_arguments` | `pub` |
| `AdapterId` | `request::AdapterId` | `pub` |
| `PrepareError` | `request::PrepareError` | `pub` |
| `PrepareInput` | `request::PrepareInput` | `pub` |
| `PreparedRequest` | `request::PreparedRequest` | `pub` |
| `ProviderCapabilities` | `request::ProviderCapabilities` | `pub` |
| `ToolChoice` | `request::ToolChoice` | `pub` |
| `endpoint_origin` | `request::endpoint_origin` | `pub` |
| `prepare` | `request::prepare` | `pub` |
| `prepare_interaction_poll` | `request::prepare_interaction_poll` | `pub` |
| `prepare_with_native_deferred_tools` | `request::prepare_with_native_deferred_tools` | `pub` |
| `prepare_with_tool_choice` | `request::prepare_with_tool_choice` | `pub` |
| `provider_query_key` | `request::provider_query_key` | `pub` |
| `provider_request_digest` | `request::provider_request_digest` | `pub` |
| `provider_request_digest_for_dialect` | `request::provider_request_digest_for_dialect` | `pub` |
| `CredentialAvailability` | `secret_store::CredentialAvailability` | `pub` |
| `MemorySecretStore` | `secret_store::MemorySecretStore` | `pub` |
| `ResolveBindingsError` | `secret_store::ResolveBindingsError` | `pub` |
| `ResolvedCredentialBindings` | `secret_store::ResolvedCredentialBindings` | `pub` |
| `SecretMutationAuthority` | `secret_store::SecretMutationAuthority` | `pub` |
| `SecretRecord` | `secret_store::SecretRecord` | `pub` |
| `SecretResolution` | `secret_store::SecretResolution` | `pub` |
| `SecretStore` | `secret_store::SecretStore` | `pub` |
| `SecretStoreError` | `secret_store::SecretStoreError` | `pub` |
| `resolve_config_credentials` | `secret_store::resolve_config_credentials` | `pub` |
| `SseDecoder` | `sse::SseDecoder` | `pub` |
| `SseError` | `sse::SseError` | `pub` |
| `SseEvent` | `sse::SseEvent` | `pub` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `provider::compaction_summary` | `private` |  |
| `provider::credential` | `private` |  |
| `provider::oauth` | `private` |  |
| `provider::dialect` | `private` |  |
| `provider::http` | `private` |  |
| `provider::native_deferred` | `private` |  |
| `provider::normalize` | `private` |  |
| `provider::environment_secrets` | `private` |  |
| `provider::request` | `private` |  |
| `provider::secret_store` | `private` |  |
| `provider::sse` | `private` |  |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
