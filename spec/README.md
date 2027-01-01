# Interface spec

`org.v1.json` is the frozen v1 interface of the organization contract: the
contract spec entries (`ScSpecEntry`) read from the built Wasm, as JSON.
Every public function, type, error and event is in it.

- Regenerate with `make generate` (needs the Stellar CLI). The file must not
  change unless the interface changes, and an interface change needs a
  decision entry (C-03).
- The SDK generates its bindings from this file (S-02) and its mock client
  must match it (S-04).
- Event fields carry `version` (the event schema version). Adding a field to
  an event is a new version.

The first copy was written from `target/wasm32v1-none/release/proviso_org.wasm`
with `soroban-spec::read::from_wasm` serialized by `serde_json`, which is
what the CLI's `contract info interface --output json` prints. Confirm with
`make generate` on a machine that has the CLI.
