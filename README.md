# sofa

Working name. A harness for the whole iteration lifecycle of a software project in Python, Rust
or TypeScript. It is meant to initialise new projects to a standard, adopt existing ones onto
it, and upgrade them between harness versions.

The standard shifts verification left and scales it to what each component is for. A throwaway
script needs almost nothing. A core state-management component needs properties, a checked
specification and, where it matters, proof.

**Status: early.** What exists is the core data model and the first gates, applied to this
repository itself. `init`, `adopt` and `upgrade` are not built. Rust is bound for levels A0 and
A1 only; a capability with no binding is reported as an error, which blocks.

## Direction

The goal is a distributed factory and harness that works with models of all kinds: tasks with
completion criteria bound to checks, workers that run inside a boundary they cannot cross,
visible budgets with hard limits, and gates on the result. The gates come first, because
everything a factory merges passes through them and they do not depend on which model did the
work. A built-in jail for agents is planned for later.

## How it works

A project declares its components in `sofa.toml`. Each has the assurance level it is held to
now and the level it is aiming for:

```toml
[[component]]
name = "ledger"
path = "crates/ledger"
stack = "rust"
topology = "library"
level = { current = "A2", target = "A3" }
```

Each level requires everything the level below it does.

| Level | Meant for | Adds |
|---|---|---|
| A0 | Disposable: a one-off script, a spike | format, secret-scan |
| A1 | Supported: glue, wrappers, read-only tooling | lint, typecheck, test |
| A2 | Product: ordinary services and libraries | arch, coverage, contract, docs, supply |
| A3 | Critical: state management, money, auth, concurrency | pbt, mutation, model, conformance |
| A4 | Proven: a small kernel where a defect is unacceptable | proof |

A capability names what a check establishes, not the tool that runs it. A language binding maps
each capability to commands and pins the version of every external tool those commands use.

`sofa verify` runs the checks each component's current level requires. A gate passes only when
all of these hold:

- its commands exit 0;
- the check left the working tree unchanged;
- its tools are installed at the pinned versions;
- a test run reports at least one test as executed.

Anything else is `fail` or `error`, and both block. A missing tool, a missing test report and a
capability with no binding are errors, never passes.

`sofa ratchet` compares two manifests and reports every lowered level and every removed
component, so a project cannot quietly promise less than it did.

## Commands

```sh
sofa check                 # validate sofa.toml
sofa levels                # what each level requires
sofa plan                  # per component: checks required now, checks owed to reach the target
sofa tools                 # pinned external tools against what is installed
sofa verify                # run the required checks; exit 0 only if every gate passes
sofa ratchet --base FILE   # compare with an earlier manifest; exit 1 if anything was lowered
```

Every command takes `--json`. Exit codes: `0` passed, `1` violations found, `2` could not run.
`verify` needs a git repository; it hashes the tree through a private index and does not touch
yours.

## Layout

| Path | What it holds |
|---|---|
| `crates/sofa-core` | The data model and the decisions: levels, capabilities, manifest, ratchet, bindings, gate verdicts. No I/O |
| `crates/sofa-core/bindings/` | Built-in language bindings: the commands and pinned tool versions behind each capability |
| `crates/sofa-cli` | The `sofa` command |
| `sofa.toml` | The harness applied to itself |
| `guides/rust/` | The Rust guide the harness adopts: three upstream collections merged, plus local additions |

## Building and checking

The Rust toolchain is pinned in `rust-toolchain.toml`, and the external tools in the bindings;
`sofa tools` shows what is expected and what is installed. The code follows
`guides/rust/RUST_GUIDELINES.md`.

```sh
cargo run -- tools                      # are the pinned tools installed at the pinned versions?
cargo run -- verify                     # format, secret scan, lint, type check and tests
(cd crates/sofa-core && cargo kani)     # proofs of the level, ratchet and gate-verdict invariants
cargo mutants                           # are the tests strong enough to notice a change?
```

`verify` needs [cargo-nextest](https://nexte.st/) and [gitleaks](https://github.com/gitleaks/gitleaks).
The proofs need [Kani](https://model-checking.github.io/kani/), and mutation testing needs
[cargo-mutants](https://mutants.rs/).

The dependencies are pure Rust, so a fully static Linux binary needs only the musl target:

```sh
rustup target add x86_64-unknown-linux-musl
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo build --release --target x86_64-unknown-linux-musl
```

## Licence

Apache-2.0. See `LICENSE` and `NOTICE`. The Rust guide restates rules from three upstream
collections; their notices are in `guides/rust/NOTICE.md`.
