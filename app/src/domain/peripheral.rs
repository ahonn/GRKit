//! The ID that names a camera on this phone: its Bluetooth peripheral ID.

use std::fmt;
use std::ops::Deref;

use serde::{Deserialize, Serialize};

/// A camera's Bluetooth peripheral ID: a CoreBluetooth UUID or an Android
/// MAC address. Both systems give it in upper case; an ID read from anywhere
/// else (a saved record, a development hook) is put in upper case here, so
/// two IDs of one camera are equal and name the same files
/// (`records::PhoneRecords`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct PeripheralId(String);

impl PeripheralId {
    pub fn new(id: impl AsRef<str>) -> Self {
        Self(id.as_ref().to_ascii_uppercase())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for PeripheralId {
    fn from(id: String) -> Self {
        Self::new(id)
    }
}

impl From<&str> for PeripheralId {
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

impl From<PeripheralId> for String {
    fn from(id: PeripheralId) -> Self {
        id.0
    }
}

impl Deref for PeripheralId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for PeripheralId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PeripheralId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_camera_is_one_id_however_it_was_written() {
        let native = PeripheralId::new("AA:BB:CC:DD:EE:0F");
        assert_eq!(PeripheralId::new("aa:bb:cc:dd:ee:0f"), native);
        let saved: PeripheralId = serde_json::from_str(r#""aa:bb:cc:dd:ee:0f""#).unwrap();
        assert_eq!(saved, native);
        assert_eq!(
            serde_json::to_string(&saved).unwrap(),
            r#""AA:BB:CC:DD:EE:0F""#
        );
    }
}
