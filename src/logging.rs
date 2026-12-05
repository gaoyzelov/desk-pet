use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;

const MAX_LOG_BYTES: u64 = 1024 * 1024;
static INITIALIZED: AtomicBool = AtomicBool::new(false);

pub fn init() {
    let path = log_path();
    rotate_if_needed(&path);
    INITIALIZED.store(true, Ordering::Relaxed);
    log("=== desk-pet start ===");

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = format!("PANIC: {info}");
        log(&message);
        if cfg!(debug_assertions) {
            default_hook(info);
        }
        show_crash_box(&message);
    }));
}

pub fn info(message: &str) {
    log(&format!("INFO: {message}"));
}

pub fn warn(message: &str) {
    log(&format!("WARN: {message}"));
}

pub fn error(message: &str) {
    log(&format!("ERROR: {message}"));
}

fn log(message: &str) {
    if !INITIALIZED.load(Ordering::Relaxed) {
        return;
    }

    let path = log_path();
    rotate_if_needed(&path);
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let _ = writeln!(file, "[{timestamp}] {message}");
}

fn rotate_if_needed(path: &Path) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return;
    };
    if metadata.len() < MAX_LOG_BYTES {
        return;
    }

    let old = path.with_file_name("desk-pet.old.log");
    let _ = std::fs::remove_file(&old);
    let _ = std::fs::rename(path, old);
}

fn log_path() -> PathBuf {
    ProjectDirs::from("", "", "desk-pet")
        .map(|dirs| dirs.config_dir().join("desk-pet.log"))
        .unwrap_or_else(|| PathBuf::from("desk-pet.log"))
}

#[cfg(windows)]
fn show_crash_box(message: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::PCWSTR;

    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "desk-pet crashed".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_crash_box(_message: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_oversized_log() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("desk-pet-log-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("desk-pet.log");
        std::fs::write(&path, vec![b'x'; MAX_LOG_BYTES as usize + 1]).unwrap();

        rotate_if_needed(&path);

        assert!(!path.exists());
        assert!(dir.join("desk-pet.old.log").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
