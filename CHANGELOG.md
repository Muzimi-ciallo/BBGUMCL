# BBGUMCL 1.5.0 · Source preview

Based on [SJMCL](https://github.com/UNIkeEN/SJMCL) via [BGUMCL 1.4.11](https://github.com/Muzimi-ciallo/BGUMCL/tree/v1.4.11).

- Use a dedicated, build-time Microsoft public client ID. Refuse login and play when unconfigured.
- Require online Java entitlement and profile checks. Remove offline accounts, third-party authentication, account imports and associated MCP tools.
- Keep credentials in memory, protect device grants and recheck identity before launching.
- Separate settings, deep links, portable game directory, MCP port and update source.
- Retain download recovery, verified file reuse and modpack integrity checks.
