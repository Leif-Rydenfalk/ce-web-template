---
name: web-template
description: "Use when calling or building on the web.template cell (ce-net api web.template v1): Template: typed cell backend plus a ce-design web page signed in by ce-net identity (copy me for a twin project). Covers finding and starting it by name, the rights each op needs, every op (Run, CellSpawn, CellInstances, CellStop, CellDeploy, CellBench) with Rust, Python and TypeScript calls, its errors, and depending on it from another cell."
---

# web.template

Template: typed cell backend plus a ce-design web page signed in by ce-net identity (copy me for a twin project). One function, one cell, one repo (ce-fleet standards/a-cell-is-one-function.md).

api `web.template` v1, types crate `web-template-api`, repo https://github.com/Leif-Rydenfalk/web-template. Written by skill.write from the cell's own files; rerun it after a change.

## Use it

### Find it and start it

Callers never use a host or port. `by_name` tries this machine's door (port 7700), then net.find's healthy replicas, then every net.mesh peer's door, then starts the cell here from its cell.toml.

- Running here? `ce-door list | grep '^web.template '`
- Start: nobody starts it by hand. The door reads cell.toml when a caller asks for it (cell.toml runs `target/release/web-template` with args ["serve"]).
- Move or place it: `ce-door place web.template <ip>`, `ce-door move web.template <ip>`, `ce-door stop web.template`.

### Rights

Every op needs one right, checked at the door by ce-cap (default deny).

| op | right |
|---|---|
| HealthOp | `web.template:health` |
| Run | `web.template:run` |
| CellSpawn | `web.template:spawn` |
| CellInstances | `web.template:instances` |
| CellStop | `web.template:stop` |
| CellDeploy | `web.template:deploy` |
| CellBench | `web.template:bench` |

- On a node the cell's node roots (every net.mesh peer), sign for yourself: Rust `ce_gate::self_proof::<WebTemplate>(60)?`, Python `self_proof()`, TypeScript `selfProof()`. It covers `web.template:*` for 60 s.
- Any other caller needs a grant minted on the cell's node: `ce-iam grant --to <caller node hex> --action 'web.template:*' --nonce <unique n>`, then `ce_gate::proof::<WebTemplate>(&id, &chain)`. Get the caller's hex with `ce-iam whoami` on the caller.

### Connect

```rust
use ce_wire::Client;
use web_template_api::*;

let token = ce_gate::self_proof::<WebTemplate>(60)?;
let mut c = Client::<WebTemplate>::by_name(token).await?;
c.deadline = std::time::Duration::from_secs(30); // default 1 s
```

### Ops

#### HealthOp `(()) -> Health`, needs `web.template:health`

```rust
let r = c.call::<HealthOp>(&()).await?;
```

#### Run `(RunReq) -> Result<RunResp, RunError>`, needs `web.template:run`

- `input: String`

```rust
let r = c.call::<Run>(&RunReq { input: "print farm".to_string() }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

#### CellSpawn `(SpawnReq) -> Result<SpawnResp, CellOpsError>`, needs `web.template:spawn`

- `node: String`
- `n: u32`

```rust
let r = c.call::<CellSpawn>(&SpawnReq { node: "debian".to_string(), n: 50 }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

#### CellInstances `(InstancesReq) -> Result<InstancesResp, CellOpsError>`, needs `web.template:instances`

- `node: String`

```rust
let r = c.call::<CellInstances>(&InstancesReq { node: "debian".to_string() }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

#### CellStop `(StopIdReq) -> Result<StopIdResp, CellOpsError>`, needs `web.template:stop`

- `id: String`

```rust
let r = c.call::<CellStop>(&StopIdReq { id: "k1".to_string() }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

#### CellDeploy `(DeployReq) -> Result<DeployResp, CellOpsError>`, needs `web.template:deploy`

- `node: String`
- `version: String`

```rust
let r = c.call::<CellDeploy>(&DeployReq { node: "debian".to_string(), version: "example".to_string() }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

#### CellBench `(BenchReq) -> Result<BenchResp, CellOpsError>`, needs `web.template:bench`

- `op: String`
- `n: u32`

```rust
let r = c.call::<CellBench>(&BenchReq { op: "example".to_string(), n: 50 }).await?;
```

The reply is the op's own `Result`: Rust `r` is `Ok(..)` or `Err(..)` inside the wire `Result`; Python returns `Ok(ok=..)` or `Err(err=..)`; TypeScript `{ok}` or `{err}`.

### Types

- `struct Ref` { label: String, kind: String, to: String }: Where a shown value came from (ce-ref): kind msg, goal, commit, file, url, api or cell.
- `struct RunResp` { output: String, refs: Vec<Ref> }
- `enum RunError` { Invalid(String), Limited(String), Failed(String) }
- `struct SpawnResp` { ids: Vec<String> }
- `struct InstancesResp` { ids: Vec<String> }
- `struct StopIdResp` { stopped: bool }
- `struct DeployResp` { ok: bool, version: String }
- `struct BenchResp` { p50_ms: f64, p95_ms: f64, errors: u32 }
- `enum CellOpsError` { Invalid(String), Failed(String) }

### Errors and fixes

- `RunError::Invalid`
- `RunError::Limited`
- `RunError::Failed`
- `CellOpsError::Invalid`
- `CellOpsError::Failed`
- `WireError::Refused` at connect: the token lacks a right or the node is not rooted. Use self_proof on a mesh node or get a grant (Rights above).
- `WireError::Refused` naming a schema: your `web-template-api` (or sdk file) is older or newer than the running cell. Pull the cell's repo, rebuild against its rev, regenerate the sdk.
- `WireError::Unreachable`: its text names the cell, the dependency that failed and why, e.g. `web.template@1 could not start: ... exit 1`. Check `ce-door list`, then build the cell (`cargo build --release` in its checkout) and read the cause.
- `WireError::Timeout`: the default deadline is 1 s. Raise `c.deadline` for slow ops.

## Build with it

### Depend on it from a Rust cell

cell.toml of your cell: `depends_on = ["web.template@1"]` (the door starts it before yours).

```toml
[dependencies]
web-template-api = { git = "https://github.com/Leif-Rydenfalk/web-template" }
ce-wire = { git = "https://github.com/Leif-Rydenfalk/rust-stack", rev = "5225209" }
ce-gate = { git = "https://github.com/Leif-Rydenfalk/rust-stack", rev = "5225209" }
```

Use the same rust-stack rev as `web-template-api`, or the two ce-wire copies do not share traits and the build fails.

```rust
/// Call web.template from inside your cell's handler.
pub async fn ask() -> Result<Result<RunResp, RunError>, String> {
    use ce_wire::Client;
    use web_template_api::*;
    let token = ce_gate::self_proof::<WebTemplate>(60).map_err(|e| e.to_string())?;
    let c = Client::<WebTemplate>::by_name(token).await.map_err(|e| e.to_string())?;
    c.call::<Run>(&RunReq { input: "print farm".to_string() }).await.map_err(|e| e.to_string())
}
```

Python and TypeScript callers copy the generated file from the cell's `sdk/` or run `ce-wire-gen --lang py|ts <web-template-api src/lib.rs> -o <dir>`.

### Test against a stub

Serve the api in-process with fixed rights and call it through a real connection; no door, no network:

```rust
use ce_wire::{Caller, Client, Server};
use web_template_api::*;

#[tokio::test]
async fn uses_run() {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let s = Server::<WebTemplate>::new(|_| Ok(Caller { name: "t".into(), rights: vec!["web.template:run".into()] }))
        .on::<Run, _, _>(|_req, _| async move { Ok(Ok(RunResp { output: "example".to_string(), refs: vec![] })) });
    tokio::spawn(s.serve(l));
    let c = Client::<WebTemplate>::connect(addr, vec![]).await.unwrap();
    // call your code with `c` here
}
```

A caller without the right gets `WireError::Refused`; test that too.

### Change this cell

1. Edit the `api!` block in `web-template-api`. Adding an op keeps v1; changing an existing op or type means v2.
2. `cargo test` in the checkout; CI regenerates `sdk/py` and `sdk/ts` and fails on drift.
3. `skill-write <checkout> --save` rewrites this skill; `skill-write check <checkout>` fails when it is stale.
4. Contract for health, versions and depends_on: ~/dev/rust-stack/docs/CELL-RECIPE.md.

<!-- skill.write: hand-written notes below this line are kept on rewrite -->
