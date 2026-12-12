# Changelog

All notable changes to Ferrum are documented here.

## [0.2.2+26.3-26.70] - 2026-12-12

### Rebrand: PumpkinMC → Ferrum

- Rebranded the full project identity: workspace crates, binary name, CI workflows, Docker images/tags, server egg, plugin WIT/API surface, and documentation now use "Ferrum".
- Repository is a fresh, non-fork project; original PumpkinMC authorship credited and GPL-3.0 license retained.
- Vanilla game data identifiers (e.g. `minecraft:pumpkin`) are intentionally unchanged.
- Restored the vanilla pumpkin block identity that the blanket rename had corrupted (module path, registry id, carve sound).

### Features & fixes

- feat(world): lighting engine flood, shape occlusion, and sky cut height (#3238)
- fix(block): respect fire_spread_radius_around_player before burning neighbors (#4886)
- chore(plugins): delete Wasm v0.1 plugin API (#4877)
- chore(deps): bump signpath/github-action-submit-signing-request (#3443)

### CI & tooling

- Workflows moved from `master` to `main`.
- SignPath Windows signing is gated on the `SIGNPATH_API_TOKEN` secret and skipped when unset.
- WIT mirror sync is gated on the bot app secrets; mirror repo `galihrhgnwn/ferrum-plugin-wit` created.
- Docker image build downloads the Ferrum release binary (fixed mismatched build arg and entrypoint).
- Applied rustfmt and fixed gametest structure NBT paths to the vanilla pumpkin datapack namespace.
