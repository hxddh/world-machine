# Install World Machine

## On a Mac

A Mac with Apple silicon and macOS 14 or newer. [`v2.0.0`](https://github.com/hxddh/world-machine/releases/tag/v2.0.0), another game by now, is the last release for Intel Macs.

1. Download the `.dmg` from the [Releases page](https://github.com/hxddh/world-machine/releases) and open it.
2. Drag **World Machine** onto the **Applications** shortcut.
3. Open World Machine from Applications.

World Machine is not yet notarized by Apple, so the first launch adds one step, once: macOS says it could not verify the app. Click **Done**, open **System Settings → Privacy & Security**, scroll to **Security**, click **Open Anyway**, and confirm. Then open it again. Releases whose notes say "notarized by Apple" skip this.

`scripts/install.sh` does all of the above from the Terminal; it is optional.

## On Windows

A 64-bit PC with Windows 10 (1809) or newer.

1. Download `World-Machine-…-Windows-x64-Setup.exe` from the [Releases page](https://github.com/hxddh/world-machine/releases) and open it. The `.zip` holds the same app with nothing to install.
2. It is not signed, so Windows may say it protected your PC. Click **More info**, then **Run anyway**.
3. Open World Machine from the Start menu.

## In a browser

Open <https://hxddh.github.io/world-machine/>, or unpack `World-Machine-…-web.zip` and open `index.html` to play without a connection. The harbour is kept in that browser, and is not the app's. Once opened, the page also works without a connection; on a telephone, *Add to Home Screen* in the browser's menu opens it like an app. On an iPhone the harbour there is a new one, so add it before you get far.

## Updating

Install the new release over the old one. Your harbour is not inside the app, so it stays:

| | |
| --- | --- |
| Mac | `~/Library/Application Support/World Machine` |
| Windows | `%APPDATA%\World Machine` |

**Settings → Save folder** opens it. 4.2 keeps a harbour in another way and does not open one from an earlier version. Its file is put aside in that folder, and the release that made it still opens it. In a browser it is put aside too, but there is no older page to open it with: the harbour there begins again.

## If something goes wrong

**Settings → Report a problem** opens a new issue on GitHub. If the app closed by itself, attach the newest file in `~/Library/Logs/World Machine` (Mac) or `%LOCALAPPDATA%\World Machine\Logs` (Windows); nothing is sent unless you send it.

## Checking a download

Every release has a `.sha256` for each file, and `release-manifest.json` with the exact commit and signing status: `shasum -a 256 -c <file>.sha256`.
