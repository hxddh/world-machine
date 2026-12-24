# Making World Machine a normal macOS app

A normal macOS app is one you download, open, and use. On macOS that is only possible for apps signed with an Apple **Developer ID** and **notarized** by Apple. Without both, Gatekeeper interrupts the first launch, and no packaging trick removes that. The release pipeline is already built for the signed path; it turns on the moment five repository secrets exist.

## What to do, once

1. Enrol in the [Apple Developer Program](https://developer.apple.com/programs/enroll/) (USD 99 per year). Enrolment for an individual takes a day or two.
2. In Xcode → Settings → Accounts → Manage Certificates, create a **Developer ID Application** certificate. Export it from Keychain Access as a `.p12` with a password.
3. Create an [app-specific password](https://support.apple.com/102654) for the Apple ID.
4. Note the ten-character Team ID from the [membership page](https://developer.apple.com/account#MembershipDetailsCard).
5. Add these repository secrets under Settings → Secrets and variables → Actions:

| Secret | Value |
| --- | --- |
| `APPLE_CERTIFICATE_P12` | `base64 -i DeveloperID.p12 \| pbcopy` |
| `APPLE_CERTIFICATE_PASSWORD` | the `.p12` password |
| `APPLE_ID` | the Apple ID email |
| `APPLE_TEAM_ID` | the Team ID |
| `APPLE_APP_PASSWORD` | the app-specific password |

The next release dispatch signs every executable with the hardened runtime, submits the app and the DMG to Apple's notary service, staples the tickets, and publishes. The manifest reads `"signing": "developer-id", "notarized": true`, the release notes drop the warning, and the `Read Me First.txt` is no longer included. Without the secrets the pipeline builds the ad-hoc pre-alpha package exactly as before, and says so: the run shows an "Ad-hoc signed package" warning, and its summary labels the package "ad-hoc signed, NOT notarized".

6. Then turn on the switch: add the repository **variable** (not a secret) `WORLD_MACHINE_REQUIRE_SIGNED_RELEASES` with the value `true`, under Settings → Secrets and variables → Actions → Variables.

## Stable tags and the switch

| Certificate secret | `WORLD_MACHINE_REQUIRE_SIGNED_RELEASES` | Stable tag `v<version>` | Pre-release `v<version>-pre.N` |
| --- | --- | --- | --- |
| absent | unset | published **ad-hoc**, with a warning | published ad-hoc, with a warning |
| present | either | published only if it validates as Developer ID signed and notarized | signed and notarized |
| absent | `true` | **refused** before anything is built | published ad-hoc, with a warning |

While the certificate secret exists, a stable tag is validated with `validate_release_package.py --require-signed`, which rejects an ad-hoc package. The switch keeps that promise if the secret later goes missing (expired, rotated away, or a fork's run), so a stable release never quietly falls back to ad-hoc. To publish an unsigned build while signing is broken, cut a `-pre.N` tag, or unset the variable deliberately.

## What the pipeline does with them

- `build-app.sh` signs both Pack executables (before they are embedded in their `.worldpack` bundles), and the app with `--options runtime --timestamp` and the Developer ID identity from `WORLD_MACHINE_SIGNING_IDENTITY`.
- `package-release.sh` detects the Developer ID signature, submits the app with `notarytool`, staples it, builds the DMG, signs and notarizes the DMG too, and records the result in `release-manifest.json`.
- `validate_release_package.py` refuses a Developer ID package that is not notarized, so a half-configured pipeline fails instead of publishing a confusing build.
- The secrets never leave the runner: the certificate is imported into a temporary keychain that is discarded with the job.

## Local signing

To sign locally with a certificate in the login keychain:

```bash
WORLD_MACHINE_SIGNING_IDENTITY="Developer ID Application: Your Name (TEAMID)" \
  bash apps/world-machine-desktop/macos/build-app.sh
xcrun notarytool store-credentials world-machine --apple-id … --team-id … --password …
WORLD_MACHINE_NOTARIZE=1 WORLD_MACHINE_NOTARY_PROFILE=world-machine \
  bash apps/world-machine-desktop/macos/package-release.sh
```

## Windows

The Windows package (`apps/world-machine-desktop/windows/package.sh`, run by the `windows-release` job of `release-package.yml` for every stable release, when the dispatch's `windows` box is ticked, or on a tag push when the repository variable `WORLD_MACHINE_WINDOWS_RELEASE` is `true`) is an Inno Setup installer and a zip of the same folder, **unsigned**. Windows SmartScreen shows "Windows protected your PC" on first run until the files are signed and have built up reputation; the package's `READ ME FIRST.txt` says what to click. `release-manifest-windows.json` records `"signing": "unsigned"`.

Nothing requires a certificate. When one exists, signing is one hook: `package.sh` runs `$WORLD_MACHINE_WINDOWS_SIGN <file>` on `World Machine.exe` and on `pocket-universe-pack.exe` (before it is written into its `.worldpack`) before they are zipped and put in the installer, and on the installer after it is made, and the manifest then says `"signed"`. Two ways to fill it:

- **Azure Artifact Signing** (formerly Trusted Signing), about $9.99 a month. Open to individuals only in the US and Canada (organisations with three years of history elsewhere). Install the Artifact Signing dlib on the runner and set, for example, `WORLD_MACHINE_WINDOWS_SIGN="signtool sign /v /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib <path>\Azure.CodeSigning.Dlib.dll /dmdf <path>\metadata.json"`, with the Azure credentials (`AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`) as repository secrets passed to that step only. Microsoft's `azure/trusted-signing-action` does the same; pin it by commit SHA like every other action (`scripts/check-workflows.py` enforces that).
- **A standard (OV) code-signing certificate** from a CA, on a hardware token or a cloud HSM as CAs now require: `WORLD_MACHINE_WINDOWS_SIGN="signtool sign /fd SHA256 /tr <CA timestamp URL> /td SHA256 /sha1 <thumbprint>"`. An EV certificate no longer skips SmartScreen's reputation check, so it buys nothing over OV for this.

Either way, timestamp every signature (so it outlives the certificate). The Pack executable is signed for Defender and SmartScreen, which judge the child process the app launches on its own signature; the catalog still pins each installed bundle by SHA-256, so nothing checks that signature at install. Tiny Society ships no bundle: the app runs it itself.

## Steam (the `steam` feature)

`cargo build -p world-machine-desktop --features steam` links the Steamworks API through the `steamworks` crate (MIT or Apache-2.0); see `apps/world-machine-desktop/src/steam.rs`. The redistributable library it links (`steam_api64.dll` on Windows, `libsteam_api.dylib` on the Mac) comes inside `steamworks-sys` under Valve's Steamworks SDK Access Agreement and has to ship beside the executable. A Steam build reads its app id from `WORLD_MACHINE_STEAM_APP_ID` (Steam sets it when it launches the game). On the Mac, Steam requires a notarized build, and its overlay needs the hardened-runtime entitlements `com.apple.security.cs.disable-library-validation` and `com.apple.security.cs.allow-dyld-environment-variables`, with `libsteam_api.dylib` signed inside the app; both wait on the Apple Developer enrolment above.
