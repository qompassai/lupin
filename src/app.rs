//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the opportunity pipeline board. The server
//! advertises the Apps extension in its capabilities, declares the
//! board as an ordinary `ui://` resource carrying the Apps MIME
//! type alongside its pre-existing `revenue://` resources, and
//! links it from `pipeline_summary` via the tool's
//! `_meta.ui.resourceUri`. The HTML is a single self-contained
//! file (no external origins — the resource's `_meta.ui.csp`
//! allows none) rendered at read time from a fresh ledger load.
//!
//! BLOCH LAW — lane scoping is the design, not a footnote: lupin
//! runs two lanes (Qompass `sfw` / NTRanch `nsfw`) and the board
//! is rendered from the *caller's* configured lane scope, using
//! exactly the `lane_visible` filter every tool applies. An
//! `sfw`-scoped caller's board contains no `nsfw` opportunity,
//! capability, count, or match — there is no merged all-lanes
//! view. The render bound: a board read reloads the ledger
//! markdown from disk (the same load every tool call performs);
//! it writes nothing and spawns nothing.
//!
//! Graceful degradation is structural, not a fallback path:
//! `pipeline_summary` keeps returning the complete summary as
//! its ordinary text result whether or not the client declared
//! the extension. The App is an enhancement, never the only
//! path to the data.

use rmcp::model::{MetaObject, Resource};
use serde_json::{Map, Value, json};

use crate::ledger::{capability_match, lane_visible, load, summary};
use crate::server::Config;

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const BOARD_URI: &str = "ui://lupin/pipeline-board";

/// The Apps profile MIME type the board is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the board: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": BOARD_URI}));
    meta
}

/// The board as a listable resource.
pub fn board_resource() -> Resource {
    let mut resource = Resource::new(BOARD_URI, "pipeline-board");
    resource.title = Some("Opportunity pipeline board".to_string());
    resource.description = Some(
        "Lupin's opportunity pipeline rendered as an MCP App: opportunities by \
         status and lane with capability-match results, scoped to the caller's \
         lane — a caller scoped to one lane never sees the other. The same \
         pipeline is available as ordinary text from the pipeline_summary tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// The board payload for one caller scope, built from a fresh
/// ledger load. Every collection passes through the same
/// `lane_visible` filter the tools enforce, so the payload can
/// never widen the caller's scope.
fn board_payload(cfg: &Config) -> Value {
    let data = load(&cfg.root);
    let opportunities: Vec<Value> = data
        .opportunities
        .iter()
        .filter(|o| lane_visible(&cfg.scope, &o.lane))
        .map(|o| {
            let query = format!("{} {}", o.title, o.capability);
            let matches: Vec<Value> = capability_match(&data, &cfg.scope, &query)
                .iter()
                .map(|(id, score)| json!({"capability": id, "score": score}))
                .collect();
            json!({
                "id": o.id, "title": o.title, "lane": o.lane,
                "status": o.status, "capability": o.capability,
                "pays": o.pays, "deadline": o.deadline,
                "next_action": o.next_action,
                "capability_matches": matches,
            })
        })
        .collect();
    let capabilities: Vec<Value> = data
        .capabilities
        .iter()
        .filter(|c| lane_visible(&cfg.scope, &c.lane))
        .map(|c| {
            json!({"id": c.id, "lane": c.lane, "name": c.name,
                   "revenue_form": c.revenue_form, "proof": c.proof})
        })
        .collect();
    json!({
        "scope": cfg.scope,
        "summary": summary(&data, &cfg.scope),
        "opportunities": opportunities,
        "capabilities": capabilities,
        "generated_by": "lupin pipeline-board (MCP Apps)",
    })
}

/// Render the board HTML from the caller's live, lane-scoped
/// pipeline state at read time.
pub fn render_board(cfg: &Config) -> String {
    embed_payload(&board_payload(cfg))
}

/// Embed a JSON payload in the page. The payload rides in an
/// `application/json` script block; `<` is escaped so a ledger
/// title or capability string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__PIPELINE_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Lupin — opportunity pipeline</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .matches { color: #666; font-size: .78rem; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
</style>
</head>
<body>
<h1>Opportunity pipeline</h1>
<div class="sub" id="sub">Loading pipeline…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Opportunity</th><th>Lane</th><th>Status</th><th>Capability</th><th>Deadline</th><th>Next action</th></tr></thead>
  <tbody id="opportunities"></tbody>
</table>
<h2>Capability registry (caller scope)</h2>
<div class="chips" id="capabilities"></div>
<script type="application/json" id="pipeline-data">__PIPELINE_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function renderSummary(payload) {
  var summary = payload.summary || {};
  document.getElementById("sub").textContent =
    "scope: " + (payload.scope || "") + " · parse errors: " + (summary.parse_errors == null ? "?" : summary.parse_errors);
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  function chip(label, value) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = label + ": " + value;
    chips.appendChild(span);
  }
  var byStatus = summary.opportunities_by_status || {};
  Object.keys(byStatus).sort().forEach(function (k) { chip("status " + k, byStatus[k]); });
  var byLane = summary.opportunities_by_lane || {};
  Object.keys(byLane).sort().forEach(function (k) { chip("lane " + k, byLane[k]); });
  chip("capabilities", summary.capabilities == null ? "?" : summary.capabilities);
}
function render(payload) {
  renderSummary(payload);
  var tbody = document.getElementById("opportunities");
  tbody.innerHTML = "";
  (payload.opportunities || []).forEach(function (o) {
    var matches = (o.capability_matches || []).map(function (m) {
      return m.capability + " (" + m.score + ")";
    }).join(", ");
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(o.id) + " — " + esc(o.title) +
        (matches ? '<div class="matches">matches: ' + esc(matches) + "</div>" : "") +
      "</td><td>" + esc(o.lane) + "</td>" +
      "<td>" + esc(o.status) + "</td>" +
      "<td>" + esc(o.capability) + "</td>" +
      "<td>" + esc(o.deadline) + "</td>" +
      "<td>" + esc(o.next_action) + "</td>";
    tbody.appendChild(tr);
  });
  var caps = document.getElementById("capabilities");
  caps.innerHTML = "";
  (payload.capabilities || []).forEach(function (c) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = c.id + " · " + c.lane;
    caps.appendChild(span);
  });
}
var initial = JSON.parse(document.getElementById("pipeline-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call pipeline_summary and refresh the summary
// counts. If no host answers, the embedded snapshot above
// stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            var fresh = initial;
            fresh.summary = JSON.parse(content[i].text);
            renderSummary(fresh);
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "lupin-pipeline-board", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "pipeline_summary", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          var fresh = initial;
          fresh.summary = JSON.parse(content[i].text);
          renderSummary(fresh);
        } catch (e) { /* embedded snapshot stands */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const LEDGER: &str = "\
### OPP-SFW-001 — Test Grant
- **Lane:** sfw · **Capability:** CAP-FATHOM
- **Pays:** €5,000 (as stated)
- **Deadline:** 2026-11-03
- **Status:** validated
- **Next action:** Pax drafts.

### OPP-NSFW-001 — Test Pack
- **Lane:** nsfw · **Capability:** CAP-STROBE-ASSETS
- **Pays:** unstated
- **Deadline:** rolling
- **Status:** aligned
- **Next action:** Pax reviews.
";

    const CAPS: &str = "\
## SFW lane — Qompass

| ID | Capability | Revenue form | Proof / state |
|----|-----------|--------------|----------------|
| CAP-FATHOM | fathom — Rust MCP reverse-engineering server | Product + services | Published |

## NSFW lane — NTRanch

| ID | Capability | Revenue form | Proof / state |
|----|-----------|--------------|----------------|
| CAP-STROBE-ASSETS | Strobe digital products | Product sales | Account live |
";

    fn fixture(tag: &str, scope: &str) -> (PathBuf, Config) {
        let root = std::env::temp_dir().join(format!("lupin-app-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("OPPORTUNITIES.md"), LEDGER).unwrap();
        std::fs::write(root.join("CAPABILITIES.md"), CAPS).unwrap();
        let cfg = Config {
            root: root.clone(),
            scope: scope.to_string(),
        };
        (root, cfg)
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
        assert_eq!(UI_EXTENSION_ID, "io.modelcontextprotocol/ui");
    }

    #[test]
    fn board_resource_carries_the_apps_shape() {
        let resource = board_resource();
        assert_eq!(resource.uri, BOARD_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource meta");
        let csp = &meta["ui"]["csp"];
        for key in [
            "connectDomains",
            "resourceDomains",
            "frameDomains",
            "baseUriDomains",
        ] {
            assert_eq!(csp[key], json!([]), "CSP {key} must be empty");
        }
        assert_eq!(meta["ui"]["permissions"], json!({}));
    }

    #[test]
    fn board_renders_live_fixture_data() {
        let (root, cfg) = fixture("render", "operator");
        let html = render_board(&cfg);
        assert!(html.contains("Opportunity pipeline"), "page title present");
        assert!(
            html.contains("\"id\":\"OPP-SFW-001\""),
            "sfw opp in payload"
        );
        assert!(
            html.contains("\"id\":\"OPP-NSFW-001\""),
            "operator sees both lanes"
        );
        assert!(
            html.contains("id=\"pipeline-data\""),
            "payload block present"
        );
        assert!(!html.contains("src=\"http"), "no external resources");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sfw_board_never_contains_the_other_lane() {
        let (root, cfg) = fixture("scope", "sfw");
        let html = render_board(&cfg);
        assert!(html.contains("OPP-SFW-001"));
        assert!(
            !html.contains("NSFW"),
            "no nsfw entry, capability, or count"
        );
        assert!(!html.contains("STROBE"), "no nsfw capability leaks");
        assert!(html.contains("\"scope\":\"sfw\""));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"title": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        assert_eq!(
            page.matches("</script>").count(),
            2,
            "only the template's own closing tags are literal"
        );
        assert!(page.contains("\\u003c/script>"), "payload `<` is escaped");
    }
}
