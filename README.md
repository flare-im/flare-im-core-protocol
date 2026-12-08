# Flare Protocol

[简体中文](README.zh-CN.md)

[![Crates.io](https://img.shields.io/crates/v/flare-im-core-protocol.svg)](https://crates.io/crates/flare-im-core-protocol)
[![Documentation](https://docs.rs/flare-im-core-protocol/badge.svg)](https://docs.rs/flare-im-core-protocol)

The `proto/` directory is the source of truth for `flare.common.v1` messages, including messages, conversations, sync, events and push envelopes. Keep file names, package names and field numbers compatible with released clients and servers.

Run `buf build` to compile the schemas. CI also runs `buf breaking` against the previous schema. The [protocol design](docs/im-contract-design.md) describes the shared wire contracts.

## Rust crate

The `flare-im-core-protocol` crate in this repository compiles `proto/` directly into Rust types. It depends on `prost` only, so clients can build it for `wasm32`. A vendored `protoc` runs at build time, so no system protobuf compiler is needed.

```toml
[dependencies]
flare-im-core-protocol = "1.0"
```

| Feature | Adds |
| --- | --- |
| `access` | The `access` module: signed access, recovery, release and trust documents, plus their JSON schemas in `schemas/` |
| `test-support` | Signing helpers and sample documents for tests of `access` consumers |

```rust
use flare_im_core_protocol::common::message_content::Content;
use flare_im_core_protocol::{
    Message, MessageContent, MessageContentExt, TextContent, encode_message_content,
    pagination_first,
};

let content = MessageContent {
    content: Some(Content::Text(TextContent {
        text: "hello flare".to_string(),
        ..Default::default()
    })),
};
let content_bytes = content.encode_to_bytes()?;

let message = Message {
    content: Some(content),
    ..Default::default()
};
let encoded = encode_message_content(&message)?;
let page = pagination_first(20);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Build scripts of dependent crates can import these protos: the crate exports the directory as `DEP_FLARE_IM_CORE_PROTOCOL_PROTO_PATH`.

## Related repositories

- [Core gRPC](https://github.com/flare-im/flare-im-core-protocol-grpc) publishes `flare-im-core-protocol-grpc`, the Core gRPC services built on these messages.
- [Flare Plugin DevKit](https://github.com/flare-im/flare-im-plugin-sdk) owns plugin manifests and their Rust validators.
- [Flare Notification Rules](https://github.com/flare-im/flare-im-notify-rules) owns the shared client and push-server decision logic.

## License

Licensed under the [Apache License 2.0](LICENSE).
