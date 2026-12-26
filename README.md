# World Machine

Every day the tide brings three things to a small harbour. You put one of them somewhere. Then you see who comes, and what happens.

![The harbour in autumn](docs/screenshots/harbour.jpg)

A bench under the lighthouse seats two people who are not speaking. A bench on a roof seats two people who cannot get down. There are 36 things, eight people, a gull, and 120 small scenes; each scene you see becomes a page of your album, and a page you have not seen shows only the shape of what it takes. A season is 28 days and ends with a picture of the harbour as you left it. The next one brings other things.

![A page of the album](docs/screenshots/page.jpg)

It plays in Chinese, English and Japanese, on Macs with Apple silicon and on Windows. There is no account and nothing is uploaded ([privacy](docs/PRIVACY.md)).

## Play it

Download it from the [Releases page](https://github.com/hxddh/world-machine/releases); the [install guide](docs/INSTALL.md) has the one step the first launch asks for. The builds are not signed or notarized yet.

Drag a thing where you want it, or press `1`, `2` or `3`, the arrows and `Enter`. `A` opens the album and `Esc` the settings.

## More

- [Changelog](CHANGELOG.md), [known issues](docs/KNOWN_ISSUES.md)
- [Architecture](ARCHITECTURE.md), [testing](docs/TESTING.md), [signing a release](docs/RELEASE_SIGNING.md), [the rules for changing it](AGENTS.md)

## Build it

```bash
cargo run --release -p world-machine-desktop                          # Mac and Windows
cargo run --release -p world-machine-desktop --features linux-window  # Linux, to work on it
cargo test --workspace
```

`apps/world-machine-desktop/macos/build-app.sh` makes the Mac app and `apps/world-machine-desktop/windows/package.sh` the Windows package.

## Licence

Apache-2.0: see [LICENSE](LICENSE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
