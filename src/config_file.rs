//! Lupin's XDG config file: `$XDG_CONFIG_HOME/lupin/lupin.toml`
//! (XDG_CONFIG_HOME resolved env-first; `~/.config` when it is
//! unset or empty).
//!
//! Precedence for every setting: explicit flag / environment
//! override > this file > compiled-in default. A missing file is
//! not an error — the defaults apply, exactly as before this file
//! existed. A file that exists but does not parse is a startup
//! refusal: a config the operator wrote and the server silently
//! ignored would be worse than no config at all.

use std::path::PathBuf;

/// The settings lupin reads from its config file. Every field is
/// optional; an absent field falls through to the next precedence
/// layer.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// Ledger/capability root (flag `--root`, env `REVENUE_ROOT`
    /// outrank this).
    pub root: Option<PathBuf>,
    /// Lane scope: `operator` or `sfw` (flag `--lane-scope`
    /// outranks this).
    pub lane_scope: Option<String>,
}

/// Resolve the config file path: an explicit `--config` path wins;
/// otherwise `$XDG_CONFIG_HOME/lupin/lupin.toml`, with
/// `$HOME/.config` as the XDG fallback. `None` when neither
/// XDG_CONFIG_HOME nor HOME is set (no file layer then).
pub fn config_path(explicit: Option<&std::path::Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(path.to_path_buf());
    }
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(base.join("lupin").join("lupin.toml"))
}

/// Load the config file at the resolved path. Missing file →
/// all-default `FileConfig`. Unreadable or malformed file → `Err`
/// carrying a message for the caller to refuse startup with.
pub fn load(explicit: Option<&std::path::Path>) -> Result<FileConfig, String> {
    let Some(path) = config_path(explicit) else {
        return Ok(FileConfig::default());
    };
    if !path.exists() {
        return Ok(FileConfig::default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("lupin: cannot read config {}: {e}", path.display()))?;
    toml::from_str(&text)
        .map_err(|e| format!("lupin: invalid config {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_keys_and_rejects_unknown() {
        let cfg: FileConfig =
            toml::from_str("root = \"/srv/rev\"\nlane_scope = \"sfw\"\n").expect("valid file parses");
        assert_eq!(cfg.root, Some(PathBuf::from("/srv/rev")));
        assert_eq!(cfg.lane_scope.as_deref(), Some("sfw"));
        assert!(toml::from_str::<FileConfig>("bogus = 1\n").is_err());
        assert!(FileConfig::default().root.is_none());
    }
}
