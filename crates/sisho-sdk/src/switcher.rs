//! Tool-switcher handoff protocol for `sisho` extensions.
//!
//! When a TUI extension supports switching to another `sisho` tool without
//! leaving the terminal session cleanly uncoordinated, `sisho` passes the
//! available targets in [`SWITCH_TARGETS_ENV`] and a temporary output file path
//! in [`SWITCH_OUT_ENV`]. The extension reads [`read_switch_context`], lets the
//! user pick a target, writes the chosen word with [`write_switch_choice`], and
//! exits; `sisho` then reads [`read_switch_choice`] and launches the new tool.

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Environment variable containing the JSON-encoded [`SwitchManifest`].
pub const SWITCH_TARGETS_ENV: &str = "SISHO_SWITCH_TARGETS";

/// Environment variable containing the path where the chosen tool word should be written.
pub const SWITCH_OUT_ENV: &str = "SISHO_SWITCH_OUT";

/// A single switchable tool entry in a [`SwitchManifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchTarget {
    /// Subcommand word (e.g. `"board"`, `"desk"`, `"history"`).
    pub word: String,
    /// Optional version string disclosed by the tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Optional one-line description of the tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
}

/// Manifest of tools available to switch to from the current tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchManifest {
    /// Word of the currently running tool.
    pub current: String,
    /// Candidate tools available in the switcher.
    pub targets: Vec<SwitchTarget>,
}

/// Resolved switcher context from the process environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchContext {
    /// Parsed manifest of current and available tools.
    pub manifest: SwitchManifest,
    /// Path where the selected tool word should be written before exiting.
    pub out_path: PathBuf,
}

/// Read the switcher context from [`SWITCH_TARGETS_ENV`] and [`SWITCH_OUT_ENV`].
///
/// Returns `None` if either variable is missing or empty, if the manifest JSON
/// is invalid, or if there are no targets differing from `current`.
pub fn read_switch_context() -> Option<SwitchContext> {
    read_switch_context_with(|key| env::var_os(key))
}

/// Read the switcher context using a custom environment lookup function.
pub fn read_switch_context_with<F>(lookup: F) -> Option<SwitchContext>
where
    F: Fn(&str) -> Option<OsString>,
{
    let raw_manifest = lookup(SWITCH_TARGETS_ENV)
        .and_then(|v| v.into_string().ok())
        .filter(|s| !s.trim().is_empty())?;
    let out_path = lookup(SWITCH_OUT_ENV).filter(|v| is_non_empty(v))?;

    let manifest: SwitchManifest = serde_json::from_str(&raw_manifest).ok()?;
    if manifest.targets.is_empty()
        || !manifest
            .targets
            .iter()
            .any(|target| target.word != manifest.current)
    {
        return None;
    }

    Some(SwitchContext {
        manifest,
        out_path: PathBuf::from(out_path),
    })
}

/// Serialize a [`SwitchManifest`] to a compact JSON string.
pub fn encode_manifest(manifest: &SwitchManifest) -> Result<String, serde_json::Error> {
    serde_json::to_string(manifest)
}

/// Write the selected tool `word` (trimmed, non-empty) to `out_path`.
pub fn write_switch_choice(out_path: &Path, word: &str) -> io::Result<()> {
    let trimmed = word.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "switch choice must not be empty",
        ));
    }
    fs::write(out_path, trimmed)
}

/// Read and trim the selected tool word from `out_path`.
///
/// Returns `None` if the file cannot be read or contains only whitespace.
pub fn read_switch_choice(out_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(out_path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn is_non_empty(value: &OsStr) -> bool {
    match value.to_str() {
        Some(s) => !s.trim().is_empty(),
        None => !value.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_choice_path(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "sisho-sdk-switcher-{label}-{}-{id}.txt",
            std::process::id()
        ))
    }

    #[test]
    fn encode_and_decode_manifest_roundtrip() {
        let manifest = SwitchManifest {
            current: "desk".to_owned(),
            targets: vec![
                SwitchTarget {
                    word: "board".to_owned(),
                    version: Some("0.1.0".to_owned()),
                    about: Some("Project status dashboard".to_owned()),
                },
                SwitchTarget {
                    word: "desk".to_owned(),
                    version: None,
                    about: None,
                },
            ],
        };

        let encoded = encode_manifest(&manifest).expect("encode manifest");
        assert!(!encoded.contains("\"version\":null"));
        assert!(!encoded.contains("\"about\":null"));

        let decoded: SwitchManifest = serde_json::from_str(&encoded).expect("decode manifest");
        assert_eq!(decoded, manifest);
    }

    #[test]
    fn read_switch_context_with_valid_and_invalid_inputs() {
        let manifest = SwitchManifest {
            current: "desk".to_owned(),
            targets: vec![
                SwitchTarget {
                    word: "desk".to_owned(),
                    version: Some("0.1.0".to_owned()),
                    about: Some("Workspace".to_owned()),
                },
                SwitchTarget {
                    word: "history".to_owned(),
                    version: Some("0.2.0".to_owned()),
                    about: Some("Note history".to_owned()),
                },
            ],
        };
        let encoded = encode_manifest(&manifest).expect("encode manifest");

        // Valid context.
        let ctx = read_switch_context_with(|k| match k {
            SWITCH_TARGETS_ENV => Some(OsString::from(&encoded)),
            SWITCH_OUT_ENV => Some(OsString::from("/tmp/switch-out.txt")),
            _ => None,
        })
        .expect("valid switch context");
        assert_eq!(ctx.manifest, manifest);
        assert_eq!(ctx.out_path, PathBuf::from("/tmp/switch-out.txt"));

        // Missing env vars.
        assert_eq!(
            read_switch_context_with(|k| match k {
                SWITCH_TARGETS_ENV => Some(OsString::from(&encoded)),
                _ => None,
            }),
            None
        );
        assert_eq!(
            read_switch_context_with(|k| match k {
                SWITCH_OUT_ENV => Some(OsString::from("/tmp/switch-out.txt")),
                _ => None,
            }),
            None
        );

        // Empty targets.
        let empty_targets = encode_manifest(&SwitchManifest {
            current: "desk".to_owned(),
            targets: vec![],
        })
        .expect("encode empty");
        assert_eq!(
            read_switch_context_with(|k| match k {
                SWITCH_TARGETS_ENV => Some(OsString::from(&empty_targets)),
                SWITCH_OUT_ENV => Some(OsString::from("/tmp/switch-out.txt")),
                _ => None,
            }),
            None
        );

        // Only-current target.
        let only_current = encode_manifest(&SwitchManifest {
            current: "desk".to_owned(),
            targets: vec![SwitchTarget {
                word: "desk".to_owned(),
                version: None,
                about: None,
            }],
        })
        .expect("encode only current");
        assert_eq!(
            read_switch_context_with(|k| match k {
                SWITCH_TARGETS_ENV => Some(OsString::from(&only_current)),
                SWITCH_OUT_ENV => Some(OsString::from("/tmp/switch-out.txt")),
                _ => None,
            }),
            None
        );

        // Malformed JSON.
        assert_eq!(
            read_switch_context_with(|k| match k {
                SWITCH_TARGETS_ENV => Some(OsString::from("{not-json")),
                SWITCH_OUT_ENV => Some(OsString::from("/tmp/switch-out.txt")),
                _ => None,
            }),
            None
        );
    }

    #[test]
    fn write_and_read_switch_choice_roundtrip() {
        let path = temp_choice_path("roundtrip");
        write_switch_choice(&path, "  board \n").expect("write switch choice");
        assert_eq!(read_switch_choice(&path), Some("board".to_owned()));
        let _ = fs::remove_file(&path);

        let empty_path = temp_choice_path("empty");
        let err = write_switch_choice(&empty_path, "   \n").expect_err("reject empty word");
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(read_switch_choice(&empty_path), None);
    }
}
