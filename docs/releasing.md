# Releasing

These workflows release GRKit:

- `Release PR` keeps one pull request open for each package that has pending change files. knope sets the version and writes the changelog from the change files. The camera side gets its pull request from the `release` branch. The phone app gets its pull request from the `release-app` branch. `Release PR` starts the checks on each release branch, so the pull request shows their results.
- `Release` starts when the camera release pull request is merged. It tags the merge commit, runs the tests, builds the site and the packages from the official firmware, and creates a draft GitHub release. Then it runs `Deploy`. When the app release pull request is merged, `Release` starts `App Build`, which builds the app for iOS and Android.
- `Deploy` commits the site of one release to the `site` branch, which Cloudflare Pages deploys. When the site serves the new version, `Deploy` publishes the release. Start `Deploy` by hand to deploy a release again.
- `Site` deploys the web page when a push to `main` changes `web/`. It uses the runtimes, effects, presets, and docs of the latest published release.
- `Release Notes` copies later edits of a published release into the release index of the site, which the app shows.

The page of a release reads only the data of its own release, in `v/X.Y.Z/` of the site. So a page that a browser opened before a release still writes runtimes that its packager accepts. `Deploy` and `Site` keep the data of some earlier releases (`.github/scripts/keep-release-data.sh`). The root folders hold the data of the deployed release, for the app.

`web/` on `main` can need something that the latest release does not have: a packager change, a runtime build, a firmware version, a module, or the guides of a language. Then `Site` waits for a release. The site then stays as it is, and the release that has it deploys the page.
The page shows the presets and the docs of the latest release, not those of `main`. So a feature on `main` shows in the docs when it is released. To publish a small fix of the docs or the presets before the next release:

1. Make a branch from the release tag, and commit the fix.
2. Start `Site` with `content_ref` set to that branch.
3. Put the fix on `main` too.

The `site` branch holds only deployed sites and shares no history with `main`. Do not push to it by hand. The repository holds no Cloudflare credentials, because Cloudflare reads the branch through its GitHub app.

The version is the `[workspace.package]` version in `Cargo.toml`. A release tag is `v` and the version, for example `v1.2.0`.

The site holds no firmware bytes. `grkit site` leaves out the generated header of each runtime, and the release deletes the firmware after the build.

## Set up

1. In the repository settings, under Actions, General, select "Allow GitHub Actions to create and approve pull requests". `Release PR` needs it.
2. If the repository has no `site` branch, push an orphan `site` branch with one placeholder `index.html`. Cloudflare can connect only to a branch that exists.
3. Connect a Cloudflare Pages project to the repository:
   1. In the Cloudflare dashboard, go to Workers & Pages. Select Create, Pages, and Connect to Git.
   2. Install the Cloudflare GitHub app for this repository only.
   3. Set the production branch to `site` and the framework preset to None. Leave the build command empty. Set the build output directory to `/`.
   4. After Cloudflare creates the project, go to Settings, Builds, Branch control. Set the preview branch to None. Otherwise Cloudflare deploys the source of each other branch as a preview.
4. Add the repository variable `SITE_URL` with the production URL of the site and no trailing slash, for example `https://<project>.pages.dev`. `Deploy` reads it to find the version that the site serves.
5. Add the secret `GRKIT_SIGNING_KEY` with the seed of the official release key. `Release` signs each camera package with it. The service on the camera installs an update over Wi-Fi only with this signature. `grkit key --out FILE` writes a new key and prints its public key. A new key signs official packages only after its public key is in `grkit_core::release::OFFICIAL_KEYS`. Keep the seed secret.
6. Optional: add the repository variable `PLAUSIBLE_HOST` with the origin of a Plausible server, for example `https://plausible.example.com`. `Release` then adds Plausible analytics to the site.
7. Keep a private backup of the firmware, so that a release does not depend on the Ricoh download:
   1. Find the firmware that the `build` job of `.github/workflows/release.yml` gets: the zip of each runtime target (`grkit release-plan`), and each build that `other()` checks for relocation. Each entry gives its zip and the tag of its target.
   2. Download each zip from Ricoh and accept the license. Do not change the zips. Ricoh does not publish some of the files, which are dumps of cameras. Ask a maintainer for them.
   3. Create a private repository: `gh repo create <owner>/<backup-repo> --private`.
   4. Upload each file as a release asset with the tag of its target: `gh release create <tag> <file> --repo <owner>/<backup-repo> --notes "Private backup. Do not redistribute."`
   5. Create a fine-grained token that can read only the Contents of that repository.
   6. In this repository, add the secret `FIRMWARE_BACKUP_TOKEN` with the token, and the variable `FIRMWARE_BACKUP_REPO` with `<owner>/<backup-repo>`.
   7. Start the `Release` workflow with an existing release tag and `firmware_source` set to `backup`. If the `build` job succeeds, the backup works.

The backup must stay private. The Ricoh license permits a copy only to save and back up the software.
With `firmware_source` set to `auto`, the build uses the backup of a zip only if the Ricoh download fails or its SHA-256 differs.

## Record a change

A change needs a change file in `.changeset/` only if a user can notice it:

- A change that a person notices on the camera gets a `default` change file. It goes to `CHANGELOG.md`.
- A change that a person notices in the phone app gets an `app` change file. It goes to `app/CHANGELOG.md`.
- Changes to the site, the docs, CI, or the packaging get no change file.

Add the change file in the commit of the change. Write it with `knope document-change`, or by hand:

```md
---
default: patch
---

Show the Film Look in the information page.
```

A change file names one package. For a change to both, write two change files. `.github/scripts/check-changesets.sh` checks the change files of each pull request and each push to `main`.

Write the text in English, for people who use GRKit. The change type sets the version and the changelog section:

| Type | Section | Version |
| --- | --- | --- |
| `patch` | Fixes | 1.0.0 to 1.0.1 |
| `minor` | Features | 1.0.0 to 1.1.0 |
| `major` | Breaking Changes | 1.0.0 to 2.0.0 |

Use `major` for a change that an earlier package cannot follow, for example a new format of `STATE.TXT`, the module files, or the GRF files.

## Release a version

1. Merge the `Release vX.Y.Z` pull request. `Release` starts on the merge commit. It builds the release, deploys the site, and publishes the release.
2. If the site does not serve the version in time, `Deploy` fails and the release stays a draft. Examine the deployment in the Cloudflare dashboard. If it failed, retry it there, because a second `Deploy` run makes no new commit. Then start `Deploy` with the tag `vX.Y.Z`.
3. The release holds the site, a package for each camera, the firmware dump tool, and the source of `WPASUP`, which its license needs. Install the package of each camera that you have, and test it.
4. If a test fails, start `Deploy` with the tag of the previous release. The site then serves that release again.

To release a commit on `main` without a release pull request, push a tag `vX.Y.Z` that matches the version in `Cargo.toml`.
To build a tag again, for example with `firmware_source` set to `backup`, start `Release` with that tag. A published release is never replaced.
To go back to an earlier version, start `Deploy` with its tag. A release keeps its files without an expiry date.

The release toolchain is LLVM 21 on Ubuntu, not the reference Apple Clang. `Release` deploys its runtimes before a camera test, so test the camera packages right after each release. To test a runtime before the release, build it with LLVM 21 as `release.yml` does.
