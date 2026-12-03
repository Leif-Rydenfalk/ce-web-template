# Ideas for the template

- `ce-web-template new <area>.<function>`: one command that copies this repo and renames everything (today: cp + sed).
- Move the note board to `state.store` so it survives restarts (the one thing a twin needs first).
- WebSocket `/wire` for live twins (twin-web already pipes wire.ws-door).
- Passkey sign-in in the page itself (account.passkey) for pages served without the gate.
- Generate the page's fetch client from the typed contract (`ce-wire-gen --lang ts-web`, `sdk/ts-web`).
- Same page as a Tauri screen for the native ce app.
