# Changelog

## Unreleased

The Rust crate `flare-im-core-protocol` now lives in this repository and compiles
`proto/` directly. It replaces `flare-im-core-protocol-grpc-types`; the signed
access documents formerly in `flare-im-core-protocol-grpc-access` are its
`access` feature. Change `flare_im_core_protocol_grpc_types::` to
`flare_im_core_protocol::` and `flare_im_core_protocol_grpc_access::` to
`flare_im_core_protocol::access::`.

G-10 changes eight HTTP JSON fields from numbers to decimal strings. Update
clients to read and write these values as strings so full-width values keep
their precision.

- `ConversationSummary`: `max_conversation_seq`, `last_read_seq`,
  `user_settings_version`, `visible_after_conversation_seq`
- `ConversationParticipant`: `visible_from_seq`
- `Message`: `conversation_seq`, `message_seq`, `last_edit_seq`

The protobuf field types and numbers stay the same. Binary gRPC payloads
remain wire-compatible.

`DeviceStateReport` gains `heartbeat_interval_sec` (field 5): the heartbeat
interval the client uses on this connection right now. 0 means not declared,
and the server keeps its default idle deadline.

`ConversationParticipant` gains `archived` (field 9): the member archived the
conversation, mirrored from their own `ConversationUserSettings.is_archived`
like `mention_only`, so push can settle the app icon badge per conversation.
Rows other members read always carry `false`.

`ClientPolicy` gains `background.allowResidentLink` (manifest path, default
`true`): whether a mobile client may keep a resident link in the background.
A missing or non-boolean value takes the default. `POLICY_FLAGS` lists the
boolean paths beside `POLICY_BOUNDS`.
