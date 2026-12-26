# Coding Agent Constitution

You are implementing **World Machine**: one small game, the harbour, on a kernel that does not know it.

## The game

> Every day the tide brings three things. Put one somewhere, and see who comes and what happens.

Every feature serves that sentence or is not built. Prefer another good scene to another system. Nothing on screen needs explaining, and nothing nags.

## Invariants

1. `world-core` must not depend on the harbour's concepts, GPUI, or any specific world, window or model package.
2. LLM output is never authoritative world state.
3. Agents/users/rules propose Actions; they do not directly mutate authoritative world state.
4. Meaningful changes flow through validated Action -> Event -> State transitions.
5. Events preserve causal provenance via `caused_by`.
6. Historical replay must not require re-running an LLM or other decision maker.
7. GPUI state is UI state, not World truth.
8. Code under restricted or non-standard licences (`pi_agent_rust` among it) does not enter the build; `deny.toml` holds this.
9. Prefer vertical slices and deterministic tests over speculative abstraction.
10. Code is kept because the game uses it. What only a possible other world would need is not written yet.

## Guardrail

Before finishing a change, run:

```bash
./scripts/check-boundaries.sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

If a product requirement appears to require a domain-specific kernel concept, place it in `worlds/harbour` instead. After a change to what is on screen, look at it: `scripts/release-shots.sh`.
