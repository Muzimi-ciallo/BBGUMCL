# Building BBGUMCL

BBGUMCL is based on [SJMCL](https://github.com/UNIkeEN/SJMCL) via [BGUMCL](https://github.com/Muzimi-ciallo/BGUMCL). Install Node.js LTS, pnpm 10, stable Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install --frozen-lockfile
pnpm run version check
pnpm exec tsc --noEmit
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib
pnpm tauri dev
```

## Configuration

- Set `BBGUMCL_MICROSOFT_CLIENT_ID` at build time to a public application ID registered for your application. A separate fork requires its own identity. No Microsoft client secret is needed. Without an ID the launcher keeps sign-in and gameplay disabled.
- A Windows release requires an authorized `BBGUMCL_CURSEFORGE_API_KEY` and the public client ID. Keep local environment files out of Git. Provider keys embedded in desktop applications cannot be treated as confidential from users of the executable.
- Run `pnpm tauri build --no-bundle` and then `python scripts/release/bundle_portable_assets.py --resources-config src-tauri/tauri.conf.json -p src-tauri/target/release -o BBGUMCL_portable.exe BBGUMCL.exe` on Windows. The portable wrapper embeds the resources listed in the Tauri configuration.

[Accounts and privacy](privacy.md) · [License](../LICENSE) · [Additional terms](../LICENSE.EXTRA)
