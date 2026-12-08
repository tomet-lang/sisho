//! Standard configuration and data directory resolution for `sisho` extensions.
//!
//! When `sisho` invokes an allowed extension `sisho-<word>`, it sets
//! [`CONFIG_DIR_ENV`] (`SISHO_CONFIG_DIR`) and [`DATA_DIR_ENV`] (`SISHO_DATA_DIR`)
//! in the child process environment. Extensions can call [`config_dir`] and
//! [`data_dir`] to resolve their isolated directories whether invoked via
//! `sisho <word>` or directly as `sisho-<word>`.
//!
//! For repository-level configuration under `<root>/.config/sisho/`, this module
//! also provides [`repo_sisho_dir`], [`repo_config_file`], and
//! [`repo_config_locator`] backed by [`repo_dirs`].

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use repo_dirs::{ConfigLocator, NamespaceDirs, RepoDirs};

/// Environment variable set by `sisho` pointing to the extension's configuration directory,
/// `<config base>/sisho/<word>` (see [`config_dir`]).
pub const CONFIG_DIR_ENV: &str = "SISHO_CONFIG_DIR";

/// Environment variable set by `sisho` pointing to the extension's data directory,
/// `<data base>/sisho/<word>` (see [`data_dir`]).
pub const DATA_DIR_ENV: &str = "SISHO_DATA_DIR";

/// Resolve the configuration directory for the extension named `word`.
///
/// `SISHO_CONFIG_DIR` if set and non-empty, otherwise `<config base>/sisho/<word>`. The config
/// base is `$XDG_CONFIG_HOME` if set and non-empty; otherwise `%APPDATA%` on Windows, and
/// `$HOME/.config` elsewhere. `None` when none of these is set.
pub fn config_dir(word: &str) -> Option<PathBuf> {
    resolve_config_dir_with(word, |key| env::var_os(key))
}

/// Resolve the data directory for the extension named `word`.
///
/// `SISHO_DATA_DIR` if set and non-empty, otherwise `<data base>/sisho/<word>`. The data base is
/// `$XDG_DATA_HOME` if set and non-empty; otherwise `%LOCALAPPDATA%` on Windows, and
/// `$HOME/.local/share` elsewhere. `None` when none of these is set.
///
/// Data stays on this machine (`%LOCALAPPDATA%`, not the roaming `%APPDATA%`): it is about this
/// machine's files, such as `sisho`'s record of which programs are trusted.
pub fn data_dir(word: &str) -> Option<PathBuf> {
    resolve_data_dir_with(word, |key| env::var_os(key))
}

/// `sisho`'s own data directory, `<data base>/sisho` (the base as for [`data_dir`]), where it
/// keeps its record of trusted extensions.
pub fn sisho_data_dir() -> Option<PathBuf> {
    resolve_sisho_data_dir_with(|key| env::var_os(key))
}

/// Resolve [`sisho_data_dir`] using a custom environment lookup function.
pub fn resolve_sisho_data_dir_with<F>(lookup: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    Some(user_base(Base::Data, cfg!(windows), lookup)?.join("sisho"))
}

/// Resolve the configuration directory for `word` using a custom environment lookup function.
pub fn resolve_config_dir_with<F>(word: &str, lookup: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    resolve_dir_with(word, CONFIG_DIR_ENV, Base::Config, lookup)
}

/// Resolve the data directory for `word` using a custom environment lookup function.
pub fn resolve_data_dir_with<F>(word: &str, lookup: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    resolve_dir_with(word, DATA_DIR_ENV, Base::Data, lookup)
}

/// Return the repository-level `sisho` namespace directory (`<root>/.config/sisho`).
#[must_use]
pub fn repo_sisho_dir(root: impl Into<PathBuf>) -> NamespaceDirs {
    RepoDirs::from_root(root).namespace("sisho")
}

/// Return the repository-level configuration file path `<root>/.config/sisho/<word>.<ext>`.
#[must_use]
pub fn repo_config_file(root: impl Into<PathBuf>, word: &str, ext: &str) -> PathBuf {
    repo_sisho_dir(root).config_file(format!("{word}.{ext}"))
}

/// Build a [`ConfigLocator`] targeting `<root>/.config/sisho/<word>.<ext>` and
/// `<root>/.config/sisho-<word>.<ext>`.
///
/// The returned locator uses [`repo_dirs::ConflictPolicy::Deny`] by default, so
/// having both paths present simultaneously returns [`repo_dirs::ResolveError::Ambiguous`].
/// Callers can also chain `.in_root(...)` for legacy root-level fallbacks and call
/// `.resolve()`.
#[must_use]
pub fn repo_config_locator(root: impl Into<PathBuf>, word: &str, ext: &str) -> ConfigLocator {
    RepoDirs::from_root(root)
        .locate()
        .in_config(format!("sisho/{word}.{ext}"))
        .in_config(format!("sisho-{word}.{ext}"))
}

fn is_non_empty(value: &OsStr) -> bool {
    match value.to_str() {
        Some(s) => !s.trim().is_empty(),
        None => !value.is_empty(),
    }
}

/// The per-user directory that `sisho/` sits in.
#[derive(Clone, Copy)]
enum Base {
    Config,
    Data,
}

fn resolve_dir_with<F>(word: &str, override_env: &str, base: Base, lookup: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    if let Some(dir) = lookup(override_env).filter(|v| is_non_empty(v)) {
        return Some(PathBuf::from(dir));
    }
    Some(
        user_base(base, cfg!(windows), lookup)?
            .join("sisho")
            .join(word),
    )
}

/// The base directory: the XDG variable on every platform, then the platform's own place. On
/// Windows that is the profile's application data, and `HOME` is not read: shells such as Git
/// Bash set it, and the directory must not depend on which shell started `sisho`.
fn user_base<F>(base: Base, windows: bool, lookup: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    let (xdg, windows_var, home_subpath): (&str, &str, &[&str]) = match base {
        Base::Config => ("XDG_CONFIG_HOME", "APPDATA", &[".config"]),
        Base::Data => ("XDG_DATA_HOME", "LOCALAPPDATA", &[".local", "share"]),
    };
    if let Some(dir) = lookup(xdg).filter(|v| is_non_empty(v)) {
        return Some(PathBuf::from(dir));
    }
    if windows {
        return lookup(windows_var)
            .filter(|v| is_non_empty(v))
            .map(PathBuf::from);
    }
    let mut path = PathBuf::from(lookup("HOME").filter(|v| is_non_empty(v))?);
    path.extend(home_subpath);
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_dir_prefers_sisho_config_dir_then_xdg_then_home() {
        let with_override = resolve_config_dir_with("board", |k| match k {
            "SISHO_CONFIG_DIR" => Some(OsString::from("/custom/config/board")),
            "XDG_CONFIG_HOME" => Some(OsString::from("/xdg/config")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(with_override, Some(PathBuf::from("/custom/config/board")));

        let with_xdg = resolve_config_dir_with("board", |k| match k {
            "SISHO_CONFIG_DIR" => Some(OsString::from("")),
            "XDG_CONFIG_HOME" => Some(OsString::from("/xdg/config")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(with_xdg, Some(PathBuf::from("/xdg/config/sisho/board")));

        let with_whitespace_override = resolve_config_dir_with("board", |k| match k {
            "SISHO_CONFIG_DIR" => Some(OsString::from("   \t")),
            "XDG_CONFIG_HOME" => Some(OsString::from("  ")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(
            with_whitespace_override,
            Some(PathBuf::from("/home/alice/.config/sisho/board"))
        );

        let with_home = resolve_config_dir_with("board", |k| match k {
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(
            with_home,
            Some(PathBuf::from("/home/alice/.config/sisho/board"))
        );

        let with_none = resolve_config_dir_with("board", |_| None);
        assert_eq!(with_none, None);
    }

    #[test]
    fn windows_uses_the_profile_application_data_and_not_home() {
        let env = |k: &str| match k {
            "APPDATA" => Some(OsString::from(r"C:\Users\a\AppData\Roaming")),
            "LOCALAPPDATA" => Some(OsString::from(r"C:\Users\a\AppData\Local")),
            "HOME" => Some(OsString::from("/c/Users/a")),
            _ => None,
        };
        assert_eq!(
            user_base(Base::Config, true, env),
            Some(PathBuf::from(r"C:\Users\a\AppData\Roaming"))
        );
        assert_eq!(
            user_base(Base::Data, true, env),
            Some(PathBuf::from(r"C:\Users\a\AppData\Local"))
        );
        // XDG still comes first, as on every platform.
        let with_xdg = |k: &str| match k {
            "XDG_DATA_HOME" => Some(OsString::from(r"D:\xdg\data")),
            other => env(other),
        };
        assert_eq!(
            user_base(Base::Data, true, with_xdg),
            Some(PathBuf::from(r"D:\xdg\data"))
        );
        // With neither, there is no directory, whatever HOME says.
        let only_home = |k: &str| (k == "HOME").then(|| OsString::from("/c/Users/a"));
        assert_eq!(user_base(Base::Config, true, only_home), None);
    }

    #[test]
    fn sisho_data_dir_is_the_data_base_with_sisho() {
        let env = |k: &str| (k == "HOME").then(|| OsString::from("/home/alice"));
        assert_eq!(
            user_base(Base::Data, false, env).map(|base| base.join("sisho")),
            Some(PathBuf::from("/home/alice/.local/share/sisho"))
        );
        let xdg = |k: &str| (k == "XDG_DATA_HOME").then(|| OsString::from("/xdg/data"));
        assert_eq!(
            resolve_sisho_data_dir_with(xdg),
            Some(PathBuf::from("/xdg/data/sisho"))
        );
    }

    #[test]
    fn data_dir_prefers_sisho_data_dir_then_xdg_then_home() {
        let with_override = resolve_data_dir_with("desk", |k| match k {
            "SISHO_DATA_DIR" => Some(OsString::from("/custom/data/desk")),
            "XDG_DATA_HOME" => Some(OsString::from("/xdg/data")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(with_override, Some(PathBuf::from("/custom/data/desk")));

        let with_xdg = resolve_data_dir_with("desk", |k| match k {
            "SISHO_DATA_DIR" => Some(OsString::from("")),
            "XDG_DATA_HOME" => Some(OsString::from("/xdg/data")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(with_xdg, Some(PathBuf::from("/xdg/data/sisho/desk")));

        let with_whitespace_override = resolve_data_dir_with("desk", |k| match k {
            "SISHO_DATA_DIR" => Some(OsString::from("  \n")),
            "XDG_DATA_HOME" => Some(OsString::from("")),
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(
            with_whitespace_override,
            Some(PathBuf::from("/home/alice/.local/share/sisho/desk"))
        );

        let with_home = resolve_data_dir_with("desk", |k| match k {
            "HOME" => Some(OsString::from("/home/alice")),
            _ => None,
        });
        assert_eq!(
            with_home,
            Some(PathBuf::from("/home/alice/.local/share/sisho/desk"))
        );

        let with_none = resolve_data_dir_with("desk", |_| None);
        assert_eq!(with_none, None);
    }

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sisho-sdk-dirs-{}-{}-{id}",
                std::process::id(),
                label
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn write_empty_file(path: &std::path::Path) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dirs");
        }
        std::fs::write(path, "").expect("write file");
    }

    #[test]
    fn repo_sisho_dir_returns_dot_config_sisho() {
        let dir = repo_sisho_dir("/workspace/project");
        assert_eq!(
            dir.config_dir(),
            std::path::Path::new("/workspace/project/.config/sisho")
        );
        assert_eq!(
            dir.config_file("board.toml"),
            PathBuf::from("/workspace/project/.config/sisho/board.toml")
        );
    }

    #[test]
    fn repo_config_file_returns_expected_path() {
        let path = repo_config_file("/workspace/project", "board", "toml");
        assert_eq!(
            path,
            PathBuf::from("/workspace/project/.config/sisho/board.toml")
        );
    }

    #[test]
    fn repo_config_locator_without_fallback() {
        let tmp_missing = TempDir::new("locator-missing");
        let locator_missing = repo_config_locator(&tmp_missing.path, "board", "toml");
        assert_eq!(locator_missing.resolve().expect("resolve missing"), None);

        let tmp_nested = TempDir::new("locator-nested");
        let nested_path = tmp_nested.path.join(".config/sisho/board.toml");
        write_empty_file(&nested_path);
        assert_eq!(
            repo_config_locator(&tmp_nested.path, "board", "toml")
                .resolve()
                .expect("resolve nested"),
            Some(nested_path)
        );

        let tmp_prefixed = TempDir::new("locator-prefixed");
        let prefixed_path = tmp_prefixed.path.join(".config/sisho-board.toml");
        write_empty_file(&prefixed_path);
        assert_eq!(
            repo_config_locator(&tmp_prefixed.path, "board", "toml")
                .resolve()
                .expect("resolve prefixed"),
            Some(prefixed_path)
        );

        let tmp_both = TempDir::new("locator-both-config");
        let both_nested = tmp_both.path.join(".config/sisho/board.toml");
        let both_prefixed = tmp_both.path.join(".config/sisho-board.toml");
        write_empty_file(&both_nested);
        write_empty_file(&both_prefixed);
        let err = repo_config_locator(&tmp_both.path, "board", "toml")
            .resolve()
            .expect_err("both config paths should be ambiguous");
        assert_eq!(
            err,
            repo_dirs::ResolveError::Ambiguous(vec![both_nested, both_prefixed])
        );
    }

    #[test]
    fn repo_config_locator_with_root_fallback_and_ambiguity() {
        let tmp_config = TempDir::new("locator-config-only");
        let config_path = tmp_config.path.join(".config/sisho/board.toml");
        write_empty_file(&config_path);
        let resolved = repo_config_locator(&tmp_config.path, "board", "toml")
            .in_root(".board.toml")
            .resolve()
            .expect("resolve config only");
        assert_eq!(resolved, Some(config_path));

        let tmp_prefixed = TempDir::new("locator-prefixed-only");
        let prefixed_path = tmp_prefixed.path.join(".config/sisho-board.toml");
        write_empty_file(&prefixed_path);
        let resolved = repo_config_locator(&tmp_prefixed.path, "board", "toml")
            .in_root(".board.toml")
            .resolve()
            .expect("resolve prefixed only");
        assert_eq!(resolved, Some(prefixed_path));

        let tmp_legacy = TempDir::new("locator-legacy-only");
        let legacy_path = tmp_legacy.path.join(".board.toml");
        write_empty_file(&legacy_path);
        let resolved = repo_config_locator(&tmp_legacy.path, "board", "toml")
            .in_root(".board.toml")
            .resolve()
            .expect("resolve legacy only");
        assert_eq!(resolved, Some(legacy_path));

        let tmp_all = TempDir::new("locator-all-three");
        let all_nested = tmp_all.path.join(".config/sisho/board.toml");
        let all_prefixed = tmp_all.path.join(".config/sisho-board.toml");
        let all_legacy = tmp_all.path.join(".board.toml");
        write_empty_file(&all_nested);
        write_empty_file(&all_prefixed);
        write_empty_file(&all_legacy);
        let err = repo_config_locator(&tmp_all.path, "board", "toml")
            .in_root(".board.toml")
            .resolve()
            .expect_err("all three files should be ambiguous");
        assert_eq!(
            err,
            repo_dirs::ResolveError::Ambiguous(vec![all_nested, all_prefixed, all_legacy])
        );
    }
}
