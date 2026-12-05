# Updates

The app reads the camera journal with `GET /v1/update`. It reads the release
index of the site, checks its signed statement, and offers the release only for
a supported camera and firmware. `src/camera_api/release.rs` prepares the
package, and `src/camera_api/update.rs` sends it.

## Rules

- An unavailable index is an error. It is not proof that the camera is up to
  date.
- An update carries no Film Looks. The camera keeps its own.
- A camera module that the release does not sign stops the preparation,
  because the service deletes a package module that an update omits.
- The app does not replay the update request automatically after a failure.
- Before the request, the app saves the camera identity and the target version.
  Reopening the app and reconnecting resumes that intent for the same camera.
  Forgetting the camera keeps the intent.
- Only the journal `none` and the exact target version mean success.
- The release, its package, and the journal belong to one camera. A session
  with another camera starts without them.
- Preparation and upload show an indeterminate state, because NSH supplies a
  whole response. Download progress is not upload progress.

`tests/update_http.rs` tests the recovery with the real app and a controlled
HTTP transport.

## Hardware checks

Real-camera checks must cover SD space, custom effects, confirmation expiry,
power loss, Wi-Fi reassociation, and interrupted uploads.
