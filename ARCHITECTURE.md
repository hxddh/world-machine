# World Machine Architecture

## North star

A `.world` is a persistent software object with state, history, rules, actions, intelligence, time, projections, capabilities, and branches.

Tiny Society is the first reference product. Pocket Universe is the second World, kept in the repository as the architecture constraint and not shipped in the app.

## Thin waist

The semantic kernel is intentionally small:

- Entity
- Relation
- Event
- Action
- Behavior (later milestone)
- Projection (later milestone)

Runtime services:

- Clock / Scheduler
- Snapshot / Replay / Branch
- Capability / Perception

## Dependency direction

```text
world-core --> world-projection --> world-gpui      (renders projections only)
world-core --> world-agent --> world-pi-rpc          (Pi over RPC, out of process)
                                world-pi-transport
world-core --> reusable systems --> world packs
world packs --> world-builtins --> world-machine-desktop
```

`world-gpui` never sees `world-core` directly: it draws projection models
(`world-projection`, `world-pack-protocol`), and `scripts/check-boundaries.sh`
holds that.

Forbidden:

- `world-core -> GPUI`
- `world-core -> pi_agent_rust`
- `world-core -> Tiny Society domain`

## State transition rule

External/domain code must not directly mutate authoritative world state.

```text
ActionRequest
    -> validate
    -> produce EventDraft
    -> materialize Event
    -> apply typed StateChange operations
    -> append immutable Event log
```

Replay applies recorded events and never re-runs the original decision maker.

## Why events carry state changes

A semantic Event records both human-meaningful provenance and the exact generic state changes required for deterministic replay. This keeps reducers independent of domain concepts while preserving causal history.

This is an intentionally minimal v0 design. If multiple real worlds later demonstrate a better reducer model, evolve it then rather than guessing now.

## Licensing boundary

`world-core` and the provider-neutral agent protocol must not depend on agent implementations whose licenses add field-of-use, party, or deployment restrictions. Restricted or non-standard runtimes belong behind optional adapters, preferably out-of-process.

GPUI is a renderer dependency, not a kernel dependency. `pi_agent_rust` is an agent runtime adapter, not a World IR dependency. See `docs/LICENSING.md`.

## Systems and World Packs

Reusable domain semantics live above the kernel:

```text
world-core
   |
   +--> systems/*
           |
           +--> worlds/*
```

A System may define domain Actions, Behaviors, schemas, and helpers while depending only on generic World primitives. A World Pack composes Systems, seeds entities/relations, schedules work, and defines world-specific rules and projections.

The first concrete example is `systems/society-basic` + `worlds/tiny-society`. The kernel must remain unchanged when a World introduces concepts such as residents, jobs, weather, boats, orders, or relationships.


## Provider-neutral agent boundary

Agent intelligence lives outside `world-core` in `world-agent`. The provider-neutral layer owns filtered observations, concrete world-valid action choices, decision provenance, and the `AgentRuntime` interface. It does not know Pi, OpenAI, Anthropic, GPUI, networking, or model SDKs.

```text
World + PerceptionPolicy
        -> AgentObservation
        -> AgentRuntime
        -> AgentDecision
        -> offered ActionRequest
        -> agent_decision_recorded Event
        -> Action -> domain Event -> State
```

The decision event is causal provenance. Replay replays the recorded decision/outcome events and never calls the AgentRuntime again. Runtime adapters such as Pi belong one layer farther out.


## Pi RPC adapter

`world-pi-rpc` is intentionally outside the provider-neutral layer. It launches an externally installed Pi binary in RPC mode with tools, extensions, skills, prompt templates, themes, and session persistence disabled for decision calls. World observations and offered Actions are rendered into an untrusted-data decision prompt; Pi may only return an exact offered Action name.

The adapter defensively rejects tool execution events, extension UI requests, malformed output, failed prompt responses, and unknown Action names. The v0 adapter is one-shot rather than persistent: each decision gets a fresh Pi RPC process. This is deliberately slower but reduces state leakage while the protocol boundary is being validated.

Dynamic World Action registration is not assumed to exist in the plain RPC command surface. Native tool injection belongs to a later Pi extension/SDK integration only if it can preserve the same license and capability boundary.
