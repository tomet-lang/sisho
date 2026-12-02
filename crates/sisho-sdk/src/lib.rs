//! Layer 0: SDK and protocol definitions for `sisho` extensions.
//!
//! An extension is an independent subprocess on `PATH` named `sisho-<word>`.
//! This crate provides definitions and utilities for extension developers:
//! - [`dirs`]: User-level (`SISHO_CONFIG_DIR`, `SISHO_DATA_DIR`) and repository-level (`.config/sisho/`) directory and config path resolution.
//! - [`info`]: Metadata disclosure protocol (`--sisho-extension-info`).
//! - [`jobserver`]: GNU Jobserver coordination via [`jobserver_gate`].
//! - [`repo_dirs`]: Repository-level `.config/` discovery and config locator primitives.
//! - [`switcher`]: Tool-switcher handoff protocol (`SISHO_SWITCH_TARGETS`, `SISHO_SWITCH_OUT`).

pub mod dirs;
pub mod info;
pub use jobserver_gate as jobserver;
pub use repo_dirs;
pub mod switcher;

pub use dirs::{
    CONFIG_DIR_ENV, DATA_DIR_ENV, config_dir, data_dir, repo_config_file, repo_config_locator,
    repo_sisho_dir, resolve_config_dir_with, resolve_data_dir_with,
};
pub use info::{CURRENT_SCHEMA_VERSION, Capabilities, EXTENSION_INFO_FLAG, ExtensionInfo};
pub use jobserver::{JobServerGate, JobToken};
pub use switcher::{
    SWITCH_OUT_ENV, SWITCH_TARGETS_ENV, SwitchContext, SwitchManifest, SwitchTarget,
    encode_manifest, read_switch_choice, read_switch_context, read_switch_context_with,
    write_switch_choice,
};
