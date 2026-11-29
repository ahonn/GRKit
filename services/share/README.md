# Share Worker

The public endpoint of share links: `POST https://grkit.app/api/share`. It checks a share payload with the `grkit-core` decoder (the site's wasm build), makes its short link in Sink at `s.grkit.app`, and answers `{code, url}`. Sink runs unmodified from upstream; this Worker alone holds its token.

## Deploy

1. Deploy Sink from upstream as the Worker `sink` on `s.grkit.app`. Set `NUXT_REDIRECT_STATUS_CODE=302`, `NUXT_CASE_SENSITIVE=false`, `NUXT_PUBLIC_HOME_URL=https://grkit.app`, and `NUXT_NOT_FOUND_REDIRECT=https://grkit.app/recipe`. Do not bind `ANALYTICS`. Open its dashboard once.
2. Build the wasm bindings: `pnpm wasm` (needs wasm-bindgen 0.2.128).
3. Set the Sink token: `pnpm exec wrangler secret put SINK_TOKEN`.
4. Deploy: `pnpm run deploy`.

## Operate

- Stop new links: set `SHARE_ENABLED` to `false` and deploy. Existing links keep working.
- Take a link down: in the Sink dashboard, add the tag `blocked` and point the link to `https://grkit.app/recipe`. The Worker then answers 451 for that payload.
- The daily cap is `DAILY_CAP` new links for each UTC day, for all clients.
