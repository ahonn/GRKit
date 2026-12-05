# Camera connection

The app finds the camera over BLE and reads the encrypted Wi-Fi credentials.
It wakes the camera, starts its access point, and joins the Wi-Fi. Then it
waits until the GRKit service answers. Updates use the
[camera update protocol](updates.md).

`run_connect` (`src/domain/connect_flow.rs`) is the shared flow.
`src/domain/connect_policy.rs` holds its budgets and retry rules. iOS and
Android supply the Bluetooth and Wi-Fi steps through a `Radio`
(`src/platform/link_support.rs`). The store reaches a camera through
`CameraLink` (`src/link/mod.rs`).

## Decisions

- A connect attempt counts only foreground time. The system Wi-Fi dialog does
  not count, because it suspends the app.
- A user cancel after BLE connects closes the camera access point
  (`NETWORK_TYPE` 0x00). A timeout leaves the access point on.
- Cancelling a system Wi-Fi request does not cancel the iOS association.
  NetworkExtension has no cancellation API.
- A pairing that the camera has removed is not retried. The app asks the user
  to pair on the camera.
- An HTTP answer, not Bluetooth, decides whether the camera is still connected.
  `src/domain/link_health.rs` holds the rules.
- A lost camera never opens a system Wi-Fi dialog. The app reconnects by itself
  only when the phone is already on the camera network.
- Android does not bind the whole process to the camera network. The app
  downloads releases and the Look catalog from the internet while it is
  connected. Each camera request uses the camera network itself.
- An answer of the camera applies only in the camera session that asked for it
  (`src/store/session.rs`).
- One notice tells each loss of the link. If the loss cut off a change, the
  notice says that the change was not saved.

## Hardware checks

Simulator and headless tests do not validate radio timing or system-dialog
timing. Before release, check these cases on GR III or GR IIIx and on GR IV
hardware:

- First pairing
- Declined ASK consent, and declined local network access
- Saved authorization
- Access point start with BLE loss
- Rapid cancel and retry
- Background and foreground during a join
- Camera power off and on
- A home network on 192.168.0.0/24
- A missing SD card, and an SD card that is mounting
