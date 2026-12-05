# Changelog

## Unreleased

G-10 changes eight HTTP JSON fields from numbers to decimal strings. Update
clients to read and write these values as strings so full-width values keep
their precision.

- `ConversationSummary`: `max_conversation_seq`, `last_read_seq`,
  `user_settings_version`, `visible_after_conversation_seq`
- `ConversationParticipant`: `visible_from_seq`
- `Message`: `conversation_seq`, `message_seq`, `last_edit_seq`

The protobuf field types and numbers stay the same. Binary gRPC payloads
remain wire-compatible.
