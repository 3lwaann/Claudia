//! Chat commands: Claude Code through the user's own login, and optional Gemini.

use claudia_core::{antigravity, claude, gemini, gemini_cli};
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

/// A command-line tool (`claude`, `gemini`), if it is installed.
fn find_cli(name: &str) -> Option<PathBuf> {
    let file_names: Vec<String> = if cfg!(windows) { vec![format!("{name}.exe"), format!("{name}.cmd")] } else { vec![name.to_string()] };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        dirs.push(PathBuf::from(h).join(".local").join("bin"));
    }
    if let Some(a) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(a).join("npm"));
    }
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(&l).join("Volta").join("bin"));
        dirs.push(PathBuf::from(l).join("pnpm"));
    }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        dirs.push(PathBuf::from(h).join(".bun").join("bin"));
    }
    dirs.iter().flat_map(|d| file_names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

#[tauri::command]
pub fn claude_installed() -> bool {
    find_cli("claude").is_some()
}

#[tauri::command]
pub fn gemini_cli_installed() -> bool {
    find_cli("gemini").is_some()
}

#[tauri::command]
pub fn agy_installed() -> bool {
    find_cli("agy").is_some()
}

struct Ran {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
}

/// Runs a tool once in an empty folder of ours: the prompt goes on stdin, no window shows.
async fn run_cli(exe: &std::path::Path, args: Vec<String>, prompt: &str, folder: &str, name: &str) -> Result<Ran, ChatFail> {
    let workdir = std::env::temp_dir().join(folder);
    std::fs::create_dir_all(&workdir).map_err(|e| other(e.to_string()))?;

    let mut cmd = tokio::process::Command::new(exe);
    cmd.args(args)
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

    let mut child = cmd.spawn().map_err(|e| other(format!("Could not start {name}: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes()).await.map_err(|e| other(e.to_string()))?;
    }
    let out = tokio::time::timeout(Duration::from_secs(180), child.wait_with_output())
        .await
        .map_err(|_| other(format!("{name} took too long to answer.")))?
        .map_err(|e| other(e.to_string()))?;
    Ok(Ran { code: out.status.code(), stdout: out.stdout, stderr: String::from_utf8_lossy(&out.stderr).into_owned() })
}

#[tauri::command]
pub async fn claude_chat(model: String, history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    claude_ask(model, history, question).await
}

/// One answer from the user's own Claude Code. It can only answer: no tools, no files.
pub async fn claude_ask(model: String, history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    let exe = find_cli("claude").ok_or_else(|| other("Claude Code is not installed."))?;
    let model = if ["opus", "sonnet", "haiku"].contains(&model.as_str()) { model } else { "sonnet".into() };
    let prompt = claude::chat_prompt(&turns(history), &question);
    let ran = run_cli(&exe, claude::build_args(&model, SYSTEM, &[]), &prompt, "claudia-run", "Claude Code").await?;
    claude::parse_output(&ran.stdout).map_err(|msg| {
        let full = match ran.stderr.trim().lines().last() {
            Some(last) if !last.is_empty() => format!("{msg} ({last})"),
            _ => msg,
        };
        match claude::classify_error(&full) {
            claude::Problem::NotSignedIn => ChatFail { kind: "signin", message: full },
            claude::Problem::Other(m) => other(m),
        }
    })
}

/// One answer from the user's own Gemini CLI, signed in with their Google account.
/// It runs in plan (read-only) mode, in an empty folder.
#[tauri::command]
pub async fn gemini_cli_chat(model: String, history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    let exe = find_cli("gemini").ok_or_else(|| other("Gemini CLI is not installed."))?;
    let prompt = claude::chat_prompt(&turns(history), &question);
    let ran = run_cli(&exe, gemini_cli::build_args(&model, SYSTEM), &prompt, "claudia-gemini-run", "Gemini CLI").await?;
    let signin = gemini_cli::needs_login(&ran.stderr, ran.code);
    gemini_cli::parse_output(&ran.stdout, ran.code, &ran.stderr).map_err(|message| {
        if signin {
            ChatFail { kind: "signin", message: "Gemini CLI is not signed in.".into() }
        } else {
            other(message)
        }
    })
}

/// One answer from the user's own Antigravity CLI, signed in with their Google account.
/// It runs in plan (read-only) mode, in an empty folder. The prompt is an argument, so it is kept short.
#[tauri::command]
pub async fn agy_chat(history: Vec<TurnIn>, question: String) -> Result<String, ChatFail> {
    let exe = find_cli("agy").ok_or_else(|| other("Antigravity CLI is not installed."))?;
    let prompt = antigravity::fit_prompt(SYSTEM, &turns(history), &question, antigravity::MAX_PROMPT).map_err(other)?;
    let ran = run_cli(&exe, antigravity::build_args(&prompt), "", "claudia-agy-run", "Antigravity CLI").await?;
    antigravity::parse_output(&ran.stdout, ran.stderr.as_bytes()).map_err(|message| {
        if antigravity::needs_login(&message) {
            ChatFail { kind: "signin", message: "Antigravity CLI is not signed in.".into() }
        } else {
            other(message)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// These tests change PATH and HOME, so they take turns.
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn run<T>(f: impl std::future::Future<Output = T>) -> T {
        tauri::async_runtime::block_on(f)
    }

    #[cfg(unix)]
    fn script(dir: &std::path::Path, name: &str, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A stand-in `claude` that echoes what it was given, to prove the run end to end:
    /// the prompt reaches stdin, the answer is read back, and a sign-in error is sorted out.
    #[cfg(unix)]
    #[test]
    fn claude_run_reads_the_answer_and_sorts_sign_in_errors() {
        let _lock = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("claudia-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        script(&dir, "claude", r#"IN=$(cat); printf '{"result":"you said: %s","is_error":false}' "$IN""#);
        std::env::set_var("PATH", format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default()));

        let ok = run(claude_ask("sonnet".into(), vec![], "hello".into())).ok().unwrap();
        assert_eq!(ok, "you said: hello");

        script(&dir, "claude", r#"printf '{"result":"Invalid API key. Please run /login","is_error":true}'"#);
        let err = run(claude_ask("sonnet".into(), vec![], "hi".into())).err().unwrap();
        assert_eq!(err.kind, "signin");

        script(&dir, "claude", "exit 0");
        let err = run(claude_ask("sonnet".into(), vec![], "hi".into())).err().unwrap();
        assert_eq!(err.kind, "other");
    }

    /// The real Gemini CLI, when it is on PATH and nobody is signed in: Claudia must say sign in.
    #[test]
    fn gemini_cli_without_a_login_asks_the_user_to_sign_in() {
        let _lock = ENV.lock().unwrap_or_else(|e| e.into_inner());
        if find_cli("gemini").is_none() {
            eprintln!("skipped: gemini is not on PATH");
            return;
        }
        let home = std::env::temp_dir().join(format!("claudia-gemini-home-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        std::env::set_var("HOME", &home);
        std::env::set_var("USERPROFILE", &home);
        let err = run(gemini_cli_chat(String::new(), vec![], "What is 2+2?".into())).err().unwrap();
        assert_eq!(err.kind, "signin", "got: {}", err.message);
    }

    /// A stand-in `agy`: the prompt must arrive as the -p argument, plan mode must be on,
    /// the JSON answer is read back, and a sign-in error is sorted out.
    #[cfg(unix)]
    #[test]
    fn agy_run_reads_the_answer_and_sorts_sign_in_errors() {
        let _lock = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("claudia-agy-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        script(
            &dir,
            "agy",
            r#"[ "$1" = "-p" ] || exit 9; echo "$@" | grep -q -- '--mode plan' || exit 8; printf '{"status":"SUCCESS","response":"got: %s"}' "$(echo "$2" | tail -n 1)""#,
        );
        std::env::set_var("PATH", format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default()));

        let ok = run(agy_chat(vec![], "hello".into())).ok().unwrap();
        assert_eq!(ok, "got: User: hello");

        script(&dir, "agy", r#"printf '{"error":{"message":"Please sign in."}}'"#);
        let err = run(agy_chat(vec![], "hi".into())).err().unwrap();
        assert_eq!(err.kind, "signin");

        script(&dir, "agy", r#"printf '{"error":{"message":"Quota exceeded."}}'"#);
        let err = run(agy_chat(vec![], "hi".into())).err().unwrap();
        assert_eq!((err.kind, err.message.as_str()), ("other", "Quota exceeded."));
    }
}
