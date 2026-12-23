# Ferrum

A high-performance Minecraft server built in Rust.

Ferrum is a continuation and rebrand of [PumpkinMC](https://github.com/Pumpkin-MC/Pumpkin): the same fast, efficient, and customizable server architecture, maintained here under the Ferrum name. Like PumpkinMC, it is built entirely in Rust and runs without a JVM.

## Status

- **Target:** Minecraft Java Edition 26.3 (protocol 777) plus Bedrock Edition (WIP)
- **Base:** PumpkinMC codebase, GPL-3.0, with full attribution (see License & Credits)

## Quick Start

Build from source:

```bash
cargo build --release
./target/release/ferrum
```

Prebuilt Linux x86_64 binaries are attached to each [GitHub Release](https://github.com/galihrhgnwn/ferrum/releases).

Run from a directory that holds (or should hold) `ferrum.toml`; a default config is created on first run. Connect with Minecraft Java Edition 26.3.

## Configuration

TOML file `ferrum.toml` (flat top-level keys):

```toml
server_description = "A Ferrum Server"
max_players = 20
server_port = 25565
bind_address = "0.0.0.0"
online_mode = true
world_name = "world"
view_distance = 10
simulation_distance = 10
```

Note: `online_mode = true` requires clients to authenticate with Mojang. Set `online_mode = false` for local testing.

## Features

- Server status/ping, encryption (AES-128-CFB8), packet compression
- Login: online mode with Mojang authentication, or offline mode
- World loading, generation, saving, chunk streaming, lighting
- Players: skins, teleport, movement, inventory, hunger, experience, advancements
- Entities: mobs, animals, villagers, minecarts, bossbars
- Commands, permissions, translations, chat
- Plugin API (`ferrum-plugin-api`) and Wasm plugin runtime
- Query protocol, MSMP, BungeeCord/Velocity proxy support

## Project Structure

```
ferrum/
├── crates/
│   ├── ferrum/            # Native binary entry point
│   ├── ferrum-core/       # Server core: networking, ticking, world
│   ├── ferrum-protocol/   # Minecraft Java/Bedrock protocol implementation
│   ├── ferrum-world/      # World, chunks, generation
│   ├── ferrum-data/       # Static Minecraft data (blocks, items)
│   ├── ferrum-config/     # TOML configuration
│   ├── ferrum-auth/       # Authentication / HTTP client utilities
│   ├── ferrum-nbt/        # NBT serialization
│   ├── ferrum-codecs/     # Data codecs
│   ├── ferrum-command/    # Command framework
│   ├── ferrum-plugin-api/ # Plugin API
│   ├── ferrum-scheduler/  # Tick scheduler
│   ├── ferrum-util/       # Shared utilities
│   └── ...                # additional support crates
├── tools/                 # Codegen, fuzzer, headless bot
├── assets/                # Game assets and test datapacks
└── Cargo.toml             # Workspace manifest
```

## Architecture

The workspace is split into crates that mirror the server's layers. The
binary crate wires them together; each core crate depends only on the layers
below it.

```mermaid
flowchart LR
    FR[ferrum: binary entry point]
    CO[ferrum-core: server core, ticking, world loop]
    PR[ferrum-protocol: Java/Bedrock protocol]
    WO[ferrum-world: world, chunks, generation]
    DA[ferrum-data: static game data]
    CF[ferrum-config: TOML configuration]
    AU[ferrum-auth: authentication / HTTP client]
    NB[ferrum-nbt: NBT serialization]
    CM[ferrum-command: command framework]
    PI[ferrum-plugin-api: plugin API]
    SC[ferrum-scheduler: tick scheduler]
    UT[ferrum-util: shared utilities]

    FR --> CO
    FR --> CF
    CO --> PR
    CO --> WO
    CO --> AU
    CO --> CM
    CO --> SC
    WO --> NB
    WO --> DA
    CM --> PI
    PR --> NB
    CO --> UT
```

## License & Credits

Ferrum is licensed under the [GNU General Public License v3.0](LICENSE). It is a rebrand of [PumpkinMC](https://github.com/Pumpkin-MC/Pumpkin), which is also GPL-3.0. Full credit to the PumpkinMC team for the original implementation. Third-party assets and data licenses are documented in [assets/NOTICE.md](assets/NOTICE.md).
