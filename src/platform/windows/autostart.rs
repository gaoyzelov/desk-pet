use std::path::PathBuf;

use anyhow::{Context, Result};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "desk-pet";

pub fn is_enabled() -> bool {
    let Some(command) = stored_command() else {
        return false;
    };
    let Some(stored_path) = parse_command_path(&command) else {
        return false;
    };
    let Ok(current_path) = current_exe_path() else {
        return false;
    };
    paths_equal(&stored_path, &current_path)
}

/// Rewrite a stale HKCU Run entry (for example after the exe was moved).
/// Returns `true` when the registry value was repaired.
pub fn repair_if_stale() -> Result<bool> {
    let Some(command) = stored_command() else {
        return Ok(false);
    };
    let current_path = current_exe_path()?;

    let Some(stored_path) = parse_command_path(&command) else {
        set_enabled(true)?;
        return Ok(true);
    };
    if paths_equal(&stored_path, &current_path) {
        return Ok(false);
    }

    // Only rewrite when the old executable is actually gone. Running a debug
    // build while a valid release autostart entry exists must not hijack it.
    if std::path::Path::new(&stored_path).exists() {
        return Ok(false);
    }

    set_enabled(true)?;
    Ok(true)
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE)
        .context("open HKCU Run key")?;

    if enabled {
        let exe = current_exe_path()?;
        let value = format!("\"{exe}\"");
        key.set_value(VALUE_NAME, &value)
            .context("write autostart value")?;
    } else if let Err(err) = key.delete_value(VALUE_NAME)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        return Err(err).context("delete autostart value");
    }

    Ok(())
}

fn stored_command() -> Option<String> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .ok()?
        .get_value::<String, _>(VALUE_NAME)
        .ok()
}

fn current_exe_path() -> Result<String> {
    let exe: PathBuf = std::env::current_exe().context("resolve current exe")?;
    exe.to_str()
        .map(ToOwned::to_owned)
        .context("current exe path is not valid UTF-8")
}

fn parse_command_path(command: &str) -> Option<String> {
    let command = command.trim();
    if command.is_empty() {
        return None;
    }

    if let Some(rest) = command.strip_prefix('"') {
        let end = rest.find('"')?;
        let path = &rest[..end];
        if path.is_empty() {
            None
        } else {
            Some(path.to_string())
        }
    } else {
        command.split_whitespace().next().map(ToString::to_string)
    }
}

fn paths_equal(a: &str, b: &str) -> bool {
    normalize_path(a).eq_ignore_ascii_case(&normalize_path(b))
}

fn normalize_path(path: &str) -> String {
    path.trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_command_with_arguments() {
        assert_eq!(
            parse_command_path(r#""C:\Program Files\desk-pet\desk-pet.exe" --autostart"#),
            Some(r"C:\Program Files\desk-pet\desk-pet.exe".to_string())
        );
    }

    #[test]
    fn parses_unquoted_command() {
        assert_eq!(
            parse_command_path(r"C:\tools\desk-pet.exe"),
            Some(r"C:\tools\desk-pet.exe".to_string())
        );
    }

    #[test]
    fn rejects_empty_commands() {
        assert_eq!(parse_command_path(""), None);
        assert_eq!(parse_command_path("   "), None);
        assert_eq!(parse_command_path(r#""""#), None);
    }

    #[test]
    fn path_comparison_ignores_case_and_separators() {
        assert!(paths_equal(
            r"C:\Tools\Desk-Pet.exe",
            r"c:/tools/desk-pet.EXE"
        ));
        assert!(!paths_equal(
            r"C:\Tools\desk-pet.exe",
            r"C:\Tools\other.exe"
        ));
    }
}
