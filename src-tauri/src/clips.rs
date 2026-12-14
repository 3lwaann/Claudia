//! Clipboard history. Off until the user turns it on. Kept in memory, never on disk.
//! Password managers mark what no watcher should see: those copies are skipped.

use claudia_core::clips::{push_recent, usable, Clip};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static WATCHING: AtomicBool = AtomicBool::new(false);
static RECENT: Mutex<Vec<Clip>> = Mutex::new(Vec::new());
static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[cfg(windows)]
mod os {
    pub fn seq() -> u32 {
        clipboard_win::seq_num().map(|n| n.get()).unwrap_or(0)
    }
    pub fn read_text() -> Option<String> {
        clipboard_win::get_clipboard_string().ok()
    }
    pub fn write_text(text: &str) -> Result<(), String> {
        clipboard_win::set_clipboard_string(text).map_err(|e| e.to_string())
    }
    /// Password managers set these formats to stay out of clipboard watchers.
    pub fn secret_on_clipboard() -> bool {
        ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore", "CanIncludeInClipboardHistory"]
            .iter()
            .any(|name| clipboard_win::register_format(name).is_some_and(|f| clipboard_win::is_format_avail(f.get())))
    }
}

#[cfg(not(windows))]
mod os {
    pub fn seq() -> u32 {
        0
    }
    pub fn read_text() -> Option<String> {
        None
    }
    pub fn write_text(_text: &str) -> Result<(), String> {
        Err("The clipboard works on Windows only.".into())
    }
    pub fn secret_on_clipboard() -> bool {
        false
    }
}

/// Starts the watcher thread once. It does nothing while the switch is off.
pub fn start() {
    std::thread::spawn(|| {
        let mut last = 0;
        let mut started = false;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if !WATCHING.load(Ordering::SeqCst) {
                started = false;
                continue;
            }
            let seq = os::seq();
            if seq == last {
                continue;
            }
            last = seq;
            // The first look only notes what is there: a copy from before the switch is not listed.
            if !std::mem::replace(&mut started, true) || os::secret_on_clipboard() {
                continue;
            }
            if let Some(text) = os::read_text().as_deref().and_then(usable) {
                let clip = Clip { id: NEXT_ID.fetch_add(1, Ordering::SeqCst), text, date: now_ms() };
                if let Ok(mut r) = RECENT.lock() {
                    push_recent(&mut r, clip);
                }
            }
        }
    });
}

/// Puts text on the clipboard without listing it in the history.
pub fn put(text: &str) -> Result<(), String> {
    os::write_text(text)
}

/// The kept copies, newest first.
pub fn recent() -> Vec<Clip> {
    RECENT.lock().map(|r| r.clone()).unwrap_or_default()
}

#[derive(serde::Serialize)]
pub struct View {
    watching: bool,
    recent: Vec<Clip>,
}

#[tauri::command]
pub fn clips_view() -> View {
    View { watching: WATCHING.load(Ordering::SeqCst), recent: RECENT.lock().map(|r| r.clone()).unwrap_or_default() }
}

#[tauri::command]
pub fn clips_set_watching(on: bool) {
    WATCHING.store(on, Ordering::SeqCst);
    if !on {
        if let Ok(mut r) = RECENT.lock() {
            r.clear();
        }
    }
}

#[tauri::command]
pub fn clips_clear() {
    if let Ok(mut r) = RECENT.lock() {
        r.clear();
    }
}
