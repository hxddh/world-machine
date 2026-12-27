<img src="apps/world-machine-desktop/macos/icon.png" width="128" alt="">

# World Machine

Every day the tide brings three things to a small harbour. You put one of them somewhere. Then you see who comes, and what happens.

![The harbour in its fourth season](docs/screenshots/harbour.jpg)

A bench under the lighthouse seats two people who are not speaking. A bench on a roof seats two people who cannot get down. There are 36 things, eight people, a gull, and 164 small scenes; each scene you see becomes a page of your album, which has 156.

Some of what happens is not over the next day. Someone writes to the light across the bay, and it answers. The baker keeps cooking for two. People have something on their minds, and will carry it off themselves if you leave it in the wrong place. What comes of it stays: a table outside the bakery, a second gull, a clock that is always at five. Eight of the stories end one way or the other, depending on where you put something, and leave something else behind: your harbour has a cloud tied to a chimney, or a kite on a roof, and never both.

A season is 28 days. After four of them everyone stands together for a picture of the harbour as you left it, and then you play on or start over. When the album is full, there is one more picture to take.

![The picture at the end of a year](docs/screenshots/year.jpg)

It plays in Chinese, English and Japanese, on Macs with Apple silicon, on Windows, and in a browser, a telephone's too. There is no account and nothing is uploaded ([privacy](docs/PRIVACY.md)).

## Play it

**[Play it in your browser](https://hxddh.github.io/world-machine/)**, or download it from the [Releases page](https://github.com/hxddh/world-machine/releases); the [install guide](docs/INSTALL.md) has the one step the first launch asks for. The builds are not signed or notarized yet.

Any page of the album can be saved as a picture, or as one that moves, to send to someone. Or put it in the sea: that makes a link, which shows the scene to whoever opens it, and then the tide brings them the thing it was about.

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

`apps/world-machine-desktop/macos/build-app.sh` makes the Mac app, `apps/world-machine-desktop/windows/package.sh` the Windows package, and `apps/harbour-web/build.sh` the web page.

## Licence

Apache-2.0: see [LICENSE](LICENSE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
