//! Google's Antigravity CLI (`agy`), signed in with the user's own Google account.
//! The flags and output shape follow the open-source app credited in NOTICE.md.
//! Not yet tried against a real sign-in.

use crate::claude::Turn;
use serde_json::Value;

/// Windows allows about 32,000 characters on a command line. The prompt is an argument here.
pub const MAX_PROMPT: usize = 24_000;

/// Arguments for one headless run, in plan (read-only) mode.
pub fn build_args(prompt: &str) -> Vec<String> {
    ["-p", prompt, "--output-format", "json", "--mode", "plan", "--disable-slash-commands"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// One prompt: the instructions, the newest turns that fit, then the question.
pub fn fit_prompt(system: &str, history: &[Turn], question: &str, max: usize) -> Result<String, String> {
    let head = format!("{}\n\n", system.trim());
    let tail = format!("User: {}", question.trim());
    let mut room = max.checked_sub(head.chars().count() + tail.chars().count()).ok_or("Your message is too long for Antigravity.")?;
    // Keep the newest turns that fit, then put them back in order.
    let mut kept: Vec<String> = Vec::new();
    for t in history.iter().rev() {
        let who = if t.role == "user" { "User" } else { "Claudia" };
        let line = format!("{who}: {}\n\n", t.text.trim());
        let n = line.chars().count();
        if n > room {
            break;
        }
        room -= n;
        kept.push(line);
    }
    kept.reverse();
    Ok(format!("{head}{}{tail}", kept.concat()))
}

/// The answer, or the error the tool printed.
pub fn parse_output(stdout: &[u8], stderr: &[u8]) -> Result<String, String> {
    let out = last_json_object(stdout);
    if let Some(text) = out.as_ref().and_then(|j| j.get("response")).and_then(Value::as_str) {
        if !text.trim().is_empty() {
            return Ok(text.trim().to_string());
        }
    }
    for json in [out, last_json_object(stderr)].into_iter().flatten() {
        let error = &json["error"];
        let message = error["message"].as_str().or_else(|| error.as_str()).unwrap_or("");
        if !message.is_empty() {
            return Err(message.to_string());
        }
    }
    Err("Antigravity CLI gave no answer.".into())
}

/// The last JSON object in the output. Some tools print a line or two before it.
fn last_json_object(bytes: &[u8]) -> Option<Value> {
    let text = String::from_utf8_lossy(bytes);
    if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(text.trim()) {
        return Some(v);
    }
    text.lines().rev().find_map(|l| match serde_json::from_str::<Value>(l.trim()) {
        Ok(v @ Value::Object(_)) => Some(v),
        _ => None,
    })
}

/// Whether an error message means the user has not signed in.
pub fn needs_login(message: &str) -> bool {
    let m = message.to_lowercase();
    ["sign in", "sign-in", "signin", "logged in", "log in", "login", "authenticat"].iter().any(|k| m.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(role: &str, text: &str) -> Turn {
        Turn { role: role.into(), text: text.into() }
    }

    #[test]
    fn args_are_headless_json_and_read_only() {
        let a = build_args("hi");
        assert_eq!(&a[..2], ["-p", "hi"]);
        let pos = |f: &str| a.iter().position(|x| x == f).unwrap();
        assert_eq!(a[pos("--output-format") + 1], "json");
        assert_eq!(a[pos("--mode") + 1], "plan");
        assert!(a.contains(&"--disable-slash-commands".to_string()));
    }

    #[test]
    fn prompt_has_instructions_history_and_question_in_order() {
        let h = [turn("user", "a"), turn("assistant", "b")];
        let p = fit_prompt("Be brief.", &h, "c", 1000).unwrap();
        let at = |s: &str| p.find(s).unwrap();
        assert!(at("Be brief.") < at("User: a") && at("User: a") < at("Claudia: b") && at("Claudia: b") < at("User: c"));
    }

    #[test]
    fn prompt_drops_the_oldest_turns_first_to_fit() {
        let h = [turn("user", &"old ".repeat(100)), turn("assistant", "recent answer")];
        let p = fit_prompt("S.", &h, "q", 120).unwrap();
        assert!(!p.contains("old old"));
        assert!(p.contains("recent answer"));
        assert!(p.ends_with("User: q"));
        assert!(p.chars().count() <= 120);
    }

    #[test]
    fn prompt_refuses_a_question_that_cannot_fit() {
        let e = fit_prompt("S.", &[], &"x".repeat(500), 100).unwrap_err();
        assert_eq!(e, "Your message is too long for Antigravity.");
    }

    #[test]
    fn parse_reads_the_response() {
        let out = br#"{"status":"SUCCESS","response":"  Hey "}"#;
        assert_eq!(parse_output(out, b"").unwrap(), "Hey");
    }

    #[test]
    fn parse_reads_the_last_json_object_after_notices() {
        let out = b"Loading...\n{\"response\":\"Four.\"}\n";
        assert_eq!(parse_output(out, b"").unwrap(), "Four.");
    }

    #[test]
    fn parse_shows_the_error_from_stdout_or_stderr() {
        let out = br#"{"error":{"message":"Quota exceeded."}}"#;
        assert_eq!(parse_output(out, b"").unwrap_err(), "Quota exceeded.");
        let err = br#"{"error":"Please sign in."}"#;
        assert_eq!(parse_output(b"", err).unwrap_err(), "Please sign in.");
    }

    #[test]
    fn parse_with_nothing_useful_says_no_answer() {
        assert_eq!(parse_output(b"", b"").unwrap_err(), "Antigravity CLI gave no answer.");
        assert_eq!(parse_output(br#"{"response":"  "}"#, b"").unwrap_err(), "Antigravity CLI gave no answer.");
        assert_eq!(parse_output(b"not json", b"").unwrap_err(), "Antigravity CLI gave no answer.");
    }

    #[test]
    fn needs_login_spots_sign_in_messages() {
        for m in ["Please sign in.", "Not logged in", "You are not authenticated", "login required", "Unauthenticated"] {
            assert!(needs_login(m), "{m}");
        }
        assert!(!needs_login("Quota exceeded."));
    }
}
