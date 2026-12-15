# Wi-Fi service

The Wi-Fi service lets the GRKit phone app manage the camera over the camera's Wi-Fi. It is `SERVE.BIN`, a program on the card that runs on the camera's Linux. With the service, the app can:

- Read and change the Film Looks, their covers, and their order, and choose the Film Look of the camera.
- Read, add, apply, and change recipes.
- Read and change module settings, the ADJ layout, GRKit Settings, and the shutdown picture.
- Send an official GRKit update, which the person confirms on the camera.

The app finds and joins the camera with Bluetooth and the camera's own Wi-Fi functions. The service does not replace them.

## Lifecycle

The resident loader starts the service when the camera's access point comes up, and stops it when the access point goes down. The service runs a copy of itself from RAM, so no file on the card stays open while it runs. Each start of the service has a new `bootId`. A camera without a connected phone has no added timer wake-ups.

## Requests

The service is an HTTP API next to the camera's own HTTP API, with a WebSocket that reports which resource changed. [`crates/grkit-protocol/`](../crates/grkit-protocol/) is the wire contract with the app: the port, the paths, the headers, the bodies, and the problem codes. [`crates/grkit-serve/src/route.rs`](../crates/grkit-serve/src/route.rs) gives each path and its methods.

An error is `application/problem+json` (RFC 9457), with the same shape for each resource. The app acts only on its `code` field. The `detail` field is only for diagnostics.

## Access

The camera's local network is the trust boundary. There is no account and no Internet login. The service limits access from a web browser:

- The `Host` header must name the local address and port of the service.
- A request with an `Origin` header is rejected, also on the WebSocket.
- Each change carries the `bootId` that the app last read. Another value returns `context_changed`, because the camera started again.

These checks do not authenticate a native client on the same network. Software code needs an official signature. Data that the app sends is decoded and checked before it is written. A name from the app never becomes a card path.

## How changes apply

The service sends each setting change through a mailbox in camera RAM ([`runtime/control_mailbox.h`](../runtime/control_mailbox.h)). The App task of the camera applies it in its next poll, as the matching MENU row does. So a change of a setting, the ADJ layout, a Look's state or order, the chosen Look, or a recipe applies at once.

The camera reads its Look files only when it starts. So a new or changed Look file applies at the next start. A Look that the camera did not load at this start cannot be chosen until then.

A Look file can carry the film of the Look. A GRKit from before that feature refuses such a file. So the app reads the capability in `GET /props`, and sends the file without the film to an older camera (`grkit_core::effects::without_film`).

A GRKit page keeps its rows while it shows, so the camera does not change a value under an open page ([`runtime/control.h`](../runtime/control.h)):

- While the GRKit menu of ADJ shows, a change closes ADJ first. ADJ does not store a highlighted row that is not confirmed. The service then sends the change again, and it applies.
- While another GRKit page shows, a change returns `camera_busy`. A native page that GRKit opened from ADJ also counts.

If the camera does not answer, the service returns 503:

- `runtime_busy` means that the change was not sent. The app can send it again.
- `runtime_late` means that the camera can still make the change. The app reads the resource before it tries again.

A PATCH of `/v1/params/settings` validates all fields before sending them. Each field then uses its own mailbox command. If a later command fails, earlier fields can already have changed. The phone sends one field per PATCH. Clients sending several fields should read the settings again after an error before deciding what to send next.

## Film Looks on the card only

The camera loads each Look in `GRKIT/EFFECTS` at its start, so that folder holds only as many Looks as the camera can list and load. A Look in `GRKIT/STORED` is on the card only. The camera does not read that folder, so the card can keep more Looks than the camera loads.

The app moves a Look between the two places. A move to the card turns the Look off at once. A move back turns the Look on. A new Look goes to the card only when the camera has no room. If the service cannot read `GRKIT/STORED`, the Looks on the camera stay available. [`crates/grkit-protocol/src/looks.rs`](../crates/grkit-protocol/src/looks.rs) gives the fields.

A failed move or a power loss can leave the same file in both folders. The service then shows the Look on the camera, and the next change of the Look removes the copy on the card.

## Software updates

1. The app sends a signed package. The service checks the signature before it decompresses the other files. The signed statement must name this camera and its firmware.
2. The service writes the complete package to a folder that the camera does not run, and reads each file back. It writes the request last.
3. The person confirms the update on the camera, in ADJ or in GRKit Settings of MENU ([`runtime/menu_update.h`](../runtime/menu_update.h)).
4. The next start runs the update from its folder.

While an update waits, the service rejects other changes with `software_pending`. The app can cancel the update until the person confirms it. A repeated cancel gives the same answer, so the app can send a cancel again.

If the answer to the upload does not arrive, the app reads the waiting request. The request is the app's only when its package hash is the hash of the package that the app sent. A request from another phone or from the site is not. The change events report only what a request of the app did. So the app reads the request to see the confirmation and the outcome.

The service keeps a record of each request on the card. With it, the service reports the outcome after a restart or a power loss ([`crates/grkit-serve/src/update/`](../crates/grkit-serve/src/update/)).

Updates use two folders in turn, `SCRIPT/GRKITA` and `SCRIPT/GRKITB`. Only a computer writes `SCRIPT/GRKIT`. The camera never moves or replaces a file of the software that it runs, so a power loss during an update leaves that software complete. A new update gets three starts. If it does not install in one of them, the camera goes back to the software before it, and the service reports `update_failed`. [`crates/grkit-core/src/runtime/update.rs`](../crates/grkit-core/src/runtime/update.rs) gives the files that select the folder.

A package from a computer replaces each update over Wi-Fi: it holds `FRESH.TXT`, and the next start then runs `SCRIPT/GRKIT`.

Releases 1.7.0 to 1.7.4 moved the new files to `SCRIPT/GRKIT` instead. On an exFAT card, the camera then read some of them incorrectly. The first start of a later release repairs these files. The service and the site keep the files in `SCRIPT/GRKITOLD`, because to delete them can damage other files on the card.

An update carries no Looks and does not change a Look file on the card. After the install, the service gives each official Look of an earlier release the colors of the new release (`effects/history.json`). The Look keeps its name, its cover, and its import details. The service does not change a file whose body no release had, or any file while an update waits.

Before the service writes over a Look file, it records the file in `GRKIT/LOOKS.NEW`. The camera frees a file before it writes it again, so a power loss can cut or remove the file. The next session then writes the file again from that record.

## Card access

Linux reaches the card through `ipcufs`, which sends each file operation by path to the RTOS. The RTOS keeps the only file system of the card. The card does not follow all desktop file rules, so the service follows these rules ([`crates/grkit-serve/src/update/mod.rs`](../crates/grkit-serve/src/update/mod.rs)):

- It does not rename a file over another file, and it does not rename or delete a folder.
- Before it deletes a file in a folder, it looks up each name of that folder. On GR IV, a new name in a folder can stay unfound after a delete until the next start.
- Linux keeps the result of a lookup of a name that does not exist. The service reads a folder to find a file that the camera creates.

## Code

- [`crates/grkit-serve/`](../crates/grkit-serve/): the service.
- [`crates/grkit-protocol/`](../crates/grkit-protocol/): the wire contract with the app.
- [`runtime/control*.h`](../runtime/) and [`crates/grkit-core/src/abi/control.rs`](../crates/grkit-core/src/abi/control.rs): the mailbox and its commands.
