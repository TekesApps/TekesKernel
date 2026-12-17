# provider::http

[Package atlas](index.md) · [Source](../../src/http.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [provider::http::MAX_RESPONSE](../../src/http.rs#L16) | const_item | `private` |  |
| [provider::http::RESPONSE_IDLE](../../src/http.rs#L17) | const_item | `private` |  |
| [provider::http::HttpStatusClass](../../src/http.rs#L20) | enum_item | `pub` |  |
| [provider::http::wholesale_limited](../../src/http.rs#L32) | function_item | `pub` |  |
| [provider::http::classify_status](../../src/http.rs#L36) | function_item | `pub` |  |
| [provider::http::HttpRuntimeError](../../src/http.rs#L46) | enum_item | `pub` |  |
| [provider::http::HttpRuntime](../../src/http.rs#L55) | struct_item | `pub` |  |
| [provider::http::HttpRuntime::new](../../src/http.rs#L62) | function_item | `pub` |  |
| [provider::http::HttpRuntime::with_response_capture](../../src/http.rs#L83) | function_item | `pub` |  |
| [provider::http::HttpRuntime::send](../../src/http.rs#L88) | function_item | `pub` |  |
| [provider::http::HttpRuntime::poll_interaction](../../src/http.rs#L100) | function_item | `pub` |  |
| [provider::http::HttpRuntime::poll_interaction_with_transport](../../src/http.rs#L110) | function_item | `pub` |  |
| [provider::http::HttpRuntime::send_with_frames](../../src/http.rs#L135) | function_item | `pub` |  |
| [provider::http::HttpRuntime::send_with_frames_and_wall](../../src/http.rs#L153) | function_item | `pub` |  |
| [provider::http::HttpRuntime::send_dialect_with_frames_and_wall_transport](../../src/http.rs#L179) | function_item | `pub` |  |
| [provider::http::HttpRuntime::send_async](../../src/http.rs#L202) | function_item | `private` |  |
| [provider::http::HttpRuntime::send_async::MAX_FAILURE_BODY](../../src/http.rs#L286) | const_item | `private` |  |
| [provider::http::transport_detail](../../src/http.rs#L545) | function_item | `private` |  |
| [provider::http::bounded_detail](../../src/http.rs#L568) | function_item | `private` |  |
| [provider::http::transport_request_url](../../src/http.rs#L582) | function_item | `private` |  |
| [provider::http::WaitResult](../../src/http.rs#L609) | enum_item | `private` |  |
| [provider::http::wait_with_cancellation](../../src/http.rs#L615) | function_item | `private` |  |
| [provider::http::contains_secret](../../src/http.rs#L636) | function_item | `private` |  |
| [provider::http::HttpRuntime::default](../../src/http.rs#L653) | function_item | `private` |  |
| [provider::http::wholesale_tests::cloudflare_wholesale_402_is_an_admission_limit_not_a_terminal_verdict](../../src/http.rs#L663) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `Arc` | `std::sync::Arc` | `private` |
| `AtomicBool` | `std::sync::atomic::AtomicBool` | `private` |
| `Ordering` | `std::sync::atomic::Ordering` | `private` |
| `Duration` | `std::time::Duration` | `private` |
| `Instant` | `std::time::Instant` | `private` |
| `StreamExt` | `futures_util::StreamExt` | `private` |
| `Client` | `reqwest::Client` | `private` |
| `StatusCode` | `reqwest::StatusCode` | `private` |
| `Policy` | `reqwest::redirect::Policy` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `AdapterId` | `crate::AdapterId` | `private` |
| `DialectId` | `crate::DialectId` | `private` |
| `PreparedRequest` | `crate::PreparedRequest` | `private` |
| `ProviderCompletion` | `crate::ProviderCompletion` | `private` |
| `ProviderFailure` | `crate::ProviderFailure` | `private` |
| `ProviderFrame` | `crate::ProviderFrame` | `private` |
| `ProviderStreamDecoder` | `crate::ProviderStreamDecoder` | `private` |
| `normalize_dialect_response` | `crate::normalize_dialect_response` | `private` |
| `normalize_response` | `crate::normalize_response` | `private` |
| `HttpStatusClass` | `super::HttpStatusClass` | `private` |
| `classify_status` | `super::classify_status` | `private` |
| `wholesale_limited` | `super::wholesale_limited` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `provider::http::wholesale_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–17: 17 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::http::HttpRuntime::poll_interaction"]
  n1["provider::http::HttpRuntime::poll_interaction_with_transport"]
  n2["provider::http::HttpRuntime::send_with_frames"]
  n3["provider::http::HttpRuntime::send_with_frames_and_wall"]
  n4["provider::http::HttpRuntime::send_dialect_with_frames_and_wall_transport"]
  n5["provider::http::HttpRuntime::send_async"]
  n6["provider::http::wholesale_limited"]
  n7["provider::http::classify_status"]
  n8["provider::http::transport_detail"]
  n9["provider::http::bounded_detail"]
  n10["provider::http::transport_request_url"]
  n11["provider::http::wait_with_cancellation"]
  n12["provider::http::HttpRuntime::new"]
  n13["provider::http::contains_secret"]
  n14["provider::http::HttpRuntime::default"]
  n15["provider::http::HttpRuntime::with_response_capture"]
  n16["provider::http::HttpRuntime::send"]
  n17["provider::normalize::normalize_response"]
  n18["provider::normalize::normalize_dialect_response"]
  n19["provider::normalize::ProviderStreamDecoder::new"]
  n0 --> n1
  n1 --> n5
  n2 --> n3
  n3 --> n5
  n4 --> n5
  n5 --> n6
  n5 --> n7
  n5 --> n8
  n5 --> n9
  n5 --> n10
  n5 --> n11
  n5 --> n13
  n5 --> n17
  n5 --> n18
  n5 --> n19
  n8 --> n9
  n16 --> n2
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `RESPONSE_IDLE` | `Duration::from_secs` | [17](../../src/http.rs#L17) | external-constructor-callback-or-unresolved |
| `wholesale_limited` | `body.to_ascii_lowercase().contains` | [33](../../src/http.rs#L33) | receiver-type-required |
| `wholesale_limited` | `body.to_ascii_lowercase` | [33](../../src/http.rs#L33) | receiver-type-required |
| `new` | `Client::builder()             .connect_timeout(Duration::from_secs(30))             .redirect(Policy::none())             .build()             .map_err` | [63](../../src/http.rs#L63) | receiver-type-required |
| `new` | `Client::builder()             .connect_timeout(Duration::from_secs(30))             .redirect(Policy::none())             .build` | [63](../../src/http.rs#L63) | receiver-type-required |
| `new` | `Client::builder()             .connect_timeout(Duration::from_secs(30))             .redirect` | [63](../../src/http.rs#L63) | receiver-type-required |
| `new` | `Client::builder()             .connect_timeout` | [63](../../src/http.rs#L63) | receiver-type-required |
| `new` | `Client::builder` | [63](../../src/http.rs#L63) | external-constructor-callback-or-unresolved |
| `new` | `Duration::from_secs` | [64](../../src/http.rs#L64) | external-constructor-callback-or-unresolved |
| `new` | `Policy::none` | [65](../../src/http.rs#L65) | external-constructor-callback-or-unresolved |
| `new` | `HttpRuntimeError::Request` | [67](../../src/http.rs#L67), [72](../../src/http.rs#L72) | external-constructor-callback-or-unresolved |
| `new` | `error.to_string` | [67](../../src/http.rs#L67), [72](../../src/http.rs#L72) | receiver-type-required |
| `new` | `tokio::runtime::Builder::new_current_thread()             .enable_io()             .enable_time()             .build()             .map_err` | [68](../../src/http.rs#L68) | receiver-type-required |
| `new` | `tokio::runtime::Builder::new_current_thread()             .enable_io()             .enable_time()             .build` | [68](../../src/http.rs#L68) | receiver-type-required |
| `new` | `tokio::runtime::Builder::new_current_thread()             .enable_io()             .enable_time` | [68](../../src/http.rs#L68) | receiver-type-required |
| `new` | `tokio::runtime::Builder::new_current_thread()             .enable_io` | [68](../../src/http.rs#L68) | receiver-type-required |
| `new` | `tokio::runtime::Builder::new_current_thread` | [68](../../src/http.rs#L68) | external-constructor-callback-or-unresolved |
| `new` | `Ok` | [73](../../src/http.rs#L73) | external-constructor-callback-or-unresolved |
| `with_response_capture` | `Some` | [84](../../src/http.rs#L84) | external-constructor-callback-or-unresolved |
| `send` | `self.send_with_frames` | [95](../../src/http.rs#L95) | [provider::http::HttpRuntime::send_with_frames](../../src/http.rs#L135) |
| `send` | `Ok` | [95](../../src/http.rs#L95) | external-constructor-callback-or-unresolved |
| `poll_interaction` | `self.poll_interaction_with_transport` | [106](../../src/http.rs#L106) | [provider::http::HttpRuntime::poll_interaction_with_transport](../../src/http.rs#L110) |
| `poll_interaction_with_transport` | `Err` | [119](../../src/http.rs#L119) | external-constructor-callback-or-unresolved |
| `poll_interaction_with_transport` | `HttpRuntimeError::Request` | [119](../../src/http.rs#L119) | external-constructor-callback-or-unresolved |
| `poll_interaction_with_transport` | `"poll_interaction requires a GET prepared request".to_owned` | [120](../../src/http.rs#L120) | receiver-type-required |
| `poll_interaction_with_transport` | `self.runtime.block_on` | [123](../../src/http.rs#L123) | receiver-type-required |
| `poll_interaction_with_transport` | `self.send_async` | [123](../../src/http.rs#L123) | [provider::http::HttpRuntime::send_async](../../src/http.rs#L202) |
| `poll_interaction_with_transport` | `Some` | [125](../../src/http.rs#L125) | external-constructor-callback-or-unresolved |
| `poll_interaction_with_transport` | `Ok` | [131](../../src/http.rs#L131) | external-constructor-callback-or-unresolved |
| `send_with_frames` | `self.send_with_frames_and_wall` | [143](../../src/http.rs#L143) | [provider::http::HttpRuntime::send_with_frames_and_wall](../../src/http.rs#L153) |
| `send_with_frames_and_wall` | `self.runtime.block_on` | [162](../../src/http.rs#L162) | receiver-type-required |
| `send_with_frames_and_wall` | `self.send_async` | [162](../../src/http.rs#L162) | [provider::http::HttpRuntime::send_async](../../src/http.rs#L202) |
| `send_dialect_with_frames_and_wall_transport` | `self.runtime.block_on` | [189](../../src/http.rs#L189) | receiver-type-required |
| `send_dialect_with_frames_and_wall_transport` | `self.send_async` | [189](../../src/http.rs#L189) | [provider::http::HttpRuntime::send_async](../../src/http.rs#L202) |
| `send_dialect_with_frames_and_wall_transport` | `dialect.family` | [190](../../src/http.rs#L190) | receiver-type-required |
| `send_dialect_with_frames_and_wall_transport` | `Some` | [191](../../src/http.rs#L191) | external-constructor-callback-or-unresolved |
| `send_async` | `capture                 .lock()                 .map_err(&#124;_&#124; HttpRuntimeError::Request("response capture lock poisoned".into()))?                 .clear` | [214](../../src/http.rs#L214) | receiver-type-required |
| `send_async` | `capture                 .lock()                 .map_err` | [214](../../src/http.rs#L214) | receiver-type-required |
| `send_async` | `capture                 .lock` | [214](../../src/http.rs#L214) | receiver-type-required |
| `send_async` | `HttpRuntimeError::Request` | [216](../../src/http.rs#L216), [226](../../src/http.rs#L226), [308](../../src/http.rs#L308), [475](../../src/http.rs#L475), [488](../../src/http.rs#L488) | external-constructor-callback-or-unresolved |
| `send_async` | `"response capture lock poisoned".into` | [216](../../src/http.rs#L216), [308](../../src/http.rs#L308), [475](../../src/http.rs#L475), [488](../../src/http.rs#L488) | receiver-type-required |
| `send_async` | `cancelled.load` | [219](../../src/http.rs#L219), [263](../../src/http.rs#L263), [420](../../src/http.rs#L420) | receiver-type-required |
| `send_async` | `Ok` | [220](../../src/http.rs#L220), [228](../../src/http.rs#L228), [253](../../src/http.rs#L253), [256](../../src/http.rs#L256), [276](../../src/http.rs#L276), [302](../../src/http.rs#L302), [320](../../src/http.rs#L320), [365](../../src/http.rs#L365), [421](../../src/http.rs#L421), [438](../../src/http.rs#L438), [448](../../src/http.rs#L448), [455](../../src/http.rs#L455), [462](../../src/http.rs#L462), [466](../../src/http.rs#L466), [479](../../src/http.rs#L479), [497](../../src/http.rs#L497), [517](../../src/http.rs#L517), [530](../../src/http.rs#L530), [537](../../src/http.rs#L537), [538](../../src/http.rs#L538) | external-constructor-callback-or-unresolved |
| `send_async` | `ProviderCompletion::Failure` | [220](../../src/http.rs#L220), [253](../../src/http.rs#L253), [256](../../src/http.rs#L256), [276](../../src/http.rs#L276), [302](../../src/http.rs#L302), [320](../../src/http.rs#L320), [378](../../src/http.rs#L378), [421](../../src/http.rs#L421), [438](../../src/http.rs#L438), [448](../../src/http.rs#L448), [455](../../src/http.rs#L455), [462](../../src/http.rs#L462), [466](../../src/http.rs#L466), [479](../../src/http.rs#L479), [497](../../src/http.rs#L497), [517](../../src/http.rs#L517), [538](../../src/http.rs#L538) | external-constructor-callback-or-unresolved |
| `send_async` | `wall.map` | [222](../../src/http.rs#L222) | receiver-type-required |
| `send_async` | `tokio::time::Instant::now` | [222](../../src/http.rs#L222), [425](../../src/http.rs#L425) | external-constructor-callback-or-unresolved |
| `send_async` | `prepared             .method             .parse()             .map_err` | [223](../../src/http.rs#L223) | receiver-type-required |
| `send_async` | `prepared             .method             .parse` | [223](../../src/http.rs#L223) | receiver-type-required |
| `send_async` | `transport_endpoint.map_or_else` | [227](../../src/http.rs#L227) | receiver-type-required |
| `send_async` | `prepared.url.clone` | [228](../../src/http.rs#L228) | receiver-type-required |
| `send_async` | `transport_request_url` | [229](../../src/http.rs#L229) | [provider::http::transport_request_url](../../src/http.rs#L582) |
| `send_async` | `self.client.request` | [231](../../src/http.rs#L231) | receiver-type-required |
| `send_async` | `request.header` | [233](../../src/http.rs#L233), [236](../../src/http.rs#L236), [239](../../src/http.rs#L239) | receiver-type-required |
| `send_async` | `credential.is_empty` | [238](../../src/http.rs#L238), [310](../../src/http.rs#L310), [355](../../src/http.rs#L355) | receiver-type-required |
| `send_async` | `prepared.body.is_empty` | [244](../../src/http.rs#L244) | receiver-type-required |
| `send_async` | `request.body` | [245](../../src/http.rs#L245) | receiver-type-required |
| `send_async` | `prepared.body.clone` | [245](../../src/http.rs#L245) | receiver-type-required |
| `send_async` | `wall             .map(&#124;duration&#124; duration.min(RESPONSE_IDLE))             .unwrap_or` | [247](../../src/http.rs#L247) | receiver-type-required |
| `send_async` | `wall             .map` | [247](../../src/http.rs#L247) | receiver-type-required |
| `send_async` | `duration.min` | [248](../../src/http.rs#L248), [291](../../src/http.rs#L291) | receiver-type-required |
| `send_async` | `wait_with_cancellation` | [250](../../src/http.rs#L250), [293](../../src/http.rs#L293), [444](../../src/http.rs#L444) | [provider::http::wait_with_cancellation](../../src/http.rs#L615) |
| `send_async` | `request.send` | [250](../../src/http.rs#L250) | receiver-type-required |
| `send_async` | `"provider response header timed out".to_owned` | [258](../../src/http.rs#L258) | receiver-type-required |
| `send_async` | `error.is_builder` | [265](../../src/http.rs#L265) | receiver-type-required |
| `send_async` | `"provider request could not be constructed".to_owned` | [267](../../src/http.rs#L267) | receiver-type-required |
| `send_async` | `error.status().map` | [271](../../src/http.rs#L271) | receiver-type-required |
| `send_async` | `error.status` | [271](../../src/http.rs#L271) | receiver-type-required |
| `send_async` | `status.as_u16` | [271](../../src/http.rs#L271), [321](../../src/http.rs#L321), [323](../../src/http.rs#L323), [330](../../src/http.rs#L330), [336](../../src/http.rs#L336), [339](../../src/http.rs#L339), [367](../../src/http.rs#L367), [389](../../src/http.rs#L389) | receiver-type-required |
| `send_async` | `transport_detail` | [272](../../src/http.rs#L272), [450](../../src/http.rs#L450) | [provider::http::transport_detail](../../src/http.rs#L545) |
| `send_async` | `response.status` | [279](../../src/http.rs#L279) | receiver-type-required |
| `send_async` | `status.is_success` | [280](../../src/http.rs#L280) | receiver-type-required |
| `send_async` | `response                 .headers()                 .get(reqwest::header::RETRY_AFTER)                 .and_then(&#124;value&#124; value.to_str().ok())                 .and_then` | [281](../../src/http.rs#L281) | receiver-type-required |
| `send_async` | `response                 .headers()                 .get(reqwest::header::RETRY_AFTER)                 .and_then` | [281](../../src/http.rs#L281) | receiver-type-required |
| `send_async` | `response                 .headers()                 .get` | [281](../../src/http.rs#L281) | receiver-type-required |
| `send_async` | `response                 .headers` | [281](../../src/http.rs#L281) | receiver-type-required |
| `send_async` | `value.to_str().ok` | [284](../../src/http.rs#L284), [406](../../src/http.rs#L406) | receiver-type-required |
| `send_async` | `value.to_str` | [284](../../src/http.rs#L284), [406](../../src/http.rs#L406) | receiver-type-required |
| `send_async` | `value.parse::<u64>().ok` | [285](../../src/http.rs#L285) | receiver-type-required |
| `send_async` | `value.parse::<u64>` | [285](../../src/http.rs#L285) | receiver-type-required |
| `send_async` | `Vec::new` | [287](../../src/http.rs#L287), [414](../../src/http.rs#L414), [417](../../src/http.rs#L417) | external-constructor-callback-or-unresolved |
| `send_async` | `response.bytes_stream` | [288](../../src/http.rs#L288), [418](../../src/http.rs#L418) | receiver-type-required |
| `send_async` | `failure_body.len` | [289](../../src/http.rs#L289), [295](../../src/http.rs#L295) | receiver-type-required |
| `send_async` | `wall                     .map(&#124;duration&#124; duration.min(RESPONSE_IDLE))                     .unwrap_or` | [290](../../src/http.rs#L290) | receiver-type-required |
| `send_async` | `wall                     .map` | [290](../../src/http.rs#L290) | receiver-type-required |
| `send_async` | `body.next` | [293](../../src/http.rs#L293), [444](../../src/http.rs#L444) | receiver-type-required |
| `send_async` | `failure_body.extend_from_slice` | [296](../../src/http.rs#L296) | receiver-type-required |
| `send_async` | `chunk.len().min` | [296](../../src/http.rs#L296) | receiver-type-required |
| `send_async` | `chunk.len` | [296](../../src/http.rs#L296), [465](../../src/http.rs#L465) | receiver-type-required |
| `send_async` | `capture.lock().map_err` | [307](../../src/http.rs#L307) | receiver-type-required |
| `send_async` | `capture.lock` | [307](../../src/http.rs#L307) | receiver-type-required |
| `send_async` | `failure_body                         .windows(credential.len())                         .any` | [311](../../src/http.rs#L311) | receiver-type-required |
| `send_async` | `failure_body                         .windows` | [311](../../src/http.rs#L311) | receiver-type-required |
| `send_async` | `credential.len` | [312](../../src/http.rs#L312) | receiver-type-required |
| `send_async` | `credential.as_bytes` | [313](../../src/http.rs#L313), [416](../../src/http.rs#L416) | receiver-type-required |
| `send_async` | `captured.extend_from_slice` | [315](../../src/http.rs#L315) | receiver-type-required |
| `send_async` | `String::from_utf8_lossy(&failure_body).into_owned` | [318](../../src/http.rs#L318) | receiver-type-required |
| `send_async` | `String::from_utf8_lossy` | [318](../../src/http.rs#L318) | external-constructor-callback-or-unresolved |
| `send_async` | `bounded_detail` | [319](../../src/http.rs#L319), [498](../../src/http.rs#L498), [518](../../src/http.rs#L518), [539](../../src/http.rs#L539) | [provider::http::bounded_detail](../../src/http.rs#L568) |
| `send_async` | `classify_status` | [321](../../src/http.rs#L321) | [provider::http::classify_status](../../src/http.rs#L36) |
| `send_async` | `(!detail.is_empty()).then_some` | [324](../../src/http.rs#L324), [331](../../src/http.rs#L331), [340](../../src/http.rs#L340) | receiver-type-required |
| `send_async` | `detail.is_empty` | [324](../../src/http.rs#L324), [331](../../src/http.rs#L331), [340](../../src/http.rs#L340), [390](../../src/http.rs#L390) | receiver-type-required |
| `send_async` | `wholesale_limited` | [336](../../src/http.rs#L336) | [provider::http::wholesale_limited](../../src/http.rs#L32) |
| `send_async` | `status.is_redirection` | [344](../../src/http.rs#L344) | receiver-type-required |
| `send_async` | `body.contains` | [355](../../src/http.rs#L355) | receiver-type-required |
| `send_async` | `body.replace(credential, "[REDACTED]").into_bytes` | [356](../../src/http.rs#L356) | receiver-type-required |
| `send_async` | `body.replace` | [356](../../src/http.rs#L356) | receiver-type-required |
| `send_async` | `redacted.as_slice` | [357](../../src/http.rs#L357) | receiver-type-required |
| `send_async` | `failure_body.as_slice` | [359](../../src/http.rs#L359) | receiver-type-required |
| `send_async` | `dialect.map_or_else` | [361](../../src/http.rs#L361), [409](../../src/http.rs#L409), [532](../../src/http.rs#L532) | receiver-type-required |
| `send_async` | `normalize_response` | [362](../../src/http.rs#L362), [533](../../src/http.rs#L533) | [provider::normalize::normalize_response](../../src/normalize.rs#L184) |
| `send_async` | `normalize_dialect_response` | [363](../../src/http.rs#L363), [534](../../src/http.rs#L534) | [provider::normalize::normalize_dialect_response](../../src/normalize.rs#L218) |
| `send_async` | `Some` | [367](../../src/http.rs#L367), [389](../../src/http.rs#L389), [407](../../src/http.rs#L407) | external-constructor-callback-or-unresolved |
| `send_async` | `ProviderCompletion::Terminal` | [376](../../src/http.rs#L376), [530](../../src/http.rs#L530), [537](../../src/http.rs#L537) | external-constructor-callback-or-unresolved |
| `send_async` | `response             .headers()             .get(reqwest::header::CONTENT_TYPE)             .and_then(&#124;value&#124; value.to_str().ok())             .is_some_and` | [403](../../src/http.rs#L403) | receiver-type-required |
| `send_async` | `response             .headers()             .get(reqwest::header::CONTENT_TYPE)             .and_then` | [403](../../src/http.rs#L403) | receiver-type-required |
| `send_async` | `response             .headers()             .get` | [403](../../src/http.rs#L403) | receiver-type-required |
| `send_async` | `response             .headers` | [403](../../src/http.rs#L403) | receiver-type-required |
| `send_async` | `value.split(';').next` | [407](../../src/http.rs#L407) | receiver-type-required |
| `send_async` | `value.split` | [407](../../src/http.rs#L407) | receiver-type-required |
| `send_async` | `is_sse.then` | [408](../../src/http.rs#L408) | receiver-type-required |
| `send_async` | `ProviderStreamDecoder::new` | [410](../../src/http.rs#L410) | [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L751) |
| `send_async` | `Instant::now` | [415](../../src/http.rs#L415), [506](../../src/http.rs#L506) | external-constructor-callback-or-unresolved |
| `send_async` | `RESPONSE_IDLE.saturating_sub` | [423](../../src/http.rs#L423) | receiver-type-required |
| `send_async` | `since_frame.elapsed` | [423](../../src/http.rs#L423) | receiver-type-required |
| `send_async` | `wall_deadline                 .map` | [424](../../src/http.rs#L424) | receiver-type-required |
| `send_async` | `deadline.saturating_duration_since` | [425](../../src/http.rs#L425) | receiver-type-required |
| `send_async` | `wall_remaining                 .map(&#124;remaining&#124; remaining.min(idle_remaining))                 .unwrap_or` | [426](../../src/http.rs#L426) | receiver-type-required |
| `send_async` | `wall_remaining                 .map` | [426](../../src/http.rs#L426) | receiver-type-required |
| `send_async` | `remaining.min` | [427](../../src/http.rs#L427) | receiver-type-required |
| `send_async` | `stream                     .as_ref()                     .and_then` | [433](../../src/http.rs#L433) | receiver-type-required |
| `send_async` | `stream                     .as_ref` | [433](../../src/http.rs#L433) | receiver-type-required |
| `send_async` | `wait.is_zero` | [437](../../src/http.rs#L437) | receiver-type-required |
| `send_async` | `"provider response exceeded its idle or wall deadline".to_owned` | [440](../../src/http.rs#L440) | receiver-type-required |
| `send_async` | `partial_fragments` | [441](../../src/http.rs#L441), [451](../../src/http.rs#L451), [458](../../src/http.rs#L458) | external-constructor-callback-or-unresolved |
| `send_async` | `"provider response stream timed out".to_owned` | [457](../../src/http.rs#L457) | receiver-type-required |
| `send_async` | `bytes.len().saturating_add` | [465](../../src/http.rs#L465) | receiver-type-required |
| `send_async` | `bytes.len` | [465](../../src/http.rs#L465) | receiver-type-required |
| `send_async` | `"provider response exceeded the byte limit".to_owned` | [467](../../src/http.rs#L467) | receiver-type-required |
| `send_async` | `secret.is_empty` | [470](../../src/http.rs#L470) | receiver-type-required |
| `send_async` | `contains_secret` | [470](../../src/http.rs#L470) | [provider::http::contains_secret](../../src/http.rs#L636) |
| `send_async` | `capture                         .lock()                         .map_err(&#124;_&#124; {                             HttpRuntimeError::Request("response capture lock poisoned".into())                         })?                         .clear` | [472](../../src/http.rs#L472) | receiver-type-required |
| `send_async` | `capture                         .lock()                         .map_err` | [472](../../src/http.rs#L472) | receiver-type-required |
| `send_async` | `capture                         .lock` | [472](../../src/http.rs#L472) | receiver-type-required |
| `send_async` | `"provider response contained credential material".to_owned` | [480](../../src/http.rs#L480) | receiver-type-required |
| `send_async` | `bytes.extend_from_slice` | [483](../../src/http.rs#L483) | receiver-type-required |
| `send_async` | `capture                     .lock()                     .map_err(&#124;_&#124; {                         HttpRuntimeError::Request("response capture lock poisoned".into())                     })?                     .extend_from_slice` | [485](../../src/http.rs#L485) | receiver-type-required |
| `send_async` | `capture                     .lock()                     .map_err` | [485](../../src/http.rs#L485) | receiver-type-required |
| `send_async` | `capture                     .lock` | [485](../../src/http.rs#L485) | receiver-type-required |
| `send_async` | `decoder.completed_events` | [493](../../src/http.rs#L493), [505](../../src/http.rs#L505) | receiver-type-required |
| `send_async` | `decoder.push` | [494](../../src/http.rs#L494) | receiver-type-required |
| `send_async` | `on_frame` | [509](../../src/http.rs#L509), [528](../../src/http.rs#L528) | external-constructor-callback-or-unresolved |
| `send_async` | `decoder.finish` | [514](../../src/http.rs#L514) | receiver-type-required |
| `transport_detail` | `Vec::new` | [549](../../src/http.rs#L549) | external-constructor-callback-or-unresolved |
| `transport_detail` | `error.source` | [550](../../src/http.rs#L550) | receiver-type-required |
| `transport_detail` | `causes.push` | [552](../../src/http.rs#L552) | receiver-type-required |
| `transport_detail` | `cause.to_string` | [552](../../src/http.rs#L552) | receiver-type-required |
| `transport_detail` | `causes.len` | [553](../../src/http.rs#L553) | receiver-type-required |
| `transport_detail` | `cause.source` | [556](../../src/http.rs#L556) | receiver-type-required |
| `transport_detail` | `error.is_timeout` | [558](../../src/http.rs#L558) | receiver-type-required |
| `transport_detail` | `error.is_connect` | [560](../../src/http.rs#L560) | receiver-type-required |
| `transport_detail` | `bounded_detail` | [565](../../src/http.rs#L565) | [provider::http::bounded_detail](../../src/http.rs#L568) |
| `bounded_detail` | `value         .replace(['\r', '\n', '\t'], " ")         .replace` | [569](../../src/http.rs#L569) | receiver-type-required |
| `bounded_detail` | `value         .replace` | [569](../../src/http.rs#L569) | receiver-type-required |
| `bounded_detail` | `secret.is_empty` | [572](../../src/http.rs#L572) | receiver-type-required |
| `bounded_detail` | `sanitized.replace` | [573](../../src/http.rs#L573) | receiver-type-required |
| `bounded_detail` | `sanitized.len().min` | [575](../../src/http.rs#L575) | receiver-type-required |
| `bounded_detail` | `sanitized.len` | [575](../../src/http.rs#L575) | receiver-type-required |
| `bounded_detail` | `sanitized.is_char_boundary` | [576](../../src/http.rs#L576) | receiver-type-required |
| `bounded_detail` | `sanitized[..end].to_owned` | [579](../../src/http.rs#L579) | receiver-type-required |
| `transport_request_url` | `reqwest::Url::parse(logical_url)         .map_err` | [586](../../src/http.rs#L586) | receiver-type-required |
| `transport_request_url` | `reqwest::Url::parse` | [586](../../src/http.rs#L586), [588](../../src/http.rs#L588) | external-constructor-callback-or-unresolved |
| `transport_request_url` | `HttpRuntimeError::Request` | [587](../../src/http.rs#L587), [589](../../src/http.rs#L589), [592](../../src/http.rs#L592), [601](../../src/http.rs#L601) | external-constructor-callback-or-unresolved |
| `transport_request_url` | `reqwest::Url::parse(endpoint).map_err` | [588](../../src/http.rs#L588) | receiver-type-required |
| `transport_request_url` | `transport.scheme` | [591](../../src/http.rs#L591) | receiver-type-required |
| `transport_request_url` | `transport.host_str` | [591](../../src/http.rs#L591) | receiver-type-required |
| `transport_request_url` | `Some` | [591](../../src/http.rs#L591), [606](../../src/http.rs#L606) | external-constructor-callback-or-unresolved |
| `transport_request_url` | `Err` | [592](../../src/http.rs#L592) | external-constructor-callback-or-unresolved |
| `transport_request_url` | `"transport override must be an http://127.0.0.1 endpoint".to_owned` | [593](../../src/http.rs#L593) | receiver-type-required |
| `transport_request_url` | `transport.set_path` | [596](../../src/http.rs#L596) | receiver-type-required |
| `transport_request_url` | `logical.path` | [596](../../src/http.rs#L596) | receiver-type-required |
| `transport_request_url` | `transport.set_query` | [597](../../src/http.rs#L597) | receiver-type-required |
| `transport_request_url` | `logical.query` | [597](../../src/http.rs#L597) | receiver-type-required |
| `transport_request_url` | `transport.set_fragment` | [598](../../src/http.rs#L598) | receiver-type-required |
| `transport_request_url` | `logical         .host_str()         .ok_or_else` | [599](../../src/http.rs#L599) | receiver-type-required |
| `transport_request_url` | `logical         .host_str` | [599](../../src/http.rs#L599) | receiver-type-required |
| `transport_request_url` | `"logical URL lacks host".to_owned` | [601](../../src/http.rs#L601) | receiver-type-required |
| `transport_request_url` | `logical.port` | [602](../../src/http.rs#L602) | receiver-type-required |
| `transport_request_url` | `host.to_owned` | [604](../../src/http.rs#L604) | receiver-type-required |
| `transport_request_url` | `Ok` | [606](../../src/http.rs#L606) | external-constructor-callback-or-unresolved |
| `transport_request_url` | `transport.to_string` | [606](../../src/http.rs#L606) | receiver-type-required |
| `wait_with_cancellation` | `tokio::time::sleep` | [621](../../src/http.rs#L621) | external-constructor-callback-or-unresolved |
| `contains_secret` | `secret.is_empty` | [637](../../src/http.rs#L637) | receiver-type-required |
| `contains_secret` | `Vec::with_capacity` | [640](../../src/http.rs#L640) | external-constructor-callback-or-unresolved |
| `contains_secret` | `tail.len` | [640](../../src/http.rs#L640) | receiver-type-required |
| `contains_secret` | `chunk.len` | [640](../../src/http.rs#L640) | receiver-type-required |
| `contains_secret` | `candidate.extend_from_slice` | [641](../../src/http.rs#L641), [642](../../src/http.rs#L642) | receiver-type-required |
| `contains_secret` | `candidate         .windows(secret.len())         .any` | [643](../../src/http.rs#L643) | receiver-type-required |
| `contains_secret` | `candidate         .windows` | [643](../../src/http.rs#L643) | receiver-type-required |
| `contains_secret` | `secret.len` | [644](../../src/http.rs#L644), [646](../../src/http.rs#L646) | receiver-type-required |
| `contains_secret` | `secret.len().saturating_sub(1).min` | [646](../../src/http.rs#L646) | receiver-type-required |
| `contains_secret` | `secret.len().saturating_sub` | [646](../../src/http.rs#L646) | receiver-type-required |
| `contains_secret` | `candidate.len` | [646](../../src/http.rs#L646), [648](../../src/http.rs#L648) | receiver-type-required |
| `contains_secret` | `tail.clear` | [647](../../src/http.rs#L647) | receiver-type-required |
| `contains_secret` | `tail.extend_from_slice` | [648](../../src/http.rs#L648) | receiver-type-required |
| `default` | `Self::new().expect` | [654](../../src/http.rs#L654) | receiver-type-required |
| `default` | `Self::new` | [654](../../src/http.rs#L654) | external-constructor-callback-or-unresolved |
