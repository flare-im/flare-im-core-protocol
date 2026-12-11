//! Wire documents shared by publishers, deployment tools and client providers.
//!
//! Contains DSSE, certificate verification and the DNS pointer codec.

pub mod doh;
pub mod manifest;
pub mod network;
pub mod parsed_url;
pub mod time;
pub mod trust;
pub mod types;
pub mod update;

pub use manifest::{AccessManifest, ClientPolicy, ReleaseManifest};
pub use parsed_url::{ParsedUrl, UrlError};
pub use trust::{TrustError, TrustStore};
pub use types::{ApId, ApStatus, Protocol, ServiceClass, ServiceKind};

/// The largest serial a publisher signs into an access, release, recovery or key state document.
/// Serials count up from 1; a 13-digit value is a millisecond timestamp or a typo, and a client
/// that accepts one refuses every later document as a rollback. Clients do not enforce it.
pub const MAX_SERIAL: u64 = 999_999_999_999;
