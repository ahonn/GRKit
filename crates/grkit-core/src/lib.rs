//! Portable effect formats and SD package rules. All platform I/O lives outside this crate.

// clippy.toml lists the file, process, network, and environment APIs.
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
// The header fields of `abi` (packed_fields!) expand one level per field.
#![recursion_limit = "256"]

pub mod abi;
pub mod artwork;
pub mod aspect;
pub mod bounded;
pub mod camera;
pub mod capabilities;
pub mod card;
pub mod color;
pub mod cover;
mod cover_font;
pub mod cube;
pub mod effects;
pub mod film;
pub mod firmware;
pub mod fit;
pub mod goodbye;
pub mod gr2_looks;
pub mod gr4_looks;
pub mod grm;
pub mod guide;
pub mod hue;
pub mod imports;
pub mod jpeg;
pub mod keep_color;
pub mod language;
pub mod lut_image;
pub mod menu_text;
pub mod modules;
pub mod native;
pub mod native_look;
pub mod native_tone;
pub mod packaging;
pub mod photo;
pub mod photo_xmp;
pub mod png;
pub mod recipes;
pub mod release;
pub mod release_index;
pub mod runtime;
pub mod selective;
pub mod share;
pub mod shoulder;
pub mod site;
pub mod soft_highlights;
#[doc(hidden)]
pub mod testing;
mod tiff;
pub mod xmp;

pub type Files = std::collections::BTreeMap<String, Vec<u8>>;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
