<img src="apps/world-machine-desktop/macos/icon.png" width="128" alt="">

# World Machine

Every day the tide brings three things to a small harbour. You put one of them somewhere. Then you see who comes, and what happens.

![The harbour in autumn, and somebody who minds where the lantern is going](docs/screenshots/harbour.jpg)

Hold a thing over a spot, and whoever minds looks up. Let go, and find out why. Put a drum anywhere and it wakes Leo, who comes and sits on it. Leave cake by the tree and Mia throws it. Put balloons beside a goat and the goat goes up. Things have tempers, everyone cares about one or two of them, and nobody does more than one thing a day, so it always comes to an end. How long it goes on is up to where you begin.

![A lantern, a kite, and something to wish on](docs/screenshots/chain.jpg)

There are 36 things, eight people and a gull. Sometimes a run of it brings the right things together, and there is a small scene: 176 of them, each a page of your album. Some belong to stories that go on for weeks, and what comes of those stays. A season is fourteen days. The harbour never starts over by itself.

You can have the same day again and begin somewhere else. And you can send it to a friend: the link shows them what you set off, and then it is their turn, on the same morning with the same three things.

It plays in Chinese, English and Japanese, on Macs with Apple silicon, on Windows, and in a browser, a telephone's too. There is no account and nothing is uploaded ([privacy](docs/PRIVACY.md)).

## Play it

**[Play it in your browser](https://hxddh.github.io/world-machine/)**, or download it from the [Releases page](https://github.com/hxddh/world-machine/releases); the [install guide](docs/INSTALL.md) has the one step the first launch asks for. The builds are not signed or notarized yet.

Any page of the album can be saved as a picture, or as one that moves, to send to someone. You can also save a postcard of the whole harbour from the album, and export or import your harbour file in Settings.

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
