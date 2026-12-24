# Third-party licenses

World Machine's `world-core`, `world-agent`, and `world-projection` crates remain free of third-party runtime dependencies beyond the standard library and internal workspace crates.

Current dependencies / integrations:

| Dependency / integration | Upstream license | Boundary |
| --- | --- | --- |
| serde_json | MIT OR Apache-2.0 | `world-pi-rpc` protocol parsing only |
| external pi_agent_rust binary | MIT-derived license with OpenAI/Anthropic rider | optional out-of-process runtime; not linked or redistributed by this crate |
| GPUI | Apache-2.0 | optional `world-gpui` renderer; pinned to Zed revision `4e8057d74db3570b3bd419ff296eb84c35b3a5a3` |
| gpui_platform | Apache-2.0 | macOS application bootstrap only; pinned to the same Zed revision as GPUI |
| Alegreya, Alegreya Sans, LXGW WenKai, Klee One | SIL OFL 1.1 | modified, renamed and bundled as the app's own type in `crates/world-gpui/fonts` (licence beside them); shown in the app under Help → Acknowledgements |

This file records World Machine's dependency boundary. Packaged distributions must include the complete notices required for every dependency or external runtime they actually redistribute.

The complete list of third-party crates the desktop app is built with (every crate in `Cargo.lock`, with its version, declared licence and source) is generated into [`apps/world-machine-desktop/acknowledgements.tsv`](apps/world-machine-desktop/acknowledgements.tsv) by `scripts/generate-acknowledgements.py`, and shown in the app under **Help → Acknowledgements**. The desktop test `tests/acknowledgements.rs` fails when `Cargo.lock` changes without regenerating it. The list names each licence; bundling each crate's full licence text with a packaged build is still to do.
