# Migration execution log

This records what the restructure actually did, in the order it was done, and
why. The plan is in [target-tree.md](target-tree.md); this is the receipt.

---

## Phase 0 — make the build honest

CI runs `cargo test --all-features`. The crate's unit tests had never
compiled: the test modules referenced APIs that did not exist. The work was
repairing the tests against the real API, not changing the API.

### Production bugs the test build uncovered

| Where | What was wrong | Fix |
|---|---|---|
| `src/tumc_compiler/gc/concurrent.rs` | `let _ = queue;` on a `MutexGuard` — deny-by-default `let_underscore_lock`, and the finalizer callback was never invoked | implemented the documented dispatch: find the registered callback for a dead pointer, remove it from the queue, run it outside the lock |
| `src/tumc_compiler/serialization.rs` | `Deserializer::deserialize_*(self)` consumed the deserializer, so the read cursor was lost and **a stream could only ever be read once** | the scalar methods take `&mut self`; `deserialize`, `deserialize_seq` and `deserialize_map` still consume |
| `src/scaling/capability.rs` | `#[cfg(all(feature = "std", not(feature = "sys-info")))]` on `detect_memory`/`detect_cpu_count` — the gate was inverted, so with `--all-features` the functions **did not exist** and `detect_native()` did not compile | outer gate is `#[cfg(feature = "std")]`; the inner `sys-info` / `num-cpus` branches pick the real detection |
| `src/scaling/federated.rs`, `src/scaling/edge_sync.rs` | the scaling layer imported `crate::tumc_compiler::ir::NodeId` while exporting its own `scaling::NodeId = u64` — two different types with the same name | both use `crate::scaling::consensus::NodeId`; the compiler IR no longer leaks into the scaling layer |
| `src/cognition/cognition_engine.rs` | `CognitiveMode` had no `PartialEq`, so the mode could not be compared | `PartialEq, Eq` derived |
| `src/telemetry.rs` | `TelemetryLogger::new` dropped its receiver, which made the logger unobservable and therefore untestable | added `with_sender(sender)`; `new` is unchanged |
| `src/config.rs`, `src/adversarial_defense.rs`, `src/trusted_execution.rs`, `src/local_inference.rs`, `src/zero_trust.rs` | no `Default` for the configuration structs, so a caller could not build a default configuration | explicit `impl Default` with documented values |
| `src/agi_cloning.rs`, `src/agi_swarm.rs` | status enums had no `PartialEq` | `PartialEq, Eq` derived |

### The crate was renamed

The library was called `tariro_agi_core` while the package is `tariro`. Every
example, integration test and doc in the repository used `use tariro::…`, which
could not resolve — so `examples/tariro_demo.rs` and `tests/tariro_lib.rs`
had never compiled either. The library is now named `tariro`, which matches
the package name, the documentation and the approved plan.

### The path-test guardrail

`tests/public_paths.rs` pins the public module path of every cluster, so a
later move that silently renames one fails there instead of downstream.

---

## The finding that changed the plan

The plan in `target-tree.md` was written from the files on disk. When the
restructure started, rustc's own dependency file — the authoritative list of
the sources a compilation actually read — was compared against the tree:

| | files |
|---|---:|
| `.rs` files under `src/` | 3,068 |
| **actually compiled** | **275** |
| never declared by any `mod`, never type-checked, never tested | 2,793 |

The 274 `*_engine.rs` files at the crate root looked like the biggest
navigation problem. In fact only **22** of them were in the build; the other
252 were never compiled. The same was true of 397 loose files at the crate
root and of whole directory trees such as `admin_omniversal_control/`.

So the first restructure step was not to rearrange those files but to be honest
about them.

---

## Step 1 — the unbuilt code leaves `src/`

The 2,793 files that the compiler never loads were moved (not deleted) to
`unbuilt/`, keeping their tree shape:

    src/*.rs   3,068 files  ->  275 files
    unbuilt/              ->  2,793 files (184,972 lines)

They stay in git. `unbuilt/README.md` explains how to tell what is compiled
and how to wire one back.

`generate_modules.sh` was rewritten: it used to emit `pub mod a::b::c;`
lines, which is not valid Rust. It is now an audit that compares the tree
against rustc's dependency file and reports the files that are not in the
build.

---

## Step 2 — the live tree is regrouped by capability

Every loose `src/<name>.rs` moved into a capability cluster, and every module
file with children became a `mod.rs`:

    src/
      core/         config, serde_utils
      io/           database, telemetry, event_bus, deployment
      security/     quantum_security, trusted_execution, zero_trust, …
      engines/      the 22 compiled capability engines
      cognition/    awareness, world_simulation, perceptual_processing, …
        memory/     working_memory, episodic_memory, semantic_memory, unified_memory
      knowledge/    common_sense_reasoning, formal_verification, advanced_rag_module
      planning/     htn_planning, mcts_planning, executive_function, goal_generation
      agency/       agency, tool_use, safety_constraints, …
      learning/     continuous_learning, causal_learning, …
      agi/          agi_core, agi_swarm, agi_replication, agi_project_manager
      interfaces/   admin, admin_chatbot, admin_omniversal_control

### How the public API survived the move

The move is path-preserving. Rust resolves `mod foo;` to either `foo.rs` or
`foo/mod.rs`, so the cluster directories could be created without changing a
single public path — except where a module moved to a different parent.

For those, the crate-root declaration became a re-export of the new location:

    // before
    pub mod config;

    // after
    pub mod core;              // the cluster
    pub use crate::core::config;   // the old path, still there

All **113** public module paths that existed before the restructure still
resolve. The nested paths (`tariro::core::config`) are new and additive.

Two modules had to be renamed because their new cluster already held a module
of the same name:

| before | after | why |
|---|---|---|
| `src/consciousness.rs` | `src/cognition/awareness.rs` | `src/cognition/consciousness.rs` is a different implementation |
| `src/world_model.rs` | `src/cognition/world_simulation.rs` | `src/cognition/world_model.rs` is a different implementation |

`crate::consciousness` and `crate::world_model` still resolve, through the
same re-export mechanism.

### The duplicates of the original plan

`target-tree.md` §5 listed four duplicate modules to kill. Checked against
the live tree, they are not duplicates:

| pair | reality |
|---|---|
| `src/world_model.rs` vs `src/cognition/world_model.rs` | different implementations: the first has `PhysicsEngine` and `SocialDynamicsEngine`, the second has `CausalGraph`, `ImaginationEngine` and `TheoryOfMind`. They share type *names*, not behaviour. |
| `src/unified_memory.rs` vs `src/unified/unified_memory.rs` | different implementations (`MemoryEpisode`/`InferenceRule` vs `MemoryEntry`/`MemoryValue`) |
| `src/memory/`, `src/working_memory.rs`, `src/episodic_memory.rs`, `src/semantic_memory.rs` | four different memory concepts, now four siblings under `cognition/memory/` |

Merging them would have meant deleting a public API, so they were grouped
instead. The engine-registry duplicate *was* a real duplicate and was
consolidated earlier.

---

## Verification

Every step was checked with `cargo check --lib --tests --all-features`, the
feature set CI uses.

The sandbox has 3 GB of RAM and no swap, and rustc's peak for this crate is
about 2.9 GB. The build therefore runs with `CARGO_INCREMENTAL=0`,
`CARGO_PROFILE_DEV_DEBUG=0` and `-Zthreads=1`, one cargo process at a time.
The crate itself is the memory floor: it is one compilation unit, and splitting
it is Move 2.
