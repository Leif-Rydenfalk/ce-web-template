# ce-web-template (cell `web.template`)

The standard web stack for ce-net, ready to copy: a **typed cell backend** + a **web page in the ce-design style** + **sign-in by ce-net identity**.
Every twin-* project starts here: `cp -r ~/dev/ce-web-template ~/dev/<new>` then rename `web.template` / `web-template` / `WebTemplate`
(or `cell-forge new-cell <area>.<function>` and copy `crates/web-template/src/web.rs` + `web/` over).

```
browser --https--> sign-in gate (apps.ce-net.com, gate-person)  -- signed X-Ce-Person --> 127.0.0.1:8830  web.rs
                                                                                              |  cell.run(person, RunReq)
                                                                       ce door <--typed op `Run`--> same Cell (any ce caller, ce-gate capability)
```

- **Backend**: `crates/web-template-api` is the typed contract (`web.template` v1: `HealthOp`, `Run`); `crates/web-template/src/lib.rs` is the one function (per-caller state, rate limit). Same `Cell` serves the door (other cells, `ce cell call web.template Run`) and the web side.
- **Page**: `crates/web-template/web/index.html` + `tokens.css` + `components.css` copied from the `ce-design` skill (amber on black, glass cards, Michroma/JetBrains Mono, dark default, light by switch). Re-copy the two css files from `~/.claude/skills/ce-design/` when the design moves.
- **Auth**: the gate verifies the ce-net account and adds a *signed* `X-Ce-Person`; `web.rs` accepts only `gate_person::person(head)` (signature checked), never a bare header, and binds loopback only. For local development: `WEB_TEMPLATE_DEV_PERSON=you`. Other programs authenticate with a ce-net capability token on the cell op (`ce-os` QUICKSTART: `repo:ce-mount/docs/QUICKSTART.md`).
- **State**: the example keeps a note board per person in memory; durable state goes to `state.store` (key starts with the owner), see `lib.rs`.

## Run it (tested on foreman-ops-1)

```sh
export CARGO_TARGET_DIR=$HOME/.cache/cargo-lane/twin-worlds-shared CARGO_BUILD_JOBS=4   # shared target, no OOM
nice -n 15 cargo build --release
WEB_TEMPLATE_DEV_PERSON=leif host-room demo web-template -- $CARGO_TARGET_DIR/release/web-template serve
curl -s localhost:8830/api/me                       # {"person":"leif"}
curl -s -XPOST localhost:8830/api/run -d '{"input":"add buy filament"}'
open http://127.0.0.1:8830/                         # the page
```

Without the gate (no signed header, no DEV_PERSON) every `/api/*` answers 401: a stranger is refused.

---

# web.template

Template: typed cell backend plus a ce-design web page signed in by ce-net identity (copy me for a twin project). One function, one cell, one repo (ce-fleet standards/a-cell-is-one-function.md).

- API: `web-template-api` (`web.template` v1): `HealthOp` (needs `web.template:health`), `Run` (needs `web.template:run`), and the shared `CellSpawn/CellInstances/CellStop/CellDeploy/CellBench` (900-904, needs `web.template:spawn|instances|stop|deploy|bench`).
- Depends on: none.
- Start: the door reads [cell.toml](cell.toml); `web-template serve` registers with this machine's door. Nobody starts it by hand: a caller's `by_name` finds it over net.find or starts it.
- Clients: Rust `ce_wire::Client::<web_template_api::WebTemplate>::by_name(token)`; TypeScript `sdk/ts/WebTemplate.ts`; browser `sdk/ts-web/WebTemplate.ts`; Swift `sdk/swift/WebTemplate.swift` (CI regenerates all with ce-wire-gen and fails on drift). Keep a connection up with `Link` (the same states in every language: idle, finding, live, stale, reconnecting, refused, failed).
- Changing the api: an op's request or answer may not change shape at the same version. `ce-wire-gen freeze crates/web-template-api/src/lib.rs` keeps v1 in `src/versions/`, then change the v2 block and run `ce-wire-gen adapt ... --from src/versions/v1.rs`: old callers keep working through the adapters, and new callers reach old servers with `Client::by_name_older` (rust-stack docs/SCHEMA-ADAPTERS.md). `ce-wire-gen check` (in CI) fails an api change without the freeze.
- Serves many callers: every call is scoped to the caller's key (`Caller.name`), state and limits are per caller, settings per deployment (`WEB_TEMPLATE_CALLS_PER_MIN`, `WEB_TEMPLATE_MAX_OWNERS`); `tests/many.rs` checks it (ce-fleet standards/cells-serve-many.md).
- Test: `cargo test`.

Made by cell.forge `new-cell web.template`.

## Licence

Free and open for everyone, with no restrictions beyond keeping the notices. Dual-licensed under either of
[Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option (`MIT OR Apache-2.0`).
Contributions are dual-licensed the same way, see [CONTRIBUTING.md](CONTRIBUTING.md).
