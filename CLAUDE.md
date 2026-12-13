# CLAUDE.md — lupin

Read `AGENTS.md` first: it is the primary instruction file for this repo.
Do not assume another instruction file was auto-loaded. If anything here
conflicts with `AGENTS.md`, surface the conflict instead of silently
weakening the repo's rules.

## Claude Code notes

- Skills discovery: `.claude/skills/` is the Claude Code skills slot for
  this repo, where skills are present.
- Project memory, where present, lives under `.agents/memory/`.
- This is a Rust MCP server (rmcp `=3.8.0`, the fleet pin in
  `Cargo.toml`): keep changes inside the read-mostly, lane-scoped design
  described in `AGENTS.md` — the ledger is never written by this server,
  and `capability_match` never auto-aligns.
- Verification: use the routes named in `AGENTS.md` — the Cargo test
  suite on the host, or `nix flake check` for the sandboxed build.
