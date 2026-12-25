# Install World Machine 2.0

On a Mac, below; on Windows, [further down](#on-windows).

Requirements: a Mac with Apple Silicon running macOS 14 or newer. [`v2.0.0`](https://github.com/hxddh/world-machine/releases/tag/v2.0.0) is the last release that also runs on an Intel Mac. Nothing else is needed, and nothing is typed.

1. Download the `.dmg` from the [Releases page](https://github.com/hxddh/world-machine/releases) and open it.
2. Drag **World Machine** onto the **Applications** shortcut in the window that appears.
3. Open World Machine from Applications. It opens on its title screen; choose **New World** to begin.

## Until the app is notarized

World Machine is not yet notarized by Apple, so the first launch adds one step, once:

- macOS says it could not verify the app. Click **Done**.
- Open **System Settings → Privacy & Security**, scroll to the **Security** section, click **Open Anyway**, and confirm.
- Open World Machine again. From now on it opens normally.

On macOS 14 you can instead Control-click the app and choose **Open**. The `Read Me First.txt` next to the app in the download repeats these steps. Releases whose notes say "notarized by Apple" skip this section entirely.

## On Windows

Requirements: a 64-bit PC with Windows 10 (1809) or newer. The Windows build has been made and checked by machine only; nobody has yet reported playing it on a real PC.

1. Download `World-Machine-…-Windows-x64-Setup.exe` from the [Releases page](https://github.com/hxddh/world-machine/releases) and open it. The `.zip` holds the same app with nothing to install.
2. It is not signed, so Windows may say it protected your PC. Click **More info**, then **Run anyway**.
3. Open World Machine from the Start menu.

Your Worlds are in `%APPDATA%\World Machine\Worlds`, and their files stay when you update or uninstall. To update, run the new installer; read [Updating](#updating) first.

## The free demo

**World Machine Demo** is about half an hour of Tiny Society, published beside each release as `World-Machine-Demo-….dmg` and installed the same way: the first session (six days), the next morning straight after it, and a card with a wishlist link when that day ends. It keeps your harbour. It lives in the same place as the full app's Worlds, so World Machine of the same version opens that harbour and carries on from there. The two apps can be installed side by side.

## Updating

Download the new release and drag it onto Applications again, replacing the old copy. A World opens only in the version that made it, so a new version starts new Worlds: finish what you want to finish before you update. The files of your older Worlds are kept and never touched (they live in `~/Library/Application Support/World Machine`, not inside the app), and the release that made one still opens it; every release stays on the Releases page. See [saves](SAVES.md). **Help → Check for Updates…** opens the Releases page.

## If something goes wrong

In the app, choose **Help → Copy Diagnostics**, then **Help → Report a Problem…** and paste the diagnostics into the issue. The text contains the build label, your macOS version, the paths the app uses, and the last lines of its log; nothing else. **Help → Show Log in Finder** opens the log, and **World Machine → About World Machine…** shows the build label.

If the app does not start at all, open an issue with the [bug report template](https://github.com/hxddh/world-machine/issues/new/choose) and include your macOS version and the release you downloaded. Support is through GitHub Issues: there is no support e-mail address yet.

If World Machine closes unexpectedly, it keeps a crash report on your Mac and offers it once on the next launch. **Send Report…** copies the report and opens a new issue for you to paste it into; nothing is sent unless you post it.

## For the technically inclined

- Every release also publishes a `.zip`, a `.sha256` for each download, and `release-manifest.json` with the exact commit, architectures, and signing status. `shasum -a 256 -c <file>.sha256` verifies a download.
- `scripts/install.sh` installs or updates from the Terminal in one line and clears the first-launch block itself; it is optional and does nothing the steps above do not.
