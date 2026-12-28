//! The camera's own HTTP API on port 80, which tells the model and the
//! firmware of the camera, and has its list of transfer reservations.

use crate::{
    head_end,
    photos::{folder_name, photo_name},
    transport::DeadlineReader,
    update::Device,
};
use anyhow::Context;
use std::{
    io::{Read, Write},
    net::TcpStream,
    time::Duration,
};

/// Maximum time for the camera properties API.
const TIMEOUT: Duration = crate::transport::IDLE_TIMEOUT;

/// The photos of an answer to a list. The camera gives the next ones after the
/// index of the last.
const PAGE: usize = 100;

/// A request, and the JSON body of its answer.
fn request(method: &str, path: &str, body: &str) -> anyhow::Result<serde_json::Value> {
    let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], 80).into(), TIMEOUT)
        .context("The camera's Wi-Fi API is not ready")?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.write_all(
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .as_bytes(),
    )?;
    let mut reader = DeadlineReader::new(&mut stream);
    let mut answer = Vec::new();
    // The API may keep the connection open after its answer: stop at the end
    // of the JSON body.
    let mut buffer = [0; 4096];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => answer.extend_from_slice(&buffer[..count]),
            Err(error) if answer.is_empty() => return Err(error.into()),
            Err(_) => break,
        }
        anyhow::ensure!(
            answer.len() <= crate::MAX_FILE,
            "The answer of the camera's Wi-Fi API is too large"
        );
        if let Some(at) = head_end(&answer) {
            if serde_json::from_slice::<serde_json::Value>(&answer[at..]).is_ok() {
                break;
            }
        }
    }
    let at = head_end(&answer).context("The camera's Wi-Fi API gave no answer")?;
    serde_json::from_slice(&answer[at..]).context("Read the answer of the camera's Wi-Fi API")
}
/// The API answers a failure with HTTP 200 and its code in the body.
fn succeeded(answer: &serde_json::Value) -> anyhow::Result<()> {
    anyhow::ensure!(
        answer["errCode"] == 200,
        "The camera's Wi-Fi API answers {}",
        answer["errCode"]
    );
    Ok(())
}

/// The photos with a transfer reservation that were not transferred, in the
/// order of the camera: folder and file name.
pub fn reserved() -> anyhow::Result<Vec<(String, String)>> {
    let mut photos = Vec::new();
    let mut after = 0;
    loop {
        let path = format!("/v1/transfers?status=untransferred&after={after}&limit={PAGE}");
        let answer = request("GET", &path, "")?;
        succeeded(&answer)?;
        let Some(last) = add_reserved(&answer, &mut photos)? else {
            return Ok(photos);
        };
        // An index that does not grow would ask for the same photos again.
        anyhow::ensure!(last > after, "The camera's transfer list does not end");
        after = last;
    }
}
/// Adds the photos of an answer. Its last index, or None without a photo.
fn add_reserved(
    answer: &serde_json::Value,
    photos: &mut Vec<(String, String)>,
) -> anyhow::Result<Option<u64>> {
    let rows = answer["transfers"].as_array().context("No transfer list")?;
    let mut last = None;
    for row in rows {
        last = Some(row["index"].as_u64().context("A transfer has no index")?);
        let photo = row["filepath"]
            .as_str()
            .and_then(|path| path.split_once('/'));
        // Other files, such as movies, stay in the list of the camera.
        if let Some((folder, name)) = photo {
            if folder_name(folder) && photo_name(name).is_some() {
                photos.push((folder.into(), name.into()));
            }
        }
    }
    Ok(last)
}
/// Tell the camera that a photo was transferred, which ends its reservation.
pub fn transferred(folder: &str, name: &str) -> anyhow::Result<()> {
    let path = format!("/v1/photos/{folder}/{name}/transfer");
    succeeded(&request("PUT", &path, "status=transferred")?)
}

/// The name of the camera on its wireless LAN, such as `GR_A1B2C3`, or else its
/// model.
pub fn name() -> anyhow::Result<String> {
    let props = request("GET", "/v1/props", "")?;
    ["ssid", "model"]
        .iter()
        .filter_map(|key| props[key].as_str().map(str::trim))
        .find(|name| !name.is_empty())
        .map(str::to_owned)
        .context("The camera's properties have no name")
}

/// The camera, as its own HTTP API on port 80 describes it, and the free
/// space of the card.
pub fn device() -> anyhow::Result<Device> {
    let props = request("GET", "/v1/props", "")?;
    let text = |key: &str| {
        props[key]
            .as_str()
            .map(str::to_owned)
            .with_context(|| format!("The camera's properties have no {key}"))
    };
    Ok(Device {
        model: text("model")?,
        firmware: text("firmwareVersion")?,
        free_bytes: free_bytes(grkit_core::card::LINUX_CARD),
        serial_number: props["serialNo"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
    })
}

/// The free space of the file system at `path`.
#[cfg(target_os = "linux")]
fn free_bytes(path: &str) -> Option<u64> {
    let path = std::ffi::CString::new(path).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `path` is a NUL-terminated string and `stats` has room for the
    // result, which is read only on success.
    let stats = unsafe {
        if libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) != 0 {
            return None;
        }
        stats.assume_init()
    };
    #[allow(
        clippy::useless_conversion,
        reason = "f_frsize is 32 bits on the camera's armv7 Linux and 64 bits on x86_64"
    )]
    let free = u64::from(stats.f_bavail) * u64::from(stats.f_frsize);
    Some(free)
}

#[cfg(not(target_os = "linux"))]
fn free_bytes(_path: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transfer_list_gives_its_photos_and_its_last_index() {
        let answer = serde_json::json!({"errCode": 200, "transfers": [
            {"index": 4, "filepath": "100RICOH/R0000001.JPG", "size": "full"},
            {"index": 5, "filepath": "100RICOH/R0000001.DNG", "size": "full"},
            {"index": 7, "filepath": "100RICOH/R0000002.MOV", "size": "full"},
        ]});
        let mut photos = Vec::new();
        assert_eq!(add_reserved(&answer, &mut photos).unwrap(), Some(7));
        let photo = |name: &str| ("100RICOH".to_owned(), name.to_owned());
        assert_eq!(photos, [photo("R0000001.JPG"), photo("R0000001.DNG")]);
        let empty = serde_json::json!({"errCode": 200, "transfers": []});
        assert_eq!(add_reserved(&empty, &mut photos).unwrap(), None);
        assert!(succeeded(&serde_json::json!({"errCode": 500})).is_err());
    }
}
