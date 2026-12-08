# Flare 共享协议

[English](README.md)

[![Crates.io](https://img.shields.io/crates/v/flare-im-core-protocol.svg)](https://crates.io/crates/flare-im-core-protocol)
[![Documentation](https://docs.rs/flare-im-core-protocol/badge.svg)](https://docs.rs/flare-im-core-protocol)

`proto/` 维护 `flare.common.v1` 的共享 Protobuf 定义，覆盖消息、会话、同步、事件和推送信封。协议演进需保持文件名、包名和字段编号与已发布的客户端和服务端兼容。

本地运行 `buf build` 校验编译。CI 通过 `buf breaking` 与上一版协议对比。共享约定见[协议设计](docs/im-contract-design.md)。

## Rust 包

本仓的 `flare-im-core-protocol` 包直接把 `proto/` 编译成 Rust 类型。它只依赖 `prost`，客户端可以编到 `wasm32`。构建时使用内置的 `protoc`，不需要安装系统级的 protobuf 编译器。

```toml
[dependencies]
flare-im-core-protocol = "1.0"
```

| Feature | 增加的内容 |
| --- | --- |
| `access` | `access` 模块：签名的接入、恢复、发版和信任文档，JSON Schema 在 `schemas/` |
| `test-support` | 供 `access` 使用方测试用的签名工具和样例文档 |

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

依赖本包的 crate 可以在构建脚本里 import 这些 proto：本包通过 `DEP_FLARE_IM_CORE_PROTOCOL_PROTO_PATH` 导出目录。

## 相关仓库

- [Core gRPC](https://github.com/flare-im/flare-im-core-protocol-grpc) 发布 `flare-im-core-protocol-grpc`，即基于这些消息的 Core gRPC 服务。
- [插件 DevKit](https://github.com/flare-im/flare-im-plugin-sdk) 维护插件 Manifest 和 Rust 校验器。
- [通知规则](https://github.com/flare-im/flare-im-notify-rules) 维护客户端和推送服务共用的通知决策。

## 许可

使用 [Apache-2.0](LICENSE) 许可证。
