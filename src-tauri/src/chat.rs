//! Chat commands: Claude Code through the user's own login, and optional Gemini.

use claudia_core::{claude, gemini};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const SYSTEM: &str = "You are Claudia, a small helper on the user's PC. Be brief and clear. Use simple English. Put code in code blocks.";

#[derive(Deserialize)]
pub struct TurnIn {
    pub role: String,
    pub text: String,
}

fn turns(h: Vec<TurnIn>) -> Vec<claude::Turn> {
    h.into_iter().map(|t| claude::Turn { role: t.role, text: t.text }).collect()
}

#[derive(Serialize)]
pub struct ChatFail {
    /// "signin" when Claude Code needs a login, otherwise "other".
    pub kind: &'static str,
    pub message: String,
}

fn other(message: impl Into<String>) -> ChatFail {
    ChatFail { kind: "other", message: message.into() }
}

/// The Claude Code program, if it is installed.
fn find_claude() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        dirs.push(PathBuf::from(h).join(".local").join("bin"));
    }
    if let Some(a) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(a).join("npm"));
    }
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

#[tauri::command]
pub fn claude_installed() -> bool {
    find_claude().is_some()
}

#[tauri::command]
pub async fn claude_chat(model: String, history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    claude_ask(model, history, question).await
}

/// One answer from the user's own Claude Code. It can only answer: no tools, no files.
pub async fn claude_ask(model: String, history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    let exe = find_claude().ok_or_else(|| other("Claude Code is not installed."))?;
    let model = if ["opus", "sonnet", "haiku"].contains(&model.as_str()) { model } else { "sonnet".into() };
    let prompt = claude::chat_prompt(&turns(history), &question);
    let workdir = std::env::temp_dir().join("claudia-run");
    std::fs::create_dir_all(&workdir).map_err(|e| other(e.to_string()))?;

    let mut cmd = tokio::process::Command::new(&exe);
    cmd.args(claude::build_args(&model, SYSTEM, &[]))
        .current_dir(&workdir)
        .env_remove("CLAUDECODE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // An npm install is a node script: its own folder must be on PATH so it finds node.
    if let Some(dir) = exe.parent() {
        let mut dirs = vec![dir.to_path_buf()];
        dirs.extend(std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default());
        if let Ok(joined) = std::env::join_paths(dirs) {
            cmd.env("PATH", joined);
        }
    }
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window

    let mut child = cmd.spawn().map_err(|e| other(format!("Could not start Claude Code: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes()).await.map_err(|e| other(e.to_string()))?;
    }
    let out = tokio::time::timeout(Duration::from_secs(180), child.wait_with_output())
        .await
        .map_err(|_| other("Claude Code took too long to answer."))?
        .map_err(|e| other(e.to_string()))?;
    claude::parse_output(&out.stdout).map_err(|msg| {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let full = match stderr.trim().lines().last() {
            Some(last) if !last.is_empty() => format!("{msg} ({last})"),
            _ => msg,
        };
        match claude::classify_error(&full) {
            claude::Problem::NotSignedIn => ChatFail { kind: "signin", message: full },
            claude::Problem::Other(m) => other(m),
        }
    })
}

/// Opens a terminal in a folder with Claude Code running, as you would by hand.
#[tauri::command]
pub fn open_claude_code(folder: String) -> Result<(), String> {
    let dir = PathBuf::from(folder.trim());
    if !dir.is_dir() {
        return Err("That folder does not exist.".into());
    }
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/c", "start", "Claude Code", "cmd", "/k", "claude"])
            .current_dir(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        Err("Opening a terminal works on Windows only.".into())
    }
}

// ── Gemini (optional) ────────────────────────────────────────────────────────

#[cfg(windows)]
fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("Claudia", "gemini-key").map_err(|e| e.to_string())
}

fn saved_key() -> Option<String> {
    #[cfg(windows)]
    {
        entry().ok()?.get_password().ok().filter(|k| !k.is_empty())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[tauri::command]
pub fn gemini_has_key() -> bool {
    saved_key().is_some()
}

#[tauri::command]
pub fn gemini_set_key(key: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let key = key.trim();
        if key.is_empty() {
            return Err("Paste your key first.".into());
        }
        entry()?.set_password(key).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = key;
        Err("Saving the key works on Windows only.".into())
    }
}

#[tauri::command]
pub fn gemini_clear_key() -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = entry()?.delete_credential();
    }
    Ok(())
}

#[tauri::command]
pub async fn gemini_chat(model: String, history: Vec<TurnIn>, question: String) -> Result<String, String> {
    let key = saved_key().ok_or("Add your Gemini key in the chat settings first.")?;
    let model = if model.trim().is_empty() { gemini::DEFAULT_MODEL.to_string() } else { model };
    let body = gemini::request_body(&model, SYSTEM, &turns(history), &question).to_string();
    let bytes = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let res = ureq::post(gemini::ENDPOINT)
            .set("Authorization", &format!("Bearer {key}"))
            .set("Content-Type", "application/json")
            .timeout(Duration::from_secs(90))
            .send_string(&body);
        let resp = match res {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => return Err(format!("Could not reach Gemini: {e}")),
        };
        Ok(resp.into_string().map_err(|e| e.to_string())?.into_bytes())
    })
    .await
    .map_err(|e| e.to_string())??;
    gemini::parse_response(&bytes)
}
