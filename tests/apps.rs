//! The MCP Apps protocol proof (SEP-1865) for the pipeline board.
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a two-lane fixture ledger:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the board must be the one `ui://` resource in
//!   `resources/list` (alongside the pre-existing `revenue://`
//!   resources) with the Apps MIME type and the no-external-
//!   origins CSP, `resources/read` must render live fixture
//!   data, and `pipeline_summary`'s DEFINITION must carry the
//!   `_meta.ui.resourceUri` link.
//! - Session B withholds the extension: `pipeline_summary` must
//!   still return the complete summary as ordinary text, BYTE-
//!   IDENTICAL to session A's — the App is an enhancement,
//!   never the only path.
//!
//! Plus the lane-scoping proof (Bloch law): an `sfw`-scoped
//! session's board contains no trace of the other lane, and the
//! adversarial half: an unknown `ui://` URI is a typed refusal
//! and a URI-less read is refused. (The markup-breakout case is
//! the unit test in src/app.rs.)

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

const BOARD_URI: &str = "ui://lupin/pipeline-board";
const APP_MIME: &str = "text/html;profile=mcp-app";

fn fixture_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lupin-apps-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("scans")).unwrap();
    std::fs::write(dir.join("OPPORTUNITIES.md"), LEDGER).unwrap();
    std::fs::write(dir.join("CAPABILITIES.md"), CAPS).unwrap();
    std::fs::write(dir.join("DESIGN.md"), "# design\n").unwrap();
    dir
}

/// Send newline-delimited JSON-RPC, collect every response line
/// (correlated by id, as in tests/integration.rs).
fn rpc(root: &Path, scope: &str, requests: &[&str]) -> Vec<serde_json::Value> {
    let bin = env!("CARGO_BIN_EXE_lupin");
    let mut child = Command::new(bin)
        .args(["--root", root.to_str().unwrap(), "--lane-scope", scope])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for req in requests {
            writeln!(stdin, "{req}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "server exit: {:?}", out.status);
    let mut resps: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    resps.sort_by_key(|r| r["id"].as_i64().unwrap_or(i64::MAX));
    resps
}

fn meta(ui: bool) -> serde_json::Value {
    let caps = if ui {
        serde_json::json!({"io.modelcontextprotocol/ui": {"mimeTypes": [APP_MIME]}})
    } else {
        serde_json::json!({})
    };
    serde_json::json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "lupin-apps-test", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": caps})
}

fn discover(ui: bool) -> String {
    serde_json::json!({"jsonrpc": "2.0", "id": 0, "method": "server/discover",
        "params": {"_meta": meta(ui)}})
    .to_string()
}

fn request(id: i64, method: &str, mut params: serde_json::Value, ui: bool) -> String {
    params["_meta"] = meta(ui);
    serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn call(id: i64, tool: &str, ui: bool) -> String {
    request(
        id,
        "tools/call",
        serde_json::json!({"name": tool, "arguments": {}}),
        ui,
    )
}

fn result_text(resp: &serde_json::Value) -> String {
    resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

// ---------- the two-session proof ----------

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    let root = fixture_root("proto");
    // Session A — the client declares the Apps extension.
    let list = request(1, "resources/list", serde_json::json!({}), true);
    let read = request(
        2,
        "resources/read",
        serde_json::json!({"uri": BOARD_URI}),
        true,
    );
    let tools = request(3, "tools/list", serde_json::json!({}), true);
    let summary_a = call(4, "pipeline_summary", true);
    let a = rpc(
        &root,
        "operator",
        &[&discover(true), &list, &read, &tools, &summary_a],
    );
    assert_eq!(a.len(), 5);
    let discovered = &a[0]["result"];
    assert_eq!(
        discovered["capabilities"]["extensions"]["io.modelcontextprotocol/ui"]["mimeTypes"],
        serde_json::json!([APP_MIME]),
        "discover advertises the Apps extension: {discovered}"
    );
    assert!(
        discovered["capabilities"]["tools"].is_object(),
        "tools capability kept"
    );
    assert!(
        discovered["capabilities"]["resources"].is_object(),
        "resources capability advertised"
    );

    let resources = a[1]["result"]["resources"].as_array().unwrap();
    let boards: Vec<_> = resources
        .iter()
        .filter(|r| r["uri"].as_str().unwrap_or("").starts_with("ui://"))
        .collect();
    assert_eq!(boards.len(), 1, "exactly one ui:// surface: {resources:?}");
    let board = boards[0];
    assert_eq!(board["uri"], BOARD_URI);
    assert_eq!(board["mimeType"], APP_MIME);
    let ui_meta = &board["_meta"]["ui"];
    for key in [
        "connectDomains",
        "resourceDomains",
        "frameDomains",
        "baseUriDomains",
    ] {
        assert_eq!(
            ui_meta["csp"][key],
            serde_json::json!([]),
            "CSP {key} empty"
        );
    }
    assert_eq!(ui_meta["permissions"], serde_json::json!({}));

    let contents = a[2]["result"]["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["uri"], BOARD_URI);
    assert_eq!(contents[0]["mimeType"], APP_MIME);
    assert_eq!(
        contents[0]["_meta"]["ui"]["csp"]["connectDomains"],
        serde_json::json!([]),
        "read content carries the same CSP meta"
    );
    let html = contents[0]["text"].as_str().unwrap();
    assert!(
        html.contains("OPP-SFW-001"),
        "board renders live fixture data"
    );
    assert!(
        html.contains("OPP-NSFW-001"),
        "operator scope sees both lanes"
    );
    assert!(
        html.contains("id=\"pipeline-data\""),
        "payload block present"
    );

    let tools = a[3]["result"]["tools"].as_array().unwrap();
    let summary_tool = tools
        .iter()
        .find(|t| t["name"] == "pipeline_summary")
        .expect("pipeline_summary served");
    assert_eq!(
        summary_tool["_meta"]["ui"]["resourceUri"], BOARD_URI,
        "the backing tool's definition links the board"
    );
    let list_tool = tools
        .iter()
        .find(|t| t["name"] == "opportunity_list")
        .expect("opportunity_list served");
    assert!(
        list_tool["_meta"]["ui"].is_null(),
        "no other tool carries the link"
    );

    // Session B — the client withholds the extension entirely.
    let summary_b = call(1, "pipeline_summary", false);
    let b = rpc(&root, "operator", &[&discover(false), &summary_b]);
    assert_eq!(
        result_text(&a[4]),
        result_text(&b[1]),
        "pipeline_summary text is byte-identical with and without the extension"
    );
}

// ---------- the lane-scoping proof (Bloch law) ----------

#[test]
fn sfw_scoped_board_never_shows_the_other_lane() {
    let root = fixture_root("scope");
    let read = request(
        1,
        "resources/read",
        serde_json::json!({"uri": BOARD_URI}),
        true,
    );
    let summary = call(2, "pipeline_summary", true);
    let resps = rpc(&root, "sfw", &[&discover(true), &read, &summary]);
    let contents = resps[1]["result"]["contents"].as_array().unwrap();
    let html = contents[0]["text"].as_str().unwrap();
    assert!(html.contains("OPP-SFW-001"), "own lane present");
    assert!(
        html.contains("\"scope\":\"sfw\""),
        "payload names its scope"
    );
    assert!(
        !html.contains("NSFW"),
        "no other-lane entry, capability, or count"
    );
    assert!(!html.contains("Test Pack"), "no other-lane title");
    assert!(!html.contains("STROBE"), "no other-lane capability");
    let text = result_text(&resps[2]);
    assert!(
        !text.contains("nsfw"),
        "summary text stays in scope: {text}"
    );
}

// ---------- adversarial half ----------

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let root = fixture_root("baduri");
    let read = request(
        1,
        "resources/read",
        serde_json::json!({"uri": "ui://lupin/nope"}),
        true,
    );
    let resps = rpc(&root, "operator", &[&discover(true), &read]);
    assert_eq!(
        resps[1]["error"]["code"], -32602,
        "typed refusal: {:?}",
        resps[1]
    );
}

#[test]
fn read_without_uri_is_refused() {
    let root = fixture_root("nouri");
    let read = request(1, "resources/read", serde_json::json!({}), true);
    let resps = rpc(&root, "operator", &[&discover(true), &read]);
    assert_eq!(
        resps[1]["error"]["code"], -32602,
        "URI-less read refused (guard normalizes the missing uri to \"\" \
         and the handler refuses it — lupin's era-guard framing contract): {:?}",
        resps[1]
    );
}
