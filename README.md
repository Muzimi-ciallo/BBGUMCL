# BBGUMCL

An independent desktop launcher for Minecraft Java Edition. [简体中文](docs/README.zh-Hans.md)

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

BBGUMCL 1.5.0 is a source preview based on [BGUMCL v1.4.11](https://github.com/Muzimi-ciallo/BGUMCL/tree/v1.4.11) and [SJMCL](https://github.com/UNIkeEN/SJMCL). It has its own application ID, settings, update channel and repository. It does not inherit API authorization from either upstream project.

**Current status.** No Microsoft application ID is bundled. The default build disables sign-in and gameplay. There is no claim of approval. You can manage instances, Java installations, worlds, resource packs and mods, import modpacks, verify files and use the download manager. Provider availability depends on network access and provider credentials.

## Authentication and launch review

1. The [account dialog](src/components/modals/add-player-modal.tsx) checks whether the build includes a dedicated client ID. A configured build requests a Microsoft device code and opens a Microsoft HTTPS page in the system browser. Enter the code only on that page. Never send it to another person. The launcher has no password field.
2. The [Rust OAuth implementation](src-tauri/src/account/helpers/microsoft/oauth.rs) exchanges the Microsoft grant through Xbox Live, XSTS and Minecraft Services. It checks the Java entitlement response from `/entitlements/mcstore` and retrieves the official Minecraft profile. A profile alone cannot authorize play.
3. At [game launch](src-tauri/src/launch/commands.rs) the backend checks the selected identity again, requires a current entitlement and a matching profile UUID, then uses the verified profile and token for the game. This covers single-player, multiplayer and quick launch. Network failures, missing configuration, expired sessions and missing or unrecognized entitlements block play. Subscription accounts without a recognized entitlement may be rejected.
4. There is no local-username login, alternate authentication server, account import, custom authentication injector or offline fallback. The player viewer displays profile cosmetics. It does not issue capes.

## Local data and privacy

The launcher saves profile metadata, textures, instance settings and local logs. Microsoft and Minecraft tokens are kept in memory and excluded from serialized account data. The game receives a launch token. Use trusted Java runtimes, wrappers and mods. Restarting BBGUMCL requires signing in again. Deleting a profile removes the local account record.

The inherited statistics request sends the prefixed version, OS and executable SHA-256 to the [SJMCL statistics service](src-tauri/src/utils/sys_info.rs). Download providers, network region detection, update checks and optional integrations use their own network services. Do not publish logs containing personal information, passwords, codes or tokens.

## Development

Use Node.js LTS, pnpm 10, stable Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install --frozen-lockfile
pnpm run version check
pnpm exec tsc --noEmit
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib
pnpm tauri dev
```

Only use a public client ID registered and authorized for BBGUMCL. Set `BBGUMCL_MICROSOFT_CLIENT_ID` in the build environment or the repository variable of that name for the Windows release workflow. Rebuild after changing it. Never embed a Microsoft client secret. Formal release builds also require the project's own `BBGUMCL_CURSEFORGE_API_KEY`. CI test packages intentionally have no Microsoft client ID. The portable build uses `.bbgumcl/.minecraft` beside the executable and can also list the standard Minecraft directory. Adding an existing game directory shares its files.

## Contact and license

Maintainer [Muzimi-ciallo](https://github.com/Muzimi-ciallo) · [Issues](https://github.com/Muzimi-ciallo/BBGUMCL/issues) · [Security](SECURITY.md) · [Changes](CHANGELOG.md)

Distributed under [GPLv3](LICENSE) with [additional terms](LICENSE.EXTRA). Thanks to the authors and contributors of [SJMCL](https://github.com/UNIkeEN/SJMCL) and BGUMCL.
