# AGENTS.md — lupin

## What this repo is

Lupin is an MCP server for the Revenue Alignment Engine: an opportunity
ledger and capability registry with lane-scoped access. Opportunities live
in one of two lanes — Qompass (`sfw`) or NTRanch (`nsfw`) — and a caller
scoped to one lane can never see the other lane's entries.

It is a single Rust binary. It speaks MCP over stdio (NDJSON JSON-RPC) to
the client and works on plain files under a data root — no database, no
network listener. It is the ledger side of the estate's revenue pipeline;
the research-feed server phaedrus drafts candidates into it.

## Layout

- `src/` — the server source; the binary is `lupin` (`src/main.rs`).
- `tests/` — test suite.
- `Cargo.toml` — package `lupin-mcp` (the crates.io package carries the
  fleet `-mcp` suffix; the binary keeps the name `lupin`).
- `server.json` — MCP Registry record (`ai.qompass/lupin`).
- `.well-known/agent-card.json` — discovery / capability manifest.
- `flake.nix` / `flake.lock`, `rust-toolchain.toml` — pinned build inputs.
- `CHANGELOG.md`, `COMPLIANCE.md`, `LICENSE` (Apache-2.0).

## Build, test, run

- Cargo is the fast dev loop on the host (per `flake.nix`).
- `nix build` — sandboxed package build (crane; no network at build time).
- `nix flake check` — the package build; its check phase runs the test
  suite where `doCheck` is set.
- `nix develop` — dev shell with the pinned toolchain.
- Run: the `lupin` binary, configured by `--root <path>` or the
  `REVENUE_ROOT` environment variable (default
  `~/workspace/revenue-alignment-20261019`), and `--lane-scope
  operator|sfw` (default `operator`).

## Tools and conventions

- Tools: `capability_list`, `capability_match`, `opportunity_get`,
  `opportunity_list`, `opportunity_submit`, `pipeline_summary`.
- Read-mostly by design: the only write files a candidate into the scan
  inbox (`opportunity_submit`). The validated ledger is never written by
  this server.
- `capability_match` is advisory only — it never auto-aligns an
  opportunity.
- Lane scope is enforced: an `sfw`-scoped caller can never see `nsfw`
  entries.
- MCP framing uses rmcp pinned at `=3.8.0` in `Cargo.toml` — the fleet
  pin; bumps are single fleet events, not per-repo changes.

## Pointers

- Project memory, where present, lives under `.agents/memory/`.
- Skills, where present, live in the repo's skills slots — see
  `CLAUDE.md` for the Claude Code discovery path.
- `README.md` is the user-facing description and client config example.
