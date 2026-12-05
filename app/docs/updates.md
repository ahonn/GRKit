# Updates

The real app reads `GET /v1/update` for the camera journal.
It checks `https://grkit.app/release/index.json`, authenticates the official signed
statement, and offers the release only for a supported camera and firmware.
An unavailable index is an error, not proof that the camera is up to date.

## Preparing a package

The app verifies the signed statement of the release index before it offers
the release. It downloads the runtime files and the module files that keep the
camera's modules, verifies each SHA-256 and size, and assembles the package with
`grkit_core::release::assemble_update`. An update carries no Film Looks: the
camera keeps its own. A camera module that the release does not sign stops
preparation, as the service deletes a package module that an update omits.

An assembled package is kept for a retry of the same update on the same camera
while the camera package that it was made from is unchanged.

Validated files are cached by digest in the app's `release-cache-v1` directory,
limited to 128 MB. Offline retries need all required files cached beforehand.
The per-origin, per-camera cached index is a fallback; its signature is checked
again. Download progress is not upload progress: NSH currently supplies a whole
response, so preparation and upload show an indeterminate state.

## Mutation and recovery

- Update sends one raw ZIP with `PUT /v1/update`. The mutation is not
  automatically replayed after a failure.
- Before PUT, the app rechecks the package and journal. It saves camera
  identity, kind, baseline and target before mutating the camera.
- `waiting` shows camera confirmation steps. `confirmed` asks the user to restart
  the camera. A lost HTTP link during restart remains recoverable; Check Installed
  Version reconnects via the normal camera link.
- Only journal `none` plus an exact installed target version means success.
  Journal disappearance after a confirmation, at another version, reports that
  the update did not install.
- Reopening the app and reconnecting resumes the saved intent for that camera.
  Recovery records are kept on uncertain failures. Forgetting the camera in
  Settings keeps its intent too (`PhoneRecords::forget`). Unknown pending journals from
  another client require completion or cancellation on the camera first.
- Preparation can be cancelled immediately. Once PUT starts, cancellation waits
  for it to settle, cancels the request, and reads the journal back. The recovery
  record stays until the camera reports no pending update.
- The release, its package and the journal belong to one camera: a session with
  another camera starts without them. While one camera has an update that
  waits, the app shows the error of an earlier update for another camera, and
  opens no confirm for it. A silent connect that reaches another
  camera than the remembered one does not start a session.

## Simulator verification

`tests/update_http.rs` uses the real app and a controlled HTTP transport to test
an update whose answer was lost, confirmed version verification, and
cancellation.
`tests/demo_ux.rs` covers the visual install sequence and error states.

The production release index returned 404 during this implementation's QA.
A complete official-download/upload test therefore still needs a published index
and signed release. Real-camera checks must cover SD space, custom effects,
confirmation expiry, power loss, Wi-Fi reassociation and interrupted uploads.
