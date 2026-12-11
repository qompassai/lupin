# Capability doc — lupin

- **Server:** lupin 0.1.1 (`ai.qompass/lupin`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/lupin/bin/lupin` (gunsmith specs generated from source commit `0176c73`)
  - This repo's source
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file and line named where it matters.
- **Probe basis: LIVE.** `server/discover`, `tools/list`, `prompts/list`, `resources/list`, `resources/templates/list`, `resources/read`, and `tools/call` were all exercised against the installed server over stdio.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.
- **Lane law (read first):**
  - Lupin is one server with two caller lanes — Qompass (`sfw`) and NTRanch (`nsfw`) — and a caller scoped to one lane never sees the other (`lane_visible`, `src/ledger.rs`: a scope sees an entry only if the scope is `operator` or the entry's lane is `sfw`).
  - Nothing in this doc merges the lanes: not the §1 draft, not §2, not §5.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — lupin

    - **Server:** lupin 0.1.1 (`ai.qompass/lupin`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/lupin/bin/lupin` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Use lupin for the revenue opportunity pipeline in your own lane only: pipeline_summary first for counts by status and lane, then opportunity_list and opportunity_get — never ask lupin about the other lane; it is not visible to you.\n…\nIds are exact as opportunity_list returns them; never invent or approximate an id."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as lupin enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns four resources and `read_resource` serves each from the caller's lane scope; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | opportunity_list | unset → F | unset → T | unset → F | unset → T | T | F | T | F | Pure read over the ledger files, lane-filtered server-side. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "triage" },
          "argument": { "name": "status", "value": "val" } } }

    ← { "result": { "completion": {
          "values": ["validated"],
          "total": 1, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as lupin's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601 method not found` for both `prompts/list` and `resources/templates/list`, and all four resources are fixed URIs with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "opportunities_by_status": { "type": "object", "additionalProperties": { "type": "integer" } }, "opportunities_by_lane": { "type": "object", "additionalProperties": { "type": "integer" } }, "capabilities": { "type": "integer" }, "parse_errors": { "type": "integer" } }, "required": ["opportunities_by_status", "opportunities_by_lane", "capabilities", "parse_errors"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No `instructions`.**
      - The highest-leverage gap: every client session currently meets lupin as a bare tool list, and the lane law is exactly what the field exists to carry.
      - Fix: set the §1 string in `get_info`. One string, no surface change.
    ```

---

## 1. Instructions

- **Current state: none.**
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `_meta` server info — no `instructions`.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for LupinServer`) sets server info, protocol version, tools/resources capabilities, and the UI extension only; its own comment states the position: "The baseline reported no instructions; none are set."
- **Counts:** 1,510 chars total; first line 231 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Use lupin for the revenue opportunity pipeline in your own lane only: pipeline_summary first for counts by status and lane, then opportunity_list and opportunity_get — never ask lupin about the other lane; it is not visible to you.\nLupin is the opportunity pipeline server: a ledger of opportunities and a capability registry, held in two lanes — Qompass (sfw) and NTRanch (nsfw). Your session is scoped server-side; every list, get, match, summary, resource, and the pipeline board is filtered to your scope. Never try to merge the lanes, infer the other lane's entries, or route around a scope refusal.\nRead with pipeline_summary (counts by status and lane plus parse health), opportunity_list (optional status filter), opportunity_get (one entry by its exact id, with pays and the raw block), capability_list, and capability_match (an advisory keyword match only — it never auto-aligns an opportunity to a capability).\nFile new work only through opportunity_submit: it files a CANDIDATE into the scan inbox for validation and never writes the ledger. Its lane must be 'sfw' or 'nsfw' and inside your scope. If the question is not about opportunities, capabilities, or the pipeline, do not call lupin at all.\nRead every refusal by its message and stop: 'opportunity not found (or outside lane scope)' merges missing and out-of-scope by design — do not probe for which; 'lane outside caller scope; candidate refused' is final. Ids are exact as opportunity_list returns them; never invent or approximate an id."
```

- **Drafting notes:**
  - **DRAFT ONLY** — this string is a recommendation in this doc; no server code is changed by it.
  - The draft never instructs a caller to enumerate, request, or reconstruct the other lane: the first line carries the lane rule, and the second paragraph states the scoping as a server-side fact, not a request the caller can negotiate.
  - The draft names no `opportunities_by_status` tool, because none exists: the live `tools/list` returns six tools, and calling that name returns the `unknown tool` error live. Counts by status come from `pipeline_summary` (its result carries an `opportunities_by_status` field, `summary()` in `src/ledger.rs`).
  - Failure behaviour in the draft is the server's real taxonomy (all verified live or in `call_tool`, `src/server.rs`): domain failures are `isError` text results carrying `{"error": msg}`; the one protocol error is an unknown resource URI (`-32602`).

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is already honest.
  - The only capability-class gap is not in this object at all — it is the missing `instructions` (§1), which the era carries on the discover result, not inside `capabilities`.

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both return `-32601 method not found` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — lupin enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (lupin enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in code: `src/app.rs` serves the pipeline board as the `ui://lupin/pipeline-board` resource (`extension_settings()`, `board_resource()`).
  - `pipeline_summary`'s tool definition carries the `_meta.ui.resourceUri` link (`tool_ui_meta()`), verified live in `tools/list`.
  - The board is rendered per caller scope through the same `lane_visible` filter as the tools — the extension does not widen any caller's lane.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its diagnostics (unknown CLI args, a bad `--lane-scope`) go to stderr before serving starts (`src/main.rs`).
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (lupin enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts — and goes further than an empty list: live `prompts/list` returns `-32601 method not found`, because the handler implements no prompts method at all.
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (lupin enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: `list_resources` returns exactly four resources and `read_resource` serves each (`resource_definitions()` / `read_resource()`, `src/server.rs`):
    - `revenue://ledger` (`text/markdown`) — the raw `OPPORTUNITIES.md` file under the engine root.
    - `revenue://capabilities` (`text/markdown`) — the raw `CAPABILITIES.md` file.
    - `revenue://design` (`text/markdown`) — the raw `DESIGN.md` file.
    - `ui://lupin/pipeline-board` (`text/html;profile=mcp-app`) — the Apps board, rendered at read time from a fresh ledger load, scoped to the caller's lane; its resource `_meta.ui` carries a CSP allowing no external origins and no permissions.
  - A missing backing file reads as empty text, not an error (verified live: with no engine root present, all three `revenue://` reads returned `""`).
  - An unknown URI is the surface's one protocol error: `-32602 unknown resource uri` (verified live).
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is four static entries per build; both flags correctly absent.
  - **Lane note on the raw files:** the three `revenue://` reads return the backing file as-is; the lane filter is applied by the tools and the board, not by these file reads. Callers are only ever handed this server under the scope it was launched with (`--lane-scope`, `src/main.rs`) — a deployment that must not expose a raw file must not rely on the resource surface to redact it. This is a deployment fact to record, not a declaration change: the declaration stays `{}`.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 6 tools served from compiled-in definitions (`tool_definitions()`, `src/server.rs`), verified live in `tools/list`.
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **6 tools**, and **none of them carries an `annotations` object at all**.
  - In source, `tool_definitions()` builds each tool with `Tool::new(name, description, schema)` and sets nothing else (the one exception is `pipeline_summary`'s `_meta.ui` link, which is not an annotation).
  - So for every tool and every hint, the current value is **unset → spec default** — and the defaults invert reality for the reads: an unset read presents as destructive and open-world.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (recommended for the five reads):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile** (recommended for `opportunity_submit`, the one write):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### The full surface

- **Verdict:** every tool needs annotations set; the recommended values below are uniform per class because the surface really is that regular — five pure reads and one additive write.
- **Lane note:** every read below is filtered by `lane_visible` against the caller's configured scope before anything is returned; the annotations describe effects, and lane scoping changes none of them — it narrows what a read can return, never what it can do.

| Tool | readOnly (cur → rec) | destructive (cur → rec) | idempotent (cur → rec) | openWorld (cur → rec) | Justification (from the tool definitions and handlers) |
|---|---|---|---|---|---|
| opportunity_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure read: reloads the ledger files, filters by lane and the optional `status`, returns `{opportunities, parse_errors}`. Changes nothing. |
| opportunity_get | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure read: one entry by exact id (lane-checked), including `pays` and the `raw` block; a miss or an out-of-scope id is the same `isError` text. Changes nothing. |
| opportunity_submit | unset → F → **F** | unset → T → **F** | unset → F → **F** | unset → T → **F** | The one write — and it is additive only: it appends one CANDIDATE block to `scans/SCAN-INBOX.md` under the engine root and never writes the ledger. Not idempotent: a retry appends a second candidate. Destructive F: nothing is overwritten or deleted. |
| capability_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure read: the capability registry (the alignment vocabulary), lane-filtered. Changes nothing. |
| capability_match | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure computation: advisory keyword scoring of free text against the registry (deterministic; score by distinct matched tokens, ties by capability id, top 5), lane-filtered, flagged `"advisory": true`. It never auto-aligns and changes nothing. |
| pipeline_summary | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Pure read: counts by status and lane plus parse health over the caller's scope (`summary()`, `src/ledger.rs`). Its `_meta.ui` board link is a rendering hint, not an effect. Changes nothing. |

- **openWorld F is correct for all 6:** lupin interacts only with the markdown files under its own configured engine root, never with an external or open set of entities.
- **The missing seventh name:** no `opportunities_by_status` tool exists in the live list or in source — it is a field of `pipeline_summary`'s result. Any client config or card that names it as a tool is stale; a call to it returns `{"error": "unknown tool"}` (verified live).

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601 method not found` for both `prompts/list` and `resources/templates/list` — the handler implements neither method.
  - All four resources are fixed URIs (`revenue://ledger`, `revenue://capabilities`, `revenue://design`, `ui://lupin/pipeline-board`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-misses worth recording:**
  - `opportunity_get`'s `id` argument is chosen from a server-held set (ids returned by `opportunity_list`), and `opportunity_list`'s `status` filter is chosen from the statuses present in the caller's lane — both *look* like completions candidates.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If lupin ever grows prompts (e.g. a "triage" prompt taking a status argument), that argument becomes the first real candidate, completing from the statuses visible in the caller's lane scope — and only that scope.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — lupin serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "triage" },
      "argument": { "name": "status", "value": "val" } } }

← { "result": { "completion": {
      "values": ["validated"],
      "total": 1, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - Every one of the 6 tools returns its payload as a single text content block holding a JSON string — verified live for `pipeline_summary`, `capability_list`, `opportunity_list`, `capability_match`, and the error paths.
  - **None returns `structuredContent`, and none declares an `outputSchema`** in `tools/list`.
  - In source, `text_result()` (`src/server.rs`) is the only success constructor: `ContentBlock::text(value.to_string())`, for every tool, with no structured variant.
- **Recommendation:** return `structuredContent` alongside the text and declare `outputSchema` — the payloads are already stable JSON values built field-by-field in the handlers; what is missing is the emission and the declaration, not the discipline.
- **Lane note:** structured output changes no visibility. Every candidate below is computed after the same `lane_visible` filter the text path applies, in the caller's scope only — a schema must never become a route to a merged, all-lanes payload, and `opportunities_by_lane` counts in a scoped caller's `pipeline_summary` already count only that caller's visible entries.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — pipeline_summary** (the value-demonstration view; also the board's backing tool)
  - Shape observed live, and built by `summary()` in `src/ledger.rs`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "opportunities_by_status": { "type": "object", "additionalProperties": { "type": "integer" } }, "opportunities_by_lane": { "type": "object", "additionalProperties": { "type": "integer" } }, "capabilities": { "type": "integer" }, "parse_errors": { "type": "integer" } }, "required": ["opportunities_by_status", "opportunities_by_lane", "capabilities", "parse_errors"] }
```

- **Candidate 2 — opportunity_list** (the enumeration every caller starts from)
  - Shape per the handler's per-entry object in `call_tool` (`src/server.rs`); envelope observed live.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "opportunities": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" }, "title": { "type": "string" }, "lane": { "type": "string" }, "status": { "type": "string" }, "capability": { "type": "string" }, "deadline": { "type": "string" }, "next_action": { "type": "string" } } } }, "parse_errors": { "type": "integer" } }, "required": ["opportunities", "parse_errors"] }
```

- **Candidate 3 — opportunity_get** (the single-entry read, `raw` block included)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "title": { "type": "string" }, "lane": { "type": "string" }, "status": { "type": "string" }, "capability": { "type": "string" }, "pays": { "type": "string" }, "deadline": { "type": "string" }, "next_action": { "type": "string" }, "raw": { "type": "string" } }, "required": ["id", "title", "lane", "status"] }
```

- **Candidate 4 — capability_list / capability_match** (the registry and its advisory matcher)
  - **What you enter** (for `capability_match`; `capability_list` is the same item shape under a `capabilities` envelope):

```json
"outputSchema": { "type": "object", "properties": { "matches": { "type": "array", "items": { "type": "object", "properties": { "capability": { "type": "string" }, "score": { "type": "integer" } } } }, "advisory": { "type": "boolean" } }, "required": ["matches", "advisory"] }
```

- **Candidate 5 — opportunity_submit** (the receipt is the caller's only handle on the filed candidate)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "filed": { "type": "string" }, "note": { "type": "string" } }, "required": ["filed", "note"] }
```

- **What stays text:**
  - **Error results, deliberately.** A refusal is a sentence with a meaning (`opportunity not found (or outside lane scope)`, `lane outside caller scope; candidate refused`, `lane must be 'sfw' or 'nsfw'`, `unknown tool`). Forcing it into a schema would spend the schema budget where no client needs machine shape; the `isError` flag already carries the machine-readable part.
  - **The `revenue://` resources, by design.** They are the ledger files themselves, served as `text/markdown`; their consumers are readers, not validators.
  - **The board resource, by design.** `ui://lupin/pipeline-board` is an MCP App (`text/html;profile=mcp-app`); `pipeline_summary`'s text result remains the complete non-App path to the same data.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No `instructions`.**
  - The highest-leverage gap: every client session currently meets lupin as a bare tool list, and lupin's non-obvious rules are exactly what the field exists to carry — lane scoping that must never be merged or probed around, submit-files-a-candidate (never a ledger write), match-is-advisory, and the merged missing/out-of-scope refusal.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **2. No annotations on any of the 6 tools — so the spec defaults misdescribe all of them.**
  - With every hint unset, the five reads present to a defaults-applying client as non-read-only, destructive, and open-world — the opposite of what they do — and the one write presents as destructive when it is append-only.
  - Fix: set the two profiles in §3 in `tool_definitions()` (a read profile for five tools, the write profile for `opportunity_submit`).
- **3. `structuredContent` returned by 0 of 6 tools and `outputSchema` declared on 0 of 6, while every success payload is already a stable JSON value.**
  - Clients must string-parse the text block to consume counts, entries, or matches as data — including the board's own backing tool, `pipeline_summary`.
  - Fix: emit `structuredContent` beside the text in `text_result()`'s success path and declare the §5 schemas, `pipeline_summary` and `opportunity_list` first.
- **4. `prompts/list` and `resources/templates/list` answer `-32601 method not found` instead of an empty list.**
  - A client that probes those methods as part of normal discovery gets a protocol error where the era's shape is an empty result; the absence of prompts and templates is true, but it is stated in the rudest available form.
  - Fix: implement the two list methods returning empty lists (no capability declaration changes — §2 stands).
- **5. The input schemas carry no vocabularies the server already enforces.**
  - `opportunity_submit`'s `lane` is a plain string in the schema; the `'sfw' | 'nsfw'` rule exists only in the handler, discovered by failing. `opportunity_list`'s `status` likewise names no status set.
  - Fix: declare `"enum": ["sfw", "nsfw"]` on the submit `lane` property; leave `status` free-form (statuses are ledger-authored and lowercased at parse time, `src/ledger.rs` — an enum there would be a second source of truth).
- **Everything else probed needs no work:**
  - The capability declarations, including the UI extension
  - The four-resource surface and its one protocol error for unknown URIs
  - The absence of completions and prompts as capabilities
  - The lane filter itself — verified in source (`lane_visible`) and consistent across tools, summary, match, and the board render
