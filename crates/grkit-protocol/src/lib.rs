//! The wire contract between `grkit-serve`, the Wi-Fi service on the
//! camera, and the GRKit phone app: the paths of the service (`routes`) and
//! the JSON bodies that both sides read and write. The service serializes
//! these types and the app deserializes them, so a field has one name and
//! one type on both sides.
//!
//! A field that the app can do without has a default, so that a body
//! without it still reads.

pub mod changes;
pub mod looks;
pub mod modules;
pub mod photos;
pub mod problem;
pub mod props;
pub mod recipes;
pub mod routes;
pub mod tolerant;
pub mod update;

/// The header with which each change names the camera start (`bootId`)
/// that the phone read. The service refuses a change with another start
/// (`context_changed`).
pub const BOOT_ID_HEADER: &str = "X-GRKit-Boot-Id";

/// The header with which each request of the phone names the newest service
/// protocol that the app speaks (`GET /v1/ping`). A later service can answer
/// an earlier app in a form that it reads, or say that it needs a newer one.
/// A request without it comes from an app from before it.
pub const APP_PROTOCOL_HEADER: &str = "X-GRKit-App-Protocol";

/// The most connections that the service answers at once. A connection
/// beyond them waits until a request ends.
pub const MAX_CONNECTIONS: usize = 4;
