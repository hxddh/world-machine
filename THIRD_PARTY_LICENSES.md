# Third-party licences

World Machine's own code is Apache-2.0. `world-core` and `harbour` use nothing but the standard library.

- **Crates.** Every crate in `Cargo.lock`, with its version, licence and source, is listed in [`acknowledgements.tsv`](apps/world-machine-desktop/acknowledgements.tsv), made by `scripts/generate-acknowledgements.py` and shown in the app under **Settings → Licences**. A test fails when the list is stale, and `cargo deny check` ([deny.toml](deny.toml)) refuses a licence that is not permissive (MPL-2.0 excepted), a known vulnerability, or a source that is not crates.io or the window toolkit's. Bundling each crate's full licence text with a packaged build is still to do.
- **GPUI**, the window toolkit, is Apache-2.0, pinned to one commit of the Zed repository.
- **Type.** Alegreya Sans, LXGW WenKai and Klee One, under the SIL Open Font License 1.1, modified and renamed "World Text" ([fonts](apps/world-machine-desktop/fonts), licence beside them).
