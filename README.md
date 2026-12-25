# World Machine

Persistent worlds that remember and evolve. A World grows a day at a time: each day you sit down with it, a morning brings a letter, a choice, something looked after and a find, and you let the days pass, up to three, when you are ready.

> **World Machine 2.0 for macOS and Windows.** No account, no telemetry; your Worlds are files on your computer and nothing is uploaded. Two optional features can reach a model if you switch them on — see [privacy](docs/PRIVACY.md). Builds are not yet notarized or signed, so the first launch asks once; see [docs/RELEASE_SIGNING.md](docs/RELEASE_SIGNING.md) for what makes that go away, and the [changelog](CHANGELOG.md) for what 2.0 was not tried on.

## Try it in three steps

1. **Download** the `.dmg` from the [Releases page](https://github.com/hxddh/world-machine/releases), open it, and drag World Machine onto Applications. macOS 14 or newer on Apple Silicon; `v2.0.0` is the last release that also runs on Intel. On Windows, take the installer or the `.zip`. [docs/INSTALL.md](docs/INSTALL.md) shows the one step the first launch asks for.
2. **Choose New World** on the title screen. Your harbour's first session is six days, then Goodnight.
3. **Come back tomorrow.** Each sitting brings a new morning and up to three days. Nothing moves while you are away, and with **Play freely** on in Settings the next day comes as soon as you want it.

<!-- screenshot: docs/screenshots/home.png (captured on a real Mac; the CI runner cannot rasterize text) -->

## What is inside

- **Tiny Society** (start here): a small harbour town that lives a day at a time. Its people work, fall out, marry, grow old and remember; you answer what they ask, build and paint with your own hands, keep the Book of what they found, and watch the pier and the lamp on the point go up, then three years of works after them. Talking needs no AI: people answer from what they know of the harbour.
- **Pocket Universe**: three smaller places (Ares, a Mars colony; Maple Street in 1987; Icebridge, a penguin town on the ice) built on the same machine. It ships in the build and is not offered under New World.
- Every World is a `.world` document in your library. Open, rename, export, and import them; history is replayed from events, never re-run through an AI.

## Documentation

- [Install guide](docs/INSTALL.md), [known issues](docs/KNOWN_ISSUES.md), [privacy](docs/PRIVACY.md), [changelog](CHANGELOG.md)
- [Roadmap](docs/ROADMAP.md), [product review](docs/PRODUCT_REVIEW.md), and [pre-alpha release process](docs/PRE_ALPHA_RELEASES.md)
- [Architecture](ARCHITECTURE.md), [runtime overview](docs/RUNTIME.md), [World IR](docs/WORLD_IR_v0.1.md), [checking an external Pack](docs/PACK_CHECK.md)

## Build from source

```bash
cargo test --workspace
bash ./scripts/check-boundaries.sh
```

On macOS, run the desktop app or build the distributable bundle with its included World Packs:

```bash
cargo run -p world-machine-desktop
bash apps/world-machine-desktop/macos/build-app.sh
bash apps/world-machine-desktop/macos/package-release.sh
```

Tiny Society is compiled into the app, so a source-tree `cargo run` plays it at once. The app does not scan for Packs: the packaged app discovers only the fixed `World Packs` allowlist beside it (Pocket Universe) and activates it on first launch; any other `.worldpack` requires a review of its executable identity and SHA-256 before it runs.

## Architecture rule

`world-core` owns semantic runtime primitives only. Domain concepts such as Person, Town, Bakery, Product, or Company live in World Packs, never in the kernel. UI state is not World state: renderers consume projections and may hold ephemeral selection and layout state only.

## License

Apache-2.0. See [LICENSE](LICENSE), [docs/LICENSING.md](docs/LICENSING.md), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
