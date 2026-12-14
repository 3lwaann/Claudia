//! Talking to the user's own Claude Code (`claude -p`). Claudia reads no login.
//! Each run is kept apart: no settings, no MCP, nothing saved (see NOTICE.md).

use serde_json::Value;

pub struct Turn {
    pub role: String,
    pub text: String,
}

/// Arguments for one `claude -p` run. With no tools, Claude can only answer.
pub fn build_args(model: &str, system: &str, tools: &[&str]) -> Vec<String> {
    let list = tools.join(",");
    let mut a: Vec<String> = ["-p", "--output-format", "json", "--model", model, "--system-prompt", system, "--tools", &list]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if !tools.is_empty() {
        a.push("--allowedTools".into());
        a.push(list);
    }
    for flag in ["--setting-sources", "", "--strict-mcp-config", "--no-session-persistence", "--disable-slash-commands"] {
        a.push(flag.into());
    }
    a
}

/// The answer text from `claude -p --output-format json`.
pub fn parse_output(stdout: &[u8]) -> Result<String, String> {
    let json: Value = serde_json::from_slice(stdout).map_err(|_| "Claude Code gave no answer.".to_string())?;
    let result = json.get("result").and_then(Value::as_str).unwrap_or("").trim();
    if json.get("is_error").and_then(Value::as_bool).unwrap_or(false) {
        return Err(if result.is_empty() { "Claude Code could not answer.".into() } else { result.into() });
    }
    if result.is_empty() {
        return Err("No response text.".into());
    }
    Ok(result.to_string())
}

/// One prompt from the earlier turns and the new question.
pub fn chat_prompt(history: &[Turn], question: &str) -> String {
    if history.is_empty() {
        return question.to_string();
    }
    let mut p = String::new();
    for t in history {
        let who = if t.role == "user" { "User" } else { "Claudia" };
        p.push_str(&format!("{who}: {}\n\n", t.text.trim()));
    }
    p.push_str(&format!("User: {}", question.trim()));
    p
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NotSignedIn,
    Other(String),
}

/// Sorts an error message from Claude Code, so the widget can say what to do.
pub fn classify_error(message: &str) -> Problem {
    let m = message.to_lowercase();
    if ["not logged in", "/login", "invalid api key", "please sign in", "authentication"].iter().any(|k| m.contains(k)) {
        Problem::NotSignedIn
    } else {
        Problem::Other(message.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(args: &[String], pair: [&str; 2]) -> bool {
        args.windows(2).any(|w| w[0] == pair[0] && w[1] == pair[1])
    }

    #[test]
    fn args_answer_only_and_isolated() {
        let a = build_args("sonnet", "Be brief.", &[]);
        assert_eq!(a[0], "-p");
        assert!(has(&a, ["--output-format", "json"]));
        assert!(has(&a, ["--model", "sonnet"]));
        assert!(has(&a, ["--system-prompt", "Be brief."]));
        assert!(has(&a, ["--tools", ""]));
        assert!(has(&a, ["--setting-sources", ""]));
        assert!(a.contains(&"--strict-mcp-config".to_string()));
        assert!(a.contains(&"--no-session-persistence".to_string()));
        assert!(a.contains(&"--disable-slash-commands".to_string()));
        assert!(!a.contains(&"--allowedTools".to_string()));
    }

    #[test]
    fn args_with_tools_allow_exactly_those() {
        let a = build_args("haiku", "s", &["WebSearch"]);
        assert!(has(&a, ["--tools", "WebSearch"]));
        assert!(has(&a, ["--allowedTools", "WebSearch"]));
    }

    #[test]
    fn parse_output_reads_the_result() {
        assert_eq!(parse_output(br#"{"result":" Hi there ","is_error":false}"#).unwrap(), "Hi there");
    }

    #[test]
    fn parse_output_reports_claude_errors() {
        let e = parse_output(br#"{"result":"Not logged in","is_error":true}"#).unwrap_err();
        assert_eq!(e, "Not logged in");
    }

    #[test]
    fn parse_output_rejects_empty_and_garbage() {
        assert_eq!(parse_output(br#"{"result":"  "}"#).unwrap_err(), "No response text.");
        assert_eq!(parse_output(b"oops").unwrap_err(), "Claude Code gave no answer.");
    }

    #[test]
    fn chat_prompt_keeps_turns_in_order_then_the_question() {
        let h = [
            Turn { role: "user".into(), text: "What is Rust?".into() },
            Turn { role: "assistant".into(), text: "A language.".into() },
        ];
        let p = chat_prompt(&h, "And Go?");
        let i = p.find("What is Rust?").unwrap();
        let j = p.find("A language.").unwrap();
        let k = p.find("And Go?").unwrap();
        assert!(i < j && j < k);
        assert!(p.contains("User: What is Rust?"));
        assert!(p.contains("Claudia: A language."));
    }

    #[test]
    fn chat_prompt_without_history_is_just_the_question() {
        assert_eq!(chat_prompt(&[], "Hi"), "Hi");
    }

    #[test]
    fn classify_error_spots_a_missing_login() {
        assert_eq!(classify_error("Invalid API key. Please run /login"), Problem::NotSignedIn);
        assert_eq!(classify_error("Not logged in"), Problem::NotSignedIn);
        assert_eq!(classify_error("boom"), Problem::Other("boom".into()));
    }
}
